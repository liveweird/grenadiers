use std::{sync::Arc, time::Duration};

use grenadiers_core::{
    cpu::WorldId,
    game::{SeatId, StepEventKind, Tick},
    protocol::v21,
};
use tokio::{sync::watch, time::Instant};

use super::super::super::super::{
    RandomFill,
    cpu::{CpuController, CpuPlanner, PumpReport},
    replay_v43,
    roster_runtime::{EvaluationOperation, RosterAction},
};
use super::super::super::{
    RosterOwnerNotice, driver::Driver, live_cpu_evaluation_recording::EvaluationRecording,
};
use super::{
    Focal, LeagueCase, LeagueReport, RouteTimingRecord, ScheduleRecord, SideMetrics, SpawnRecord,
    execution_tick, search_side::SearchSide, seat_name,
};

#[path = "cpu_challenger_league_fixture.rs"]
mod fixture;

pub(super) fn run(case: LeagueCase, update_cap: u64) -> Result<LeagueReport, String> {
    validate_case(case)?;
    let mut shadow = replay_v43::RecordingRosterRuntime::new_for_evaluation(
        fixture::configuration(),
        fixture::settings(),
        fixture::generation_seeds(case.arena_seed),
        [case.simulation_seed; 32],
        Vec::new(),
    )
    .map_err(|error| format!("construct Replay43 league fixture: {error:?}"))?;
    fixture::start_round(&mut shadow)?;
    let mut runtime = shadow.runtime().clone();
    runtime.enable_evaluation_trace_for_test();
    let notice = runtime
        .current_notice()
        .map_err(|error| format!("initial league publication: {error:?}"))?;
    let room_instance = runtime.identity().registry_serial;
    let planner = CpuPlanner::without_workers();
    let mut controllers = vec![CpuController::new(
        planner.clone(),
        case.reference_seat(),
        room_instance,
        [case.reference_seed; 32],
        case.reference.profile(),
    )];
    if case.focal == Focal::Hard70 {
        controllers.push(CpuController::new(
            planner.clone(),
            case.focal_seat,
            room_instance,
            [case.focal_seed; 32],
            grenadiers_core::room::CpuProfile::HARD_V70,
        ));
    }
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
        Instant::now() + Duration::from_secs(300),
        random_fill,
        controllers,
    );
    driver
        .enable_human_cpu_output_for_experiment()
        .map_err(|error| format!("enable league driver output: {error:?}"))?;
    driver.publish(notice);

    let initial = driver
        .runtime
        .state_for_test()
        .ok_or_else(|| "league round did not start".to_owned())?
        .clone();
    let spawns = [SeatId::One, SeatId::Two].map(|seat| {
        let position = initial.actors()[seat.index()].position();
        SpawnRecord {
            seat: seat_name(seat),
            x: position.x,
            y: position.y,
        }
    });
    let world = WorldId {
        room_instance,
        physical_round: 1,
    };
    let mut search = (case.focal == Focal::Search).then(|| SearchSide::new(case.focal_seat));
    let mut sides = [SideMetrics::default(), SideMetrics::default()];
    let mut previous = spawns.map(|spawn| (spawn.x, spawn.y));
    let mut schedule = Vec::new();
    let mut queue = PumpReport::default();
    let mut action_counts = ActionCounts::default();
    let mut trajectory_hash = fixture::TRAJECTORY_HASH_OFFSET;
    let mut continuation_timing = [fixture::FirstContinuationTiming::default(); 4];

    for _ in 0..update_cap {
        let state = driver.runtime.state_for_test().unwrap();
        if state.result().is_some() {
            break;
        }
        let running_update = state.running_updates();
        let physical_tick = state.tick();
        if running_update.is_multiple_of(3) {
            publish_pair(
                &mut driver,
                search.as_mut(),
                case,
                world,
                running_update,
                physical_tick,
                &mut schedule,
            )?;
        }
        if let Some(search) = search.as_mut() {
            search.service_lease(&mut driver, running_update, physical_tick)?;
        }
        drain_trace(
            &mut driver,
            &mut shadow,
            case,
            &mut sides,
            &mut action_counts,
        )?;
        fixture::pump_queue(&planner, &mut queue, &mut sides);
        driver
            .tick(Instant::now())
            .map_err(|error| format!("league driver tick: {error:?}"))?;
        fixture::observe_continuations(&driver.cpus, &mut continuation_timing);
        drain_trace(
            &mut driver,
            &mut shadow,
            case,
            &mut sides,
            &mut action_counts,
        )?;
        fixture::pump_queue(&planner, &mut queue, &mut sides);
        observe_step(&driver, &mut sides, &mut previous)?;
        fixture::hash_physical_state(
            &mut trajectory_hash,
            driver.runtime.state_for_test().unwrap(),
        );
    }

    let rejections = driver.human_cpu_output_rejections_for_experiment();
    for seat in [SeatId::One, SeatId::Two] {
        sides[seat.index()].rejected_actions = rejections[seat.index()];
    }
    if let Some(search) = search {
        merge_search_metrics(&mut sides[case.focal_seat.index()], search.finish_metrics());
    }
    for controller in &driver.cpus {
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
        fixture::finish_continuation(
            metrics,
            continuation_timing[controller.seat().index()],
            controller.continuation_trace_for_test(),
        );
    }
    for controller in &mut driver.cpus {
        controller.cancel();
    }
    fixture::pump_queue(&planner, &mut queue, &mut sides);
    let pending_queue_after_drain = planner.pump_for_test(usize::MAX).dequeued;
    let outstanding_controllers = driver.cpus.iter().filter(|cpu| cpu.has_pending()).count();
    let actual = driver.runtime.replay_inspection();
    let shadow_exact = shadow.runtime().replay_inspection() == actual;
    if !shadow_exact {
        return Err("league retained shadow diverged".to_owned());
    }
    shadow.verify(&actual)?;
    let state = &actual.simulation.as_ref().unwrap().state;
    for seat in [SeatId::One, SeatId::Two] {
        let position = state.actors()[seat.index()].position();
        sides[seat.index()].final_x = position.x;
        sides[seat.index()].final_y = position.y;
    }
    let terminal = state.result().is_some();
    let identities = fixture::physical_identities(case);
    let rng = fixture::physical_rng_fingerprints(case);
    Ok(LeagueReport {
        experiment_identity: case.focal.identity(),
        delivery_mode: "paired-human-actions-next-update",
        case_label: case.label,
        arena_seed: case.arena_seed,
        simulation_seed: case.simulation_seed,
        focal_seed: case.focal_seed,
        reference_seed: case.reference_seed,
        focal: case.focal,
        focal_seat: seat_name(case.focal_seat),
        reference_seat: seat_name(case.reference_seat()),
        reference_identity: case.reference.identity(),
        controller_identities: identities,
        controller_rng_fingerprints: rng,
        observation_interval_updates: 3,
        shared_mailbox_delay_updates: 1,
        reference_delays_are_intrinsic: true,
        controller_cost_attribution: "search is decision-local; authentic reference planning is per-seat worker execution",
        controller_cost_coverage: "reference excludes queue wait and synchronous renewal work; continuation ticks are first-lifecycle and counters cumulative",
        non_exempt_stall_metrics_available: false,
        spawns,
        schedule,
        sides,
        queue: fixture::queue_metrics(&queue),
        running_updates: state.running_updates(),
        terminal,
        censored: !terminal,
        round_result: state.result().map(|result| format!("{result:?}")),
        human_actions: action_counts.human,
        cpu_actions: action_counts.cpu,
        empty_cpu_provenance: true,
        outstanding_controllers,
        pending_queue_after_drain,
        shadow_exact,
        replay_exact: true,
        physical_subset_fingerprint: format!("{trajectory_hash:016x}"),
    })
}

fn validate_case(case: LeagueCase) -> Result<(), String> {
    if !matches!(case.focal_seat, SeatId::One | SeatId::Two) {
        return Err("league focal seat must be one or two".to_owned());
    }
    Ok(())
}

fn merge_search_metrics(target: &mut SideMetrics, search: SideMetrics) {
    target.movement_admitted = search.movement_admitted;
    target.bombs_admitted = search.bombs_admitted;
    target.rejected_actions = search.rejected_actions;
    target.lease_stops = search.lease_stops;
    target.fallback_stops = search.fallback_stops;
    target.refusals = search.refusals;
    target.decisions = search.decisions;
    target.controller_work = search.controller_work;
    target.controller_time_nanos = search.controller_time_nanos;
}

fn publish_pair(
    driver: &mut Driver,
    search: Option<&mut SearchSide>,
    case: LeagueCase,
    world: WorldId,
    running_update: u64,
    physical_tick: Tick,
    schedule: &mut Vec<ScheduleRecord>,
) -> Result<(), String> {
    let publication = driver
        .last
        .spike_v21_cpu_publication()
        .ok_or_else(|| "league requires v21 CPU publication".to_owned())?;
    let observations = [v21::Seat::One, v21::Seat::Two].map(|seat| {
        v21::observe_cpu_recipient(publication, seat, world)
            .map_err(|error| format!("league observation: {error:?}"))
    });
    let [one, two] = observations;
    let observations = [one?, two?];
    if observations
        .iter()
        .any(|view| view.parts().tick != physical_tick)
    {
        return Err("league paired publication clock mismatch".to_owned());
    }
    for seat in [SeatId::One, SeatId::Two] {
        schedule.push(ScheduleRecord {
            seat: seat_name(seat),
            publication_tick: physical_tick.0,
            observed_tick: observations[seat.index()].parts().tick.0,
            earliest_mailbox_tick: execution_tick(physical_tick)?.0,
        });
    }
    if let Some(search) = search {
        let decision = search.decide(&observations[case.focal_seat.index()]);
        search.apply(driver, decision, running_update, physical_tick)?;
    }
    Ok(())
}

#[derive(Default)]
struct ActionCounts {
    human: u64,
    cpu: u64,
}

fn drain_trace(
    driver: &mut Driver,
    shadow: &mut impl EvaluationRecording,
    case: LeagueCase,
    sides: &mut [SideMetrics; 2],
    counts: &mut ActionCounts,
) -> Result<(), String> {
    for operation in driver
        .runtime
        .drain_evaluation_trace_for_test()
        .map_err(|error| format!("league trace failed: {error:?}"))?
    {
        match operation {
            EvaluationOperation::HumanAction {
                seat,
                epoch,
                action,
            } => {
                counts.human += 1;
                if case.focal == Focal::Hard70 || seat == case.reference_seat() {
                    sides[seat.index()].movement_admitted +=
                        u64::from(matches!(action, RosterAction::Movement(_)));
                    sides[seat.index()].bombs_admitted +=
                        u64::from(matches!(action, RosterAction::Bomb(_)));
                }
                shadow.human_action(seat, epoch, fixture::replay_action(action)?)?;
            }
            EvaluationOperation::CpuAction {
                seat,
                epoch,
                action,
            } => {
                counts.cpu += 1;
                shadow.cpu_action(seat, epoch, fixture::replay_action(action)?)?;
            }
            EvaluationOperation::InputFence(seat) => shadow.input_fence(seat),
            EvaluationOperation::Settle { tick, departures } => {
                if shadow.runtime().lifecycle().tick() != tick {
                    return Err("league shadow settle clock mismatch".to_owned());
                }
                shadow.settle(departures)?;
            }
            EvaluationOperation::PublicationFlush => shadow.publish_flush()?,
        }
    }
    Ok(())
}

fn observe_step(
    driver: &Driver,
    sides: &mut [SideMetrics; 2],
    previous: &mut [(i32, i32); 2],
) -> Result<(), String> {
    let state = driver.runtime.state_for_test().unwrap();
    let (_, report) = driver
        .runtime
        .last_step_trace_for_test()
        .ok_or_else(|| "league step trace missing".to_owned())?;
    for seat in [SeatId::One, SeatId::Two] {
        let actor = &state.actors()[seat.index()];
        if actor.alive() {
            sides[seat.index()].alive_updates += 1;
            let position = actor.position();
            sides[seat.index()].raw_stationary_updates +=
                u64::from(previous[seat.index()] == (position.x, position.y));
            previous[seat.index()] = (position.x, position.y);
        }
    }
    for event in &report.events {
        for seat in [SeatId::One, SeatId::Two] {
            let actor_id = state.actors()[seat.index()].id();
            match event.kind {
                StepEventKind::BombPlaced(bomb) if bomb.owner == actor_id => {
                    sides[seat.index()].bombs_placed += 1;
                }
                StepEventKind::BombDetonated(bomb) if bomb.owner == actor_id => {
                    sides[seat.index()].bombs_detonated += 1;
                    sides[seat.index()].alive_at_detonation +=
                        u64::from(state.actors()[seat.index()].alive());
                }
                StepEventKind::PickupCollected { seat: owner, .. } if owner == seat => {
                    sides[seat.index()].pickups += 1;
                }
                _ => {}
            }
        }
    }
    Ok(())
}
