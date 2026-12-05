use grenadiers_core::{
    game::{EnabledItems, SeatId},
    room::{CpuDifficulty, CpuProfile, SeatControl},
};
use tokio::time::Instant;

use super::{driver, running_driver_with_planner};
use crate::game::rooms::{
    cpu::{CpuController, CpuPlanner},
    roster_runtime::RosterRuntimeError,
};

#[test]
fn submission_cost_requires_supported_unique_physical_cpu_seats() {
    let mut empty = driver(
        &[SeatControl::Human, SeatControl::Human],
        None,
        EnabledItems::EMPTY,
        &[],
    );
    assert_eq!(
        empty.enable_submission_cost_for_experiment(),
        Err(RosterRuntimeError::UnsupportedConfiguration)
    );
    assert_eq!(empty.take_submission_cost_for_experiment(), None);

    let mut duplicate = driver(
        &[SeatControl::Human, SeatControl::Cpu],
        Some(CpuDifficulty::Hard),
        EnabledItems::EMPTY,
        &[SeatId::Two, SeatId::Two],
    );
    assert_eq!(
        duplicate.enable_submission_cost_for_experiment(),
        Err(RosterRuntimeError::UnsupportedConfiguration)
    );
    assert_eq!(duplicate.take_submission_cost_for_experiment(), None);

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
        unsupported.enable_submission_cost_for_experiment(),
        Err(RosterRuntimeError::UnsupportedConfiguration)
    );
    assert_eq!(unsupported.take_submission_cost_for_experiment(), None);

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
    recovery.enable_submission_cost_for_experiment().unwrap();
    assert_eq!(
        recovery
            .take_submission_cost_for_experiment()
            .unwrap()
            .active,
        [false, true, false, false]
    );
}

#[test]
fn enabling_submission_cost_preserves_native_tape_state_rng_and_work() {
    let controls = [SeatControl::Human, SeatControl::Cpu];
    let (mut baseline, baseline_planner) =
        running_driver_with_planner(&controls, Some(CpuDifficulty::Hard), &[SeatId::Two]);
    let (mut measured, measured_planner) =
        running_driver_with_planner(&controls, Some(CpuDifficulty::Hard), &[SeatId::Two]);
    measured.enable_submission_cost_for_experiment().unwrap();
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
    let snapshot = measured.disable_submission_cost_for_experiment().unwrap();
    assert!(snapshot.seats[SeatId::Two.index()].ordinary.attempts > 0);
    assert_eq!(measured.take_submission_cost_for_experiment(), None);
}
