use std::sync::Arc;

use grenadiers_core::{
    cpu::WorldId,
    game::{EnabledItems, SeatId, StormCloudConfig, Tick},
    protocol::v21,
    room::{
        BoardSize, BombCapacityDropMultiplier, CpuDifficulty, LairRoomConfiguration,
        RespawnLairTuning, RoomConfiguration, RoomSettings, SeatControl, SpikePitSettings,
        SpikePitTuning, SpikeRoomConfiguration,
    },
};
use serde::Serialize;
use tokio::{sync::watch, time::Instant};

use super::super::super::{
    RandomFill,
    cpu::{CpuController, CpuPlanner, PumpReport},
    replay_v43,
};
use super::super::{
    RosterOwnerNotice,
    driver::Driver,
    live_cpu_evaluation::{drain_trace, start_round},
    live_cpu_evaluation_recording::EvaluationRecording,
};
use super::{
    AcceptedHistory, ChallengerController, MovementLease, ScheduledDecision,
    admission::{DecisionEffect, StopReason, apply_decision, submit_stop},
    metrics::{ActionMetrics, Collector, PositionMetrics},
};
use crate::round_seed::RoundSeedSource;

const CHALLENGER: SeatId = SeatId::One;
const OPPONENT: SeatId = SeatId::Two;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ChallengerCase {
    pub label: &'static str,
    pub arena_seed: u8,
    pub simulation_seed: u8,
    pub cpu_seed: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct EpisodeReport {
    pub experiment_identity: &'static str,
    pub capability_asymmetry: &'static str,
    pub case_label: &'static str,
    pub arena_seed: u8,
    pub simulation_seed: u8,
    pub cpu_seed: u8,
    pub observation_interval_updates: u64,
    pub input_delay_updates: u64,
    pub running_updates: u64,
    pub terminal: bool,
    pub censored: bool,
    pub round_result: Option<String>,
    pub schedule: Vec<ScheduleRecord>,
    pub actions: ActionMetrics,
    pub positions: [PositionMetrics; 2],
    pub non_exempt_stall_metrics_available: bool,
    pub block_delta_unattributed: usize,
    pub opponent_queue: QueueMetrics,
    pub shadow_exact: bool,
    pub replay_exact: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ScheduleRecord {
    pub sampled_running_update: u64,
    pub observed_tick: u64,
    pub execution_tick: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct QueueMetrics {
    pub dequeued: usize,
    pub delivered: usize,
    pub cancelled: usize,
    pub failed: usize,
    pub dropped: usize,
    pub accepted_movement: u64,
    pub accepted_bombs: u64,
}

pub(super) fn run(
    case: ChallengerCase,
    update_cap: usize,
    controller: &mut impl ChallengerController,
) -> Result<EpisodeReport, String> {
    let mut shadow = replay_v43::RecordingRosterRuntime::new_for_evaluation(
        configuration(),
        settings(),
        generation_seeds(case.arena_seed),
        [case.simulation_seed; 32],
        vec![(OPPONENT, CpuDifficulty::Hard, [case.cpu_seed; 32])],
    )
    .map_err(|error| format!("construct Replay43 challenger fixture: {error:?}"))?;
    start_round(&mut shadow)?;
    let mut runtime = shadow.runtime().clone();
    runtime.enable_evaluation_trace_for_test();
    let notice = runtime
        .current_notice()
        .map_err(|error| format!("initial challenger publication: {error:?}"))?;
    let mut accepted_cpu = drain_trace(&mut runtime, &mut shadow)?;
    let room_instance = runtime.identity().registry_serial;
    let planner = CpuPlanner::without_workers();
    let cpu = CpuController::new(
        planner.clone(),
        OPPONENT,
        room_instance,
        [case.cpu_seed; 32],
        grenadiers_core::room::CpuProfile::HARD_V70,
    );
    let (notices, receiver) = watch::channel(RosterOwnerNotice::Publication(notice.clone()));
    drop(receiver);
    let arena_seed = case.arena_seed;
    let random_fill: Arc<RandomFill> = Arc::new(move |bytes| {
        bytes.fill(arena_seed);
        Ok(())
    });
    let mut driver = Driver::new(
        runtime,
        notice.clone(),
        notices,
        Instant::now() + std::time::Duration::from_secs(300),
        random_fill,
        vec![cpu],
    );
    driver.publish(notice);

    let initial = driver.runtime.state_for_test().unwrap().clone();
    let initial_blocks = initial.world().arena().blocks().len();
    let mut metrics = Collector::new(&initial);
    let mut history = AcceptedHistory::new(CHALLENGER);
    let mut schedule = Vec::new();
    let mut manual_id = 0_u32;
    let mut movement_lease = None;
    let mut queue = PumpReport::default();
    let world = WorldId {
        room_instance,
        physical_round: 1,
    };

    for _ in 0..update_cap {
        let state = driver.runtime.state_for_test().unwrap();
        if state.result().is_some() {
            break;
        }
        let running_update = state.running_updates();
        let physical_tick = state.tick();
        if running_update.is_multiple_of(3) {
            let publication = driver
                .last
                .spike_v21_cpu_publication()
                .ok_or_else(|| "challenger requires a v21 CPU publication".to_owned())?;
            let observation = v21::observe_cpu_recipient(publication, v21::Seat::One, world)
                .map_err(|error| format!("challenger observation: {error:?}"))?;
            if observation.parts().tick != physical_tick {
                return Err("challenger publication clock mismatch".to_owned());
            }
            let decision = controller.decide(&observation, &history);
            let scheduled = ScheduledDecision {
                sampled_running_update: running_update,
                observed_tick: observation.parts().tick,
                execution_tick: Tick(observation.parts().tick.0 + 1),
                decision,
            };
            schedule.push(ScheduleRecord {
                sampled_running_update: scheduled.sampled_running_update,
                observed_tick: scheduled.observed_tick.0,
                execution_tick: scheduled.execution_tick.0,
            });
            match apply_decision(
                &mut driver,
                scheduled,
                &mut history,
                &mut manual_id,
                &mut metrics.actions,
            )? {
                DecisionEffect::PreserveLease => {}
                DecisionEffect::ReplaceLease(next) => movement_lease = next,
            }
        }
        if movement_lease.is_some_and(|lease: MovementLease| lease.stop_due(running_update))
            && submit_stop(
                &mut driver,
                Tick(physical_tick.0 + 1),
                &mut history,
                &mut metrics.actions,
                StopReason::LeaseExpiry,
            )?
        {
            movement_lease = None;
        }
        accepted_cpu.merge(drain_trace(&mut driver.runtime, &mut shadow)?);
        merge_queue(&mut queue, planner.pump_for_test(usize::MAX));
        driver
            .tick(Instant::now())
            .map_err(|error| format!("challenger driver tick: {error:?}"))?;
        accepted_cpu.merge(drain_trace(&mut driver.runtime, &mut shadow)?);
        let state = driver.runtime.state_for_test().unwrap();
        let (_, report) = driver.runtime.last_step_trace_for_test().unwrap();
        metrics.observe(state, report);
    }

    driver.cpus[0].cancel();
    merge_queue(&mut queue, planner.pump_for_test(usize::MAX));
    let actual = driver.runtime.replay_inspection();
    if shadow.runtime().replay_inspection() != actual {
        return Err("challenger retained shadow diverged".to_owned());
    }
    if actual.environment != Some(StormCloudConfig::Disabled)
        || actual.lifecycle.settings().enabled_items() != EnabledItems::EMPTY
        || actual.mob_navigation != grenadiers_core::game::MobNavigationPolicy::SightEscapeV7
        || actual.mob_reward_policy != grenadiers_core::game::MobRewardPolicy::BasicUpgradeV1
    {
        return Err("challenger mechanics identity mismatch".to_owned());
    }
    shadow.verify(&actual)?;
    let state = &actual.simulation.as_ref().unwrap().state;
    metrics.finish(state);
    let (actions, positions) = metrics.into_parts();
    let terminal = state.result().is_some();
    Ok(EpisodeReport {
        experiment_identity: controller.identity(),
        capability_asymmetry: "human-seat experimental controller versus queued Hard70 CPU",
        case_label: case.label,
        arena_seed: case.arena_seed,
        simulation_seed: case.simulation_seed,
        cpu_seed: case.cpu_seed,
        observation_interval_updates: 3,
        input_delay_updates: 1,
        running_updates: state.running_updates(),
        terminal,
        censored: !terminal,
        round_result: state.result().map(|result| format!("{result:?}")),
        schedule,
        actions,
        positions,
        non_exempt_stall_metrics_available: false,
        block_delta_unattributed: initial_blocks - state.world().arena().blocks().len(),
        opponent_queue: QueueMetrics {
            dequeued: queue.dequeued,
            delivered: queue.delivered,
            cancelled: queue.cancelled,
            failed: queue.failed,
            dropped: queue.dropped,
            accepted_movement: accepted_cpu.movement[0],
            accepted_bombs: accepted_cpu.bombs[0],
        },
        shadow_exact: true,
        replay_exact: true,
    })
}

pub(super) fn configuration() -> SpikeRoomConfiguration {
    SpikeRoomConfiguration::new(
        LairRoomConfiguration::new(
            RoomConfiguration::new(
                &[SeatControl::Human, SeatControl::Cpu],
                Some(CpuDifficulty::Hard),
                BoardSize::FifteenByThirteen,
            )
            .unwrap(),
            StormCloudConfig::Disabled,
            RespawnLairTuning::new(false, RespawnLairTuning::DEFAULT.settings()).as_legacy(),
        ),
        SpikePitTuning::new(false, SpikePitSettings::DEFAULT),
    )
}

pub(super) fn settings() -> RoomSettings {
    RoomSettings::DEFAULT
        .with_enabled_items(EnabledItems::EMPTY)
        .with_bomb_capacity_drop_multiplier(BombCapacityDropMultiplier::DEFAULT)
}

pub(super) fn generation_seeds(seed: u8) -> RoundSeedSource {
    RoundSeedSource::with_entropy(move |bytes| {
        bytes.fill(seed);
        Ok(())
    })
}

pub(super) fn merge_queue(total: &mut PumpReport, next: PumpReport) {
    total.dequeued += next.dequeued;
    total.delivered += next.delivered;
    total.cancelled += next.cancelled;
    total.failed += next.failed;
    total.dropped += next.dropped;
}
