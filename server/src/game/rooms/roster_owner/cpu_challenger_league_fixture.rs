use grenadiers_core::{
    game::{EnabledItems, SeatId, State, StormCloudConfig, Tick},
    room::{
        BoardSize, BombCapacityDropMultiplier, LairRoomConfiguration, RespawnLairTuning,
        RoomConfiguration, RoomSettings, SeatControl, SpikePitSettings, SpikePitTuning,
        SpikeRoomConfiguration,
    },
};

use super::super::super::super::super::cpu::{
    ContinuationTrace, CpuController, CpuPlanner, PumpReport,
};
use super::super::super::super::super::{replay_v43::ReplayAction, roster_runtime::RosterAction};
use super::super::super::super::driver::Driver;
use super::super::super::super::live_cpu_evaluation_recording::EvaluationRecording;
use super::super::{
    Focal, LeagueCase, QueueMetrics, RouteTimingRecord, SideMetrics, SpawnRecord, seat_name,
};
use crate::round_seed::RoundSeedSource;

pub(super) const TRAJECTORY_HASH_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct FirstContinuationTiming {
    admission_tick: Option<Tick>,
    first_movement_tick: Option<Tick>,
    completion_tick: Option<Tick>,
    later_admission_observed: bool,
}

impl FirstContinuationTiming {
    fn observe(&mut self, trace: ContinuationTrace) {
        let Some(admission) = trace.admission_tick else {
            return;
        };
        let first = *self.admission_tick.get_or_insert(admission);
        if admission != first {
            self.later_admission_observed = true;
            return;
        }
        if let Some(tick) = trace
            .first_movement_command_tick
            .filter(|tick| *tick >= first)
        {
            self.first_movement_tick.get_or_insert(tick);
        }
        if let Some(tick) = trace.completion_tick.filter(|tick| *tick >= first) {
            self.completion_tick.get_or_insert(tick);
        }
    }
}

pub(super) fn observe_continuations(
    cpus: &[CpuController],
    timing: &mut [FirstContinuationTiming; 4],
) {
    for controller in cpus {
        timing[controller.seat().index()].observe(controller.continuation_trace_for_test());
    }
}

pub(super) fn finish_continuation(
    metrics: &mut SideMetrics,
    timing: FirstContinuationTiming,
    cumulative: ContinuationTrace,
) {
    metrics.continuation_first_admission_tick = timing.admission_tick.map(|tick| tick.0);
    metrics.continuation_first_movement_tick = timing.first_movement_tick.map(|tick| tick.0);
    metrics.continuation_first_completion_tick = timing.completion_tick.map(|tick| tick.0);
    metrics.continuation_later_admission_observed = timing.later_admission_observed;
    metrics.continuation_cumulative_renewal_commits = cumulative.renewal_commits;
    metrics.continuation_cumulative_maximum_renewal_work = cumulative.maximum_renewal_work;
    metrics.continuation_cumulative_command_commits = cumulative.command_commits;
}

pub(super) fn finish_controllers(
    controllers: &[CpuController],
    sides: &mut [SideMetrics; 2],
    continuation_timing: [FirstContinuationTiming; 4],
) {
    for controller in controllers {
        let metrics = &mut sides[controller.seat().index()];
        metrics.rng_draws = controller.rng_draws();
        metrics.route_timing = controller
            .route_trace_for_test()
            .iter()
            .map(|trace| RouteTimingRecord {
                tick: trace.tick.0,
                phase: format!("{:?}", trace.phase),
                status: format!("{:?}", trace.status),
                invalidator: trace.invalidator.map(|value| format!("{value:?}")),
                reactive_support: trace.reactive_support,
                escape_origin_after: trace.escape_origin_after,
            })
            .collect();
        finish_continuation(
            metrics,
            continuation_timing[controller.seat().index()],
            controller.continuation_trace_for_test(),
        );
    }
}

pub(in super::super) fn start_round(
    recording: &mut impl EvaluationRecording,
) -> Result<(), String> {
    recording.admit(SeatId::One, false)?;
    recording.admit(SeatId::Two, false)?;
    recording.human_action(
        SeatId::One,
        1,
        ReplayAction::Ready {
            ready: true,
            settings_revision: 1,
        },
    )?;
    recording.human_action(
        SeatId::Two,
        1,
        ReplayAction::Ready {
            ready: true,
            settings_revision: 1,
        },
    )?;
    for _ in 0..grenadiers_core::room::COUNTDOWN_TICKS {
        recording.settle([None; 4])?;
    }
    recording.publish_flush()
}

pub(in super::super) fn replay_action(action: RosterAction) -> Result<ReplayAction, String> {
    Ok(match action {
        RosterAction::Ready {
            ready,
            settings_revision,
        } => ReplayAction::Ready {
            ready,
            settings_revision,
        },
        RosterAction::Movement(direction) => ReplayAction::Movement(direction),
        RosterAction::Bomb(id) => ReplayAction::Bomb(id),
        RosterAction::Equipment(id) => ReplayAction::Equipment(id),
        RosterAction::Rematch(value) => ReplayAction::Rematch(value),
        RosterAction::UpdateSettings { .. } => {
            return Err("league does not update settings".to_owned());
        }
    })
}

pub(in super::super) fn configuration() -> SpikeRoomConfiguration {
    SpikeRoomConfiguration::new(
        LairRoomConfiguration::new(
            RoomConfiguration::new(
                &[SeatControl::Human, SeatControl::Human],
                None,
                BoardSize::FifteenByThirteen,
            )
            .unwrap(),
            StormCloudConfig::Disabled,
            RespawnLairTuning::new(false, RespawnLairTuning::DEFAULT.settings()).as_legacy(),
        ),
        SpikePitTuning::new(false, SpikePitSettings::DEFAULT),
    )
}

pub(in super::super) fn settings() -> RoomSettings {
    RoomSettings::DEFAULT
        .with_enabled_items(EnabledItems::EMPTY)
        .with_bomb_capacity_drop_multiplier(BombCapacityDropMultiplier::DEFAULT)
}

pub(in super::super) fn generation_seeds(seed: u8) -> RoundSeedSource {
    RoundSeedSource::with_entropy(move |bytes| {
        bytes.fill(seed);
        Ok(())
    })
}

pub(super) fn queue_metrics(queue: &PumpReport) -> QueueMetrics {
    QueueMetrics {
        dequeued: queue.dequeued,
        delivered: queue.delivered,
        cancelled: queue.cancelled,
        failed: queue.failed,
        dropped: queue.dropped,
        work: queue.work.iter().map(|work| u64::from(*work)).sum(),
        time_nanos: queue
            .planner_times
            .iter()
            .map(|duration| u64::try_from(duration.as_nanos()).unwrap_or(u64::MAX))
            .sum(),
    }
}

pub(super) fn initial_spawns(driver: &Driver) -> Result<[SpawnRecord; 2], String> {
    let state = driver
        .runtime
        .state_for_test()
        .ok_or_else(|| "league round did not start".to_owned())?;
    Ok([SeatId::One, SeatId::Two].map(|seat| {
        let position = state.actors()[seat.index()].position();
        SpawnRecord {
            seat: seat_name(seat),
            x: position.x,
            y: position.y,
        }
    }))
}

pub(super) fn pump_queue(
    planner: &CpuPlanner,
    total: &mut PumpReport,
    sides: &mut [SideMetrics; 2],
) {
    loop {
        let mut seat = None;
        let next = planner.pump_for_test_inspecting(1, |basis| {
            let key = basis.memory.key();
            assert_eq!(basis.observation.parts().recipient, key.cpu_seat);
            seat = Some(key.cpu_seat);
        });
        if next.dequeued == 0 {
            break;
        }
        let metrics = &mut sides[seat.expect("dequeued job has planning basis").index()];
        metrics.planner_jobs_dequeued += 1;
        metrics.controller_work = Some(
            metrics
                .controller_work
                .unwrap_or(0)
                .saturating_add(u64::from(next.work[0])),
        );
        if let Some(duration) = next.planner_times.first() {
            metrics.planner_jobs_timed += 1;
            metrics.controller_time_nanos = Some(
                metrics
                    .controller_time_nanos
                    .unwrap_or(0)
                    .saturating_add(u64::try_from(duration.as_nanos()).unwrap_or(u64::MAX)),
            );
        } else {
            metrics.controller_time_nanos.get_or_insert(0);
        }
        merge_queue(total, next);
    }
}

fn merge_queue(total: &mut PumpReport, next: PumpReport) {
    total.dequeued += next.dequeued;
    total.delivered += next.delivered;
    total.cancelled += next.cancelled;
    total.failed += next.failed;
    total.dropped += next.dropped;
    total.work.extend(next.work);
    total.planner_times.extend(next.planner_times);
}

pub(super) fn physical_identities(case: LeagueCase) -> [&'static str; 2] {
    let mut identities = [case.reference.identity(); 2];
    identities[case.focal_seat.index()] = case.focal.identity();
    identities
}

pub(super) fn validate_case(case: LeagueCase) -> Result<(), String> {
    if !matches!(case.focal_seat, SeatId::One | SeatId::Two) {
        return Err("league focal seat must be one or two".to_owned());
    }
    Ok(())
}

pub(super) fn physical_rng_fingerprints(case: LeagueCase) -> [Option<u8>; 2] {
    let mut seeds = [case
        .reference
        .authentic_profile()
        .map(|_| case.reference_seed); 2];
    seeds[case.focal_seat.index()] = (case.focal == Focal::Hard70).then_some(case.focal_seed);
    seeds
}

pub(super) fn hash_physical_state(hash: &mut u64, state: &State) {
    for actor in state.actors().iter().take(2) {
        hash_bytes(hash, &actor.position().x.to_le_bytes());
        hash_bytes(hash, &actor.position().y.to_le_bytes());
        hash_bytes(hash, &[u8::from(actor.alive())]);
    }
    for bomb in state.world().bombs().values() {
        hash_bytes(hash, &bomb.id().0.to_le_bytes());
        hash_bytes(hash, &bomb.cell().column.to_le_bytes());
        hash_bytes(hash, &bomb.cell().row.to_le_bytes());
        hash_bytes(hash, &bomb.owner().0.to_le_bytes());
    }
}

fn hash_bytes(hash: &mut u64, bytes: &[u8]) {
    for byte in bytes {
        *hash ^= u64::from(*byte);
        *hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_continuation_timing_does_not_mix_a_later_admission_with_earlier_ticks() {
        let mut timing = FirstContinuationTiming::default();
        timing.observe(ContinuationTrace {
            admission_tick: Some(Tick(20)),
            first_movement_command_tick: Some(Tick(23)),
            completion_tick: Some(Tick(30)),
            ..ContinuationTrace::default()
        });
        timing.observe(ContinuationTrace {
            admission_tick: Some(Tick(50)),
            first_movement_command_tick: Some(Tick(23)),
            completion_tick: Some(Tick(30)),
            ..ContinuationTrace::default()
        });

        assert_eq!(timing.admission_tick, Some(Tick(20)));
        assert_eq!(timing.first_movement_tick, Some(Tick(23)));
        assert_eq!(timing.completion_tick, Some(Tick(30)));
        assert!(timing.later_admission_observed);
    }
}
