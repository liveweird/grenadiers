use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc::{Receiver, TryRecvError, sync_channel},
};

use grenadiers_core::{cpu::policy::UtilityMemory, game::SeatId, room::CpuProfile};

use super::{
    CpuPlanner, WorkerCostSnapshot,
    tests::job,
    worker::{
        ClockStep, PlanJob, PlanResult, install_worker_cost_clock_for_test,
        install_worker_cost_clock_steps_for_test,
    },
};

fn profiles() -> [Option<CpuProfile>; 4] {
    [None, Some(CpuProfile::HARD_V70), None, None]
}

fn set_clock(values: &[u64]) {
    let remaining = install_worker_cost_clock_for_test(values);
    assert_eq!(remaining, 0);
}

fn enable(planner: &CpuPlanner) {
    let enabled = planner.enable_worker_cost_for_experiment(profiles());
    assert_eq!(enabled, Ok(()));
}

fn submit(planner: &CpuPlanner, job: PlanJob) {
    let submitted = planner.try_submit(job);
    assert!(submitted);
}

fn take(planner: &CpuPlanner) -> WorkerCostSnapshot {
    let snapshot = planner.take_worker_cost_for_experiment();
    assert!(snapshot.is_some());
    snapshot.unwrap()
}

fn receive(receiver: Receiver<PlanResult>) -> Result<PlanResult, std::sync::mpsc::RecvError> {
    receiver.recv()
}

fn assert_consistent(snapshot: WorkerCostSnapshot) {
    for cost in snapshot.seats.into_iter().chain([snapshot.unattributed]) {
        assert_eq!(cost.dequeue.jobs, cost.execution.jobs);
        assert_eq!(
            cost.execution.jobs,
            cost.execution.delivered
                + cost.execution.cancelled_before_plan
                + cost.execution.cancelled_after_plan
                + cost.execution.failed
                + cost.execution.dropped_full
                + cost.execution.dropped_disconnected
        );
        assert_eq!(
            cost.execution.gross_nanos,
            cost.execution.elapsed_nanos + cost.execution.excluded_nanos
        );
        assert_eq!(
            cost.execution.diagnostic_preparations,
            cost.execution.jobs - cost.execution.cancelled_before_plan
        );
        assert!(
            cost.execution.witness_callbacks
                <= cost.execution.jobs
                    - cost.execution.cancelled_before_plan
                    - cost.execution.failed
        );
    }
}

#[test]
fn exact_clock_excludes_diagnostic_preparation_and_complete_witness_callback() {
    set_clock(&[10, 15, 20, 22, 29, 40, 51, 80]);
    let planner = CpuPlanner::without_workers();
    enable(&planner);
    let (submitted, result) = job(Arc::new(AtomicBool::new(true)));
    submit(&planner, submitted);

    let report = planner.pump_for_test_witnessing(1, |_| {});
    let received = receive(result);
    assert_eq!((report.delivered, report.planner_times.len()), (1, 1));
    assert!(received.is_ok());

    let snapshot = take(&planner);
    assert_eq!(snapshot.profiles, profiles());
    assert_eq!(snapshot.seats, [Default::default(); 4]);
    assert_eq!(snapshot.unattributed.dequeue.elapsed_nanos, 5);
    assert_eq!(snapshot.unattributed.dequeue.jobs, 1);
    assert_eq!(snapshot.unattributed.execution.gross_nanos, 60);
    assert_eq!(snapshot.unattributed.execution.excluded_nanos, 18);
    assert_eq!(snapshot.unattributed.execution.elapsed_nanos, 42);
    assert_eq!(snapshot.unattributed.execution.delivered, 1);
    assert_eq!(snapshot.unattributed.execution.diagnostic_preparations, 1);
    assert_eq!(snapshot.unattributed.execution.witness_callbacks, 1);
    assert_consistent(snapshot);
}

#[test]
fn gross_end_clock_runs_after_owned_cancelled_job_cleanup() {
    let live = Arc::new(AtomicBool::new(false));
    let observed_cleanup = Arc::new(AtomicBool::new(false));
    let (submitted, result) = job(Arc::clone(&live));
    let hook_live = Arc::clone(&live);
    let hook_observed = Arc::clone(&observed_cleanup);
    let end_hook = move || {
        let strong_count = Arc::strong_count(&hook_live);
        let disconnected = matches!(result.try_recv(), Err(TryRecvError::Disconnected));
        hook_observed.store(strong_count == 2 && disconnected, Ordering::Release);
        assert_eq!(strong_count, 2);
        assert!(disconnected);
    };
    let installed = install_worker_cost_clock_steps_for_test(vec![
        ClockStep {
            nanos: 10,
            hook: None,
        },
        ClockStep {
            nanos: 15,
            hook: None,
        },
        ClockStep {
            nanos: 20,
            hook: None,
        },
        ClockStep {
            nanos: 80,
            hook: Some(Box::new(end_hook)),
        },
    ]);
    assert_eq!(installed, 0);
    let planner = CpuPlanner::without_workers();
    enable(&planner);
    submit(&planner, submitted);

    let report = planner.pump_for_test(1);
    let snapshot = take(&planner);
    assert_eq!(report.cancelled, 1);
    assert!(observed_cleanup.load(Ordering::Acquire));
    assert_eq!(snapshot.unattributed.execution.gross_nanos, 60);
}

#[test]
fn ledger_distinguishes_all_six_execution_outcomes_and_legacy_counts() {
    set_clock(&[]);
    let planner = CpuPlanner::without_workers();
    enable(&planner);

    let (cancelled_before, before_result) = job(Arc::new(AtomicBool::new(false)));
    submit(&planner, cancelled_before);
    let before = planner.pump_for_test(1);
    let before_result = receive(before_result);
    assert_eq!((before.cancelled, before.work.as_slice()), (1, &[0][..]));
    assert!(before_result.is_err());

    let after_live = Arc::new(AtomicBool::new(true));
    let (cancelled_after, after_result) = job(Arc::clone(&after_live));
    submit(&planner, cancelled_after);
    let after = planner.pump_for_test_witnessing(1, |_| {
        after_live.store(false, Ordering::Release);
    });
    let after_result = receive(after_result);
    assert_eq!((after.cancelled, after.planner_times.len()), (1, 1));
    assert!(after_result.is_err());

    let (mut failed, failed_result) = job(Arc::new(AtomicBool::new(true)));
    let mut wrong = failed.memory.key();
    wrong.world.physical_round += 1;
    failed.memory = UtilityMemory::new(wrong);
    submit(&planner, failed);
    let failed = planner.pump_for_test(1);
    let failed_result = receive(failed_result);
    assert_eq!(failed.failed, 1);
    assert!(failed_result.is_err());

    let (delivered, delivered_result) = job(Arc::new(AtomicBool::new(true)));
    submit(&planner, delivered);
    let delivered = planner.pump_for_test(1);
    let delivered_result = receive(delivered_result);
    assert_eq!(delivered.delivered, 1);
    assert!(delivered_result.is_ok());

    let (disconnected, disconnected_result) = job(Arc::new(AtomicBool::new(true)));
    drop(disconnected_result);
    submit(&planner, disconnected);
    let disconnected = planner.pump_for_test(1);
    assert_eq!(disconnected.dropped, 1);

    let (mut full, original_result) = job(Arc::new(AtomicBool::new(true)));
    drop(original_result);
    let (full_sender, full_receiver) = sync_channel(0);
    full.result = full_sender;
    submit(&planner, full);
    let full = planner.pump_for_test(1);
    drop(full_receiver);
    assert_eq!(full.dropped, 1);

    let snapshot = take(&planner);
    let execution = snapshot.unattributed.execution;
    assert_eq!(snapshot.unattributed.dequeue.jobs, 6);
    assert_eq!(execution.jobs, 6);
    assert_eq!(execution.delivered, 1);
    assert_eq!(execution.cancelled_before_plan, 1);
    assert_eq!(execution.cancelled_after_plan, 1);
    assert_eq!(execution.failed, 1);
    assert_eq!(execution.dropped_full, 1);
    assert_eq!(execution.dropped_disconnected, 1);
    assert_consistent(snapshot);
}

#[test]
fn lifecycle_is_shared_across_clones_and_take_resets_without_disabling() {
    set_clock(&[]);
    let planner = CpuPlanner::without_workers();
    let clone = planner.clone();
    enable(&planner);
    let (submitted, result) = job(Arc::new(AtomicBool::new(true)));
    submit(&clone, submitted);
    let report = planner.pump_for_test(1);
    let result = receive(result);
    assert_eq!(report.delivered, 1);
    assert!(result.is_ok());

    let first = take(&clone);
    let reset = take(&planner);
    assert_eq!(first.unattributed.execution.jobs, 1);
    assert_eq!(reset.profiles, profiles());
    assert_eq!(reset.seats, [Default::default(); 4]);
    assert_eq!(reset.unattributed, Default::default());
    let disabled = clone.disable_worker_cost_for_experiment();
    let after_disable = planner.take_worker_cost_for_experiment();
    assert_eq!(disabled, Some(reset));
    assert_eq!(after_disable, None);
}

#[test]
fn enable_rejects_empty_unsupported_active_and_real_worker_configurations() {
    let empty = CpuPlanner::without_workers();
    let empty_result = empty.enable_worker_cost_for_experiment([None; 4]);
    assert_eq!(empty_result, Err(()));

    let unsupported = CpuPlanner::without_workers();
    let unsupported_result = unsupported.enable_worker_cost_for_experiment([
        None,
        Some(CpuProfile::RECOVERY_V62_EASY),
        None,
        None,
    ]);
    assert_eq!(unsupported_result, Err(()));

    let active = CpuPlanner::without_workers();
    enable(&active);
    let active_result = active.enable_worker_cost_for_experiment(profiles());
    assert_eq!(active_result, Err(()));

    let real = CpuPlanner::new().unwrap();
    let real_result = real.enable_worker_cost_for_experiment(profiles());
    assert_eq!(real_result, Err(()));
}

#[test]
fn disabled_pump_reads_no_worker_cost_clock_and_records_no_samples() {
    set_clock(&[1]);
    let planner = CpuPlanner::without_workers();
    let (submitted, result) = job(Arc::new(AtomicBool::new(true)));
    submit(&planner, submitted);
    let report = planner.pump_for_test(1);
    let result = receive(result);
    let snapshot = planner.take_worker_cost_for_experiment();
    let remaining = install_worker_cost_clock_for_test(&[]);
    assert_eq!(report.delivered, 1);
    assert!(result.is_ok());
    assert_eq!(snapshot, None);
    assert_eq!(remaining, 1);
}

#[test]
fn empty_polls_and_queue_overflow_add_no_worker_cost_jobs() {
    set_clock(&[]);
    let planner = CpuPlanner::without_workers();
    enable(&planner);
    let empty = planner.pump_for_test(1);
    assert_eq!(empty.dequeued, 0);
    for _ in 0..32 {
        let (submitted, _) = job(Arc::new(AtomicBool::new(false)));
        submit(&planner, submitted);
    }
    let (overflow, _) = job(Arc::new(AtomicBool::new(false)));
    let overflow = planner.try_submit(overflow);
    let report = planner.pump_for_test(usize::MAX);
    assert!(!overflow);
    assert_eq!(report.dequeued, 32);
    let snapshot = take(&planner);
    assert_eq!(snapshot.unattributed.dequeue.jobs, 32);
    assert_eq!(snapshot.unattributed.execution.jobs, 32);
    assert_consistent(snapshot);
}

#[test]
fn numeric_dtos_serialize_with_camel_case_fields() {
    let json = serde_json::to_value(super::SeatWorkerCost {
        dequeue: super::SuccessfulDequeueCost {
            elapsed_nanos: 7,
            jobs: 3,
        },
        execution: super::WorkerExecutionCost {
            gross_nanos: 9,
            excluded_nanos: 4,
            elapsed_nanos: 5,
            jobs: 3,
            cancelled_before_plan: 2,
            dropped_disconnected: 1,
            diagnostic_preparations: 1,
            ..Default::default()
        },
    })
    .unwrap();
    assert_eq!(json["dequeue"]["elapsedNanos"], 7);
    assert_eq!(json["execution"]["grossNanos"], 9);
    assert_eq!(json["execution"]["cancelledBeforePlan"], 2);
    assert_eq!(json["execution"]["droppedDisconnected"], 1);
    assert!(json["execution"].get("gross_nanos").is_none());
}

#[test]
fn unknown_origin_remains_unattributed() {
    set_clock(&[]);
    let planner = CpuPlanner::without_workers();
    enable(&planner);
    let (submitted, result) = job(Arc::new(AtomicBool::new(true)));
    submit(&planner, submitted);
    let report = planner.pump_for_test(1);
    let result = receive(result);
    assert_eq!(report.delivered, 1);
    assert!(result.is_ok());
    let snapshot = take(&planner);
    assert_eq!(snapshot.seats, [Default::default(); 4]);
    assert_eq!(snapshot.unattributed.execution.jobs, 1);
}

#[test]
fn mismatched_recipient_and_profile_each_remain_unattributed() {
    for wrong_recipient in [true, false] {
        set_clock(&[]);
        let planner = CpuPlanner::without_workers();
        let (mut submitted, result) = job(Arc::new(AtomicBool::new(true)));
        let recipient = submitted.observation.parts().recipient;
        let seat = if wrong_recipient {
            if recipient == SeatId::One {
                SeatId::Two
            } else {
                SeatId::One
            }
        } else {
            recipient
        };
        let mut configured = [None; 4];
        configured[seat.index()] = Some(CpuProfile::HARD_V70);
        let enabled = planner.enable_worker_cost_for_experiment(configured);
        assert!(enabled.is_ok());
        submitted.origin = Some(super::worker::WorkerOrigin {
            seat,
            profile: if wrong_recipient {
                CpuProfile::HARD_V70
            } else {
                CpuProfile::RECOVERY_V62_STANDARD
            },
        });
        submit(&planner, submitted);
        let report = planner.pump_for_test(1);
        let result = receive(result);
        assert_eq!(report.delivered, 1);
        assert!(result.is_ok());
        let snapshot = take(&planner);
        assert_eq!(snapshot.seats, [Default::default(); 4]);
        assert_eq!(snapshot.unattributed.dequeue.jobs, 1);
        assert_eq!(snapshot.unattributed.execution.jobs, 1);
        assert_consistent(snapshot);
    }
}
