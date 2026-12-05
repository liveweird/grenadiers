use grenadiers_core::{
    game::{EnabledItems, SeatId},
    room::{CpuDifficulty, CpuProfile, SeatControl},
};
use std::{cell::RefCell, time::Duration};
use tokio::time::Instant;

use super::{driver, running_driver_with_planner};
use crate::game::rooms::{
    cpu::{CpuController, CpuPlanner},
    roster_owner::driver::authentic_cost::{
        PhaseObservationCost, PhaseProjectionCost, PhaseServiceCost,
    },
    roster_runtime::RosterRuntimeError,
};

#[test]
fn authentic_cost_requires_supported_unique_physical_cpu_seats() {
    let mut empty = driver(
        &[SeatControl::Human, SeatControl::Human],
        None,
        EnabledItems::EMPTY,
        &[],
    );
    assert_eq!(
        empty.enable_authentic_cost_for_experiment(),
        Err(RosterRuntimeError::UnsupportedConfiguration)
    );
    let empty_snapshot = empty.take_authentic_cost_for_experiment();
    assert_eq!(empty_snapshot, None);

    let mut duplicate = driver(
        &[SeatControl::Human, SeatControl::Cpu],
        Some(CpuDifficulty::Hard),
        EnabledItems::EMPTY,
        &[SeatId::Two, SeatId::Two],
    );
    assert_eq!(
        duplicate.enable_authentic_cost_for_experiment(),
        Err(RosterRuntimeError::UnsupportedConfiguration)
    );
    let duplicate_snapshot = duplicate.take_authentic_cost_for_experiment();
    assert_eq!(duplicate_snapshot, None);

    let mut unsupported = driver(
        &[SeatControl::Human, SeatControl::Cpu],
        Some(CpuDifficulty::Hard),
        EnabledItems::EMPTY,
        &[SeatId::Two],
    );
    unsupported.cpus[0] = CpuController::new(
        CpuPlanner::without_workers(),
        SeatId::Two,
        9,
        [41; 32],
        CpuProfile::HARD_V69,
    );
    assert_eq!(
        unsupported.enable_authentic_cost_for_experiment(),
        Err(RosterRuntimeError::UnsupportedConfiguration)
    );
    let unsupported_snapshot = unsupported.take_authentic_cost_for_experiment();
    assert_eq!(unsupported_snapshot, None);

    let mut recovery = driver(
        &[SeatControl::Human, SeatControl::Cpu],
        Some(CpuDifficulty::Standard),
        EnabledItems::EMPTY,
        &[SeatId::Two],
    );
    recovery.cpus[0] = CpuController::new(
        CpuPlanner::without_workers(),
        SeatId::Two,
        9,
        [42; 32],
        CpuProfile::RECOVERY_V62_STANDARD,
    );
    recovery.enable_authentic_cost_for_experiment().unwrap();
    assert_eq!(
        recovery
            .take_authentic_cost_for_experiment()
            .unwrap()
            .active,
        [false, true, false, false]
    );
}

#[test]
fn enabling_authentic_cost_preserves_native_tape_state_rng_and_work() {
    let controls = [SeatControl::Human, SeatControl::Cpu];
    let (mut baseline, baseline_planner) =
        running_driver_with_planner(&controls, Some(CpuDifficulty::Hard), &[SeatId::Two]);
    let (mut measured, measured_planner) =
        running_driver_with_planner(&controls, Some(CpuDifficulty::Hard), &[SeatId::Two]);
    measured.enable_authentic_cost_for_experiment().unwrap();
    let mut baseline_tape = Vec::new();
    let mut measured_tape = Vec::new();
    let mut baseline_work = Vec::new();
    let mut measured_work = Vec::new();

    for _ in 0..180 {
        let baseline_report = baseline_planner.pump_for_test(usize::MAX);
        let measured_report = measured_planner.pump_for_test(usize::MAX);
        baseline_work.extend(baseline_report.work);
        measured_work.extend(measured_report.work);
        assert_eq!(
            baseline_report.planned_intents_by_job,
            measured_report.planned_intents_by_job
        );
        let now = Instant::now();
        baseline.tick(now).unwrap();
        measured.tick(now).unwrap();
        baseline_tape.push(format!(
            "{:?}",
            baseline.runtime.last_step_trace_for_test().unwrap().0
        ));
        measured_tape.push(format!(
            "{:?}",
            measured.runtime.last_step_trace_for_test().unwrap().0
        ));
    }

    assert_eq!(baseline_tape, measured_tape);
    assert_eq!(baseline_work, measured_work);
    assert_eq!(
        baseline.runtime.state_for_test(),
        measured.runtime.state_for_test()
    );
    assert_eq!(baseline.cpus[0].rng_draws(), measured.cpus[0].rng_draws());
    let snapshot = measured.disable_authentic_cost_for_experiment().unwrap();
    assert!(snapshot.seats[SeatId::Two.index()].ordinary.attempts > 0);
    assert!(snapshot.projection[SeatId::Two.index()].attempts > 0);
    assert!(snapshot.observation[SeatId::Two.index()].calls > 0);
    assert!(snapshot.service[SeatId::Two.index()].calls > 0);
    assert!(snapshot.service[SeatId::Two.index()].output_calls > 0);
    assert!(snapshot.service[SeatId::Two.index()].manual_id_calls > 0);
    let disabled = measured.take_authentic_cost_for_experiment();
    assert_eq!(disabled, None);
}

#[test]
fn service_cpu_alone_creates_one_service_sample_but_no_observation_sample() {
    let (mut measured, _) = running_driver_with_planner(
        &[SeatControl::Human, SeatControl::Cpu],
        Some(CpuDifficulty::Hard),
        &[SeatId::Two],
    );
    measured.enable_authentic_cost_for_experiment().unwrap();

    measured.service_cpu().unwrap();

    let snapshot = measured.take_authentic_cost_for_experiment().unwrap();
    assert_eq!(snapshot.observation, [PhaseObservationCost::default(); 4]);
    assert_eq!(snapshot.service[SeatId::Two.index()].calls, 1);
    assert_eq!(
        snapshot.service[SeatId::One.index()],
        PhaseServiceCost::default()
    );
}

#[test]
fn non_running_service_measures_each_actual_cpu_cancel_and_empty_is_unsampled() {
    let mut non_running = driver(
        &[SeatControl::Human, SeatControl::Cpu],
        Some(CpuDifficulty::Hard),
        EnabledItems::EMPTY,
        &[SeatId::Two],
    );
    non_running.enable_authentic_cost_for_experiment().unwrap();
    non_running.set_authentic_observation_clock_for_test(deterministic_observation_clock);
    OBSERVATION_CLOCK.with(|state| *state.borrow_mut() = (None, 0));
    non_running.service_cpu().unwrap();
    let snapshot = non_running.take_authentic_cost_for_experiment().unwrap();
    assert_eq!(snapshot.service[SeatId::Two.index()].calls, 1);
    assert_eq!(snapshot.service[SeatId::Two.index()].gross_nanos, 10);

    let mut empty = driver(
        &[SeatControl::Human, SeatControl::Human],
        None,
        EnabledItems::EMPTY,
        &[],
    );
    empty.service_cpu().unwrap();
    let empty_snapshot = empty.take_authentic_cost_for_experiment();
    assert_eq!(empty_snapshot, None);
}

#[test]
fn fatal_service_output_closes_current_sample_and_skips_later_physical_seats() {
    let (mut owner, _) = running_driver_with_planner(
        &[SeatControl::Human, SeatControl::Cpu, SeatControl::Cpu],
        Some(CpuDifficulty::Hard),
        &[SeatId::Two, SeatId::Three],
    );
    owner.enable_authentic_cost_for_experiment().unwrap();
    owner.next_cpu = 0;
    let tick = owner.runtime.lifecycle().tick();
    owner.cpu_stop_at[SeatId::Two.index()] = Some(tick);
    owner.inject_fatal_cpu_service_output_for_test(SeatId::Two, RosterRuntimeError::Publication);

    let result = owner.service_cpu();
    let snapshot = owner.take_authentic_cost_for_experiment().unwrap();
    let current = snapshot.service[SeatId::Two.index()];
    let later = snapshot.service[SeatId::Three.index()];

    assert_eq!(result, Err(RosterRuntimeError::Publication));
    assert_eq!(current.calls, 1);
    assert_eq!(current.output_calls, 1);
    assert_eq!(
        current.gross_nanos,
        current
            .elapsed_nanos
            .saturating_add(current.diagnostic_excluded_nanos)
            .saturating_add(current.native_boundary_excluded_nanos)
    );
    assert_eq!(later, PhaseServiceCost::default());
}

#[test]
fn authentic_projection_records_physical_seats_and_failures_but_skips_early_returns() {
    let controls = [SeatControl::Human, SeatControl::Cpu, SeatControl::Cpu];
    let (mut measured, _) = running_driver_with_planner(
        &controls,
        Some(CpuDifficulty::Hard),
        &[SeatId::Three, SeatId::Two],
    );
    measured.enable_authentic_cost_for_experiment().unwrap();
    let notice = measured.runtime.current_notice().unwrap();
    measured.observe_cpus(&notice);
    let snapshot = measured.take_authentic_cost_for_experiment().unwrap();
    assert_eq!(snapshot.projection[SeatId::Two.index()].attempts, 1);
    assert_eq!(snapshot.projection[SeatId::Two.index()].succeeded, 1);
    assert_eq!(snapshot.projection[SeatId::Three.index()].attempts, 1);
    assert_eq!(snapshot.projection[SeatId::Three.index()].succeeded, 1);
    assert_eq!(snapshot.observation[SeatId::Two.index()].calls, 1);
    assert_eq!(snapshot.observation[SeatId::Three.index()].calls, 1);

    measured.publication_sequence = None;
    measured.observe_cpus(&notice);
    let skipped = measured.take_authentic_cost_for_experiment().unwrap();
    assert_eq!(skipped.projection, [PhaseProjectionCost::default(); 4]);
    assert_eq!(skipped.observation[SeatId::Two.index()].calls, 1);
    assert_eq!(skipped.observation[SeatId::Three.index()].calls, 1);

    let (mut failed, _) = running_driver_with_planner(
        &[SeatControl::Human, SeatControl::Cpu],
        Some(CpuDifficulty::Hard),
        &[SeatId::Two],
    );
    failed.cpus[0] = CpuController::new(
        CpuPlanner::without_workers(),
        SeatId::Four,
        9,
        [43; 32],
        CpuProfile::HARD_V70,
    );
    failed.enable_authentic_cost_for_experiment().unwrap();
    let failed_notice = failed.runtime.current_notice().unwrap();
    failed.observe_cpus(&failed_notice);
    let failure = failed.take_authentic_cost_for_experiment().unwrap();
    assert_eq!(failure.projection[SeatId::Four.index()].attempts, 1);
    assert_eq!(failure.projection[SeatId::Four.index()].failed, 1);
    assert_eq!(failure.observation[SeatId::Four.index()].calls, 1);
}

thread_local! {
    static OBSERVATION_CLOCK: RefCell<(Option<std::time::Instant>, u64)> =
        const { RefCell::new((None, 0)) };
}

fn deterministic_observation_clock() -> std::time::Instant {
    OBSERVATION_CLOCK.with(|state| {
        let mut state = state.borrow_mut();
        let origin = *state.0.get_or_insert_with(std::time::Instant::now);
        let current = state.1;
        state.1 += 1;
        origin + Duration::from_nanos(current * 10)
    })
}

#[test]
fn actual_observation_route_diagnostic_uses_shared_fake_clock_and_reconciles() {
    let (mut measured, _) = running_driver_with_planner(
        &[SeatControl::Human, SeatControl::Cpu],
        Some(CpuDifficulty::Hard),
        &[SeatId::Two],
    );
    measured.enable_authentic_cost_for_experiment().unwrap();
    measured.set_authentic_observation_clock_for_test(deterministic_observation_clock);
    OBSERVATION_CLOCK.with(|state| *state.borrow_mut() = (None, 0));
    for _ in 0..3 {
        measured.tick(Instant::now()).unwrap();
    }

    let snapshot = measured.take_authentic_cost_for_experiment().unwrap();
    let observation = snapshot.observation[SeatId::Two.index()];
    assert_eq!(observation.calls, 1);
    assert!(observation.diagnostic_exclusions >= 1);
    assert_eq!(
        observation.gross_nanos,
        observation
            .elapsed_nanos
            .saturating_add(observation.diagnostic_excluded_nanos)
            .saturating_add(observation.native_admission_excluded_nanos)
    );
    assert_eq!(
        observation.diagnostic_excluded_nanos,
        observation.diagnostic_exclusions * 10
    );
    let service = snapshot.service[SeatId::Two.index()];
    assert_eq!(service.calls, 3);
    assert_eq!(
        service.gross_nanos,
        service
            .elapsed_nanos
            .saturating_add(service.diagnostic_excluded_nanos)
            .saturating_add(service.native_boundary_excluded_nanos)
    );
}
