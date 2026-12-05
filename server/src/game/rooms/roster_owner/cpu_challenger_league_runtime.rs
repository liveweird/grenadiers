use std::{sync::Arc, time::Duration};

use grenadiers_core::{cpu::WorldId, game::SeatId};
use tokio::{sync::watch, time::Instant};

use super::super::super::super::{
    RandomFill,
    cpu::{CpuController, CpuPlanner, PumpReport},
    replay_v43,
};
use super::super::super::{
    RosterOwnerNotice, driver::Driver, live_cpu_evaluation_recording::EvaluationRecording,
};
use super::{
    Focal, LeagueCase, LeagueReport, RouteTimingRecord, SideMetrics, SpawnRecord,
    reactive_side::ReactiveSide, search_side::SearchSide, seat_name,
};

#[path = "cpu_challenger_league_fixture.rs"]
pub(super) mod fixture;

pub(super) fn run(
    case: LeagueCase,
    update_cap: u64,
    diagnostic_limit: Option<usize>,
    finite_wait_metrics_enabled: bool,
) -> Result<LeagueReport, String> {
    run_internal(
        case,
        update_cap,
        diagnostic_limit,
        finite_wait_metrics_enabled,
        false,
        false,
    )
    .map(|(report, _)| report)
}

pub(super) fn run_with_authentic_cost(
    case: LeagueCase,
    update_cap: u64,
) -> Result<LeagueReport, String> {
    run_internal(case, update_cap, None, true, false, true).map(|(report, _)| report)
}

pub(super) fn run_with_intervention_capture(
    case: LeagueCase,
    update_cap: u64,
) -> Result<(LeagueReport, super::intervention_capture::CaptureResult), String> {
    let (report, capture) = run_internal(case, update_cap, None, true, true, false)?;
    Ok((report, capture.expect("intervention capture requested")))
}

fn run_internal(
    case: LeagueCase,
    update_cap: u64,
    diagnostic_limit: Option<usize>,
    finite_wait_metrics_enabled: bool,
    intervention_capture: bool,
    authentic_cost_enabled: bool,
) -> Result<
    (
        LeagueReport,
        Option<super::intervention_capture::CaptureResult>,
    ),
    String,
> {
    fixture::validate_case(case)?;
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
    let mut controllers = Vec::new();
    if let Some(profile) = case.reference.authentic_profile() {
        controllers.push(CpuController::new(
            planner.clone(),
            case.reference_seat(),
            room_instance,
            [case.reference_seed; 32],
            profile,
        ));
    }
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
    if finite_wait_metrics_enabled {
        driver.enable_wait_witnesses_for_experiment();
    }
    if !driver.cpus.is_empty() {
        driver
            .enable_human_cpu_output_for_experiment()
            .map_err(|error| format!("enable league driver output: {error:?}"))?;
    }
    if authentic_cost_enabled && !driver.cpus.is_empty() {
        driver
            .enable_authentic_cost_for_experiment()
            .map_err(|error| format!("enable league authentic cost: {error:?}"))?;
        let mut profiles = [None; 4];
        for controller in &driver.cpus {
            profiles[controller.seat().index()] = Some(controller.profile());
        }
        planner
            .enable_worker_cost_for_experiment(profiles)
            .map_err(|()| "enable league authentic worker cost".to_owned())?;
    }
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
    let mut search =
        (case.focal == Focal::Search).then(|| SearchSide::new(case.focal_seat, diagnostic_limit));
    let mut reactive = (case.reference == super::ReferenceProfile::AggressiveReactive)
        .then(|| ReactiveSide::new(case.reference_seat()));
    let mut laboratory_costs = super::control_report::LaboratoryCostRouting::new(
        authentic_cost_enabled,
        case,
        search.is_some(),
        reactive.is_some(),
    );
    let mut sides = [SideMetrics::default(), SideMetrics::default()];
    let mut previous = spawns.map(|spawn| (spawn.x, spawn.y));
    let mut schedule = Vec::new();
    let mut queue = PumpReport::default();
    let mut action_counts = super::trace::ActionCounts::default();
    let mut trajectory_hash = fixture::TRAJECTORY_HASH_OFFSET;
    let mut continuation_timing = [fixture::FirstContinuationTiming::default(); 4];
    let mut wait_metrics =
        finite_wait_metrics_enabled.then(super::wait_metrics::WaitMetricCollector::default);
    let mut capture = intervention_capture.then(|| {
        super::intervention_capture::CaptureState::new(case.focal_seat, case.reference_seat())
    });
    super::trace::drain(
        &mut driver,
        &mut shadow,
        case,
        &mut sides,
        &mut action_counts,
        None,
    )?;
    let setup_authentic_cost = authentic_cost_enabled
        .then(|| driver.take_authentic_cost_for_experiment())
        .flatten();
    let setup_worker_cost = authentic_cost_enabled
        .then(|| planner.take_worker_cost_for_experiment())
        .flatten();

    for _ in 0..update_cap {
        let state = driver.runtime.state_for_test().unwrap();
        if state.result().is_some() {
            break;
        }
        let running_update = state.running_updates();
        let physical_tick = state.tick();
        if running_update.is_multiple_of(3) {
            let observations =
                super::publish::observations(&driver, world, laboratory_costs.projection.as_mut())?;
            if let Some(capture) = capture.as_mut() {
                capture.begin_publication_slot(
                    &driver.runtime,
                    &observations[case.focal_seat.index()],
                );
            }
            super::publish::pair(
                &mut driver,
                search.as_mut(),
                reactive.as_mut(),
                case,
                running_update,
                physical_tick,
                &mut schedule,
                &observations,
                laboratory_costs.control.as_mut(),
            )?;
        }
        laboratory_costs.service_leases(
            &mut driver,
            search.as_mut(),
            reactive.as_mut(),
            running_update,
            physical_tick,
        )?;
        super::trace::drain(
            &mut driver,
            &mut shadow,
            case,
            &mut sides,
            &mut action_counts,
            capture.as_mut(),
        )?;
        fixture::pump_queue(&planner, &mut queue, &mut sides);
        let wait_starts = wait_metrics
            .as_mut()
            .map(|metrics| metrics.capture(driver.runtime.state_for_test().unwrap()))
            .transpose()?;
        driver
            .tick(Instant::now())
            .map_err(|error| format!("league driver tick: {error:?}"))?;
        fixture::observe_continuations(&driver.cpus, &mut continuation_timing);
        super::trace::drain(
            &mut driver,
            &mut shadow,
            case,
            &mut sides,
            &mut action_counts,
            capture.as_mut(),
        )?;
        if let Some(capture) = capture.as_mut() {
            capture.seal_after_trace(&driver.runtime);
        }
        fixture::pump_queue(&planner, &mut queue, &mut sides);
        if let (Some(metrics), Some(starts)) = (wait_metrics.as_mut(), wait_starts) {
            metrics.observe(&driver, starts);
        }
        super::trace::observe_step(&driver, search.as_mut(), &mut sides, &mut previous)?;
        fixture::hash_physical_state(
            &mut trajectory_hash,
            driver.runtime.state_for_test().unwrap(),
        );
    }
    let running_worker_cost = authentic_cost_enabled
        .then(|| planner.take_worker_cost_for_experiment())
        .flatten();
    let running_authentic_cost = authentic_cost_enabled
        .then(|| driver.disable_authentic_cost_for_experiment())
        .flatten();

    let capture_outcome = capture.map(super::intervention_capture::CaptureState::finish);

    let rejections = driver.human_cpu_output_rejections_for_experiment();
    for seat in [SeatId::One, SeatId::Two] {
        sides[seat.index()].rejected_actions = rejections[seat.index()];
    }
    let decision_diagnostics = if let Some(search) = search {
        search.finish(&mut sides[case.focal_seat.index()])
    } else {
        None
    };
    if let Some(reactive) = reactive {
        reactive.finish(&mut sides[case.reference_seat().index()]);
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
    let terminal_worker_cost = authentic_cost_enabled
        .then(|| planner.disable_worker_cost_for_experiment())
        .flatten();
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
    let wait_metric_start_capture_time_nanos = wait_metrics
        .as_ref()
        .map(|metrics| metrics.start_capture_time_nanos);
    if let Some(metrics) = wait_metrics {
        for seat in [SeatId::One, SeatId::Two] {
            sides[seat.index()].finite_wait_metrics = Some(metrics.sides[seat.index()].clone());
        }
    }
    let terminal = state.result().is_some();
    let rng = fixture::physical_rng_fingerprints(case);
    let authentic_cost =
        super::authentic_cost::reports(setup_authentic_cost, running_authentic_cost);
    let authentic_observation_cost =
        super::observation_cost::report(setup_authentic_cost, running_authentic_cost);
    let authentic_service_cost =
        super::service_cost::report(setup_authentic_cost, running_authentic_cost);
    let authentic_worker_cost =
        super::worker_cost::report(setup_worker_cost, running_worker_cost, terminal_worker_cost);
    let report = LeagueReport {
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
        controller_identities: fixture::physical_identities(case),
        controller_rng_fingerprints: rng,
        observation_interval_updates: 3,
        shared_mailbox_delay_updates: 1,
        reference_delays_are_intrinsic: case.reference.authentic_profile().is_some(),
        controller_cost_attribution: super::report::cost_attribution(case),
        controller_cost_coverage: super::report::cost_coverage(case),
        non_exempt_stall_metrics_available: false,
        finite_wait_metrics_available: finite_wait_metrics_enabled,
        wait_metric_cost_coverage: finite_wait_metrics_enabled.then_some(
            "start capture measures native next-update freeze plus actor identity/position/alive reads once per update; per-side evaluator time measures resulting actor reads, receipt/witness lookup and classification; excludes admission and authority-tracker overhead, Driver.tick and controller work",
        ),
        wait_metric_start_capture_time_nanos,
        authentic_submission_cost: authentic_cost.submission,
        authentic_projection_cost: authentic_cost.projection,
        authentic_observation_cost,
        authentic_service_cost,
        authentic_worker_cost,
        laboratory_projection_cost: laboratory_costs.projection,
        laboratory_control_cost: laboratory_costs.control,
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
        decision_diagnostics,
    };
    Ok((report, capture_outcome))
}
