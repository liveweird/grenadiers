use std::sync::{
    Arc,
    atomic::AtomicBool,
    mpsc::{Receiver, TryRecvError},
};

use grenadiers_core::room::CpuProfile;

use super::{WorkerCostLedger, install_worker_cost_clock_for_test};
use crate::game::rooms::cpu::{CpuPlanner, tests::job};

fn profiles() -> [Option<CpuProfile>; 4] {
    [None, Some(CpuProfile::HARD_V70), None, None]
}

fn submit_and_pump(planner: &CpuPlanner) {
    let (submitted, receiver) = job(Arc::new(AtomicBool::new(true)));
    let submitted = planner.try_submit(submitted);
    assert!(submitted);
    let report = planner.pump_for_test(1);
    let result = receive(receiver);
    assert_eq!(report.delivered, 1);
    assert!(result.is_ok());
}

fn receive<T>(receiver: Receiver<T>) -> Result<T, TryRecvError> {
    receiver.try_recv()
}

#[test]
fn repeated_worker_snapshots_are_shared_non_destructive_and_take_still_resets() {
    let remaining = install_worker_cost_clock_for_test(&[]);
    assert_eq!(remaining, 0);
    let planner = CpuPlanner::without_workers();
    let clone = planner.clone();
    let enabled = planner.enable_worker_cost_for_experiment(profiles());
    assert_eq!(enabled, Ok(()));

    let empty = planner.snapshot_worker_cost_for_experiment();
    let repeated = clone.snapshot_worker_cost_for_experiment();
    assert_eq!(empty, repeated);
    assert_eq!(empty.unwrap().profiles, profiles());

    submit_and_pump(&planner);
    let first = clone.snapshot_worker_cost_for_experiment().unwrap();
    submit_and_pump(&clone);
    let second = planner.snapshot_worker_cost_for_experiment().unwrap();
    assert_eq!(first.unattributed.execution.jobs, 1);
    assert_eq!(second.unattributed.execution.jobs, 2);

    let taken = clone.take_worker_cost_for_experiment();
    let reset = planner.snapshot_worker_cost_for_experiment();
    assert_eq!(taken, Some(second));
    assert_eq!(reset.unwrap().unattributed, Default::default());
}

#[test]
fn worker_snapshot_rejects_an_obviously_incomplete_bucket() {
    let mut ledger = WorkerCostLedger::new(profiles());
    ledger.snapshot.unattributed.dequeue.jobs = 1;

    assert_eq!(ledger.snapshot(), None);

    ledger.snapshot.unattributed.execution.jobs = 1;
    assert_eq!(ledger.snapshot(), Some(ledger.snapshot));
}

#[test]
fn disabled_ineligible_and_disabled_again_worker_snapshots_read_no_clock() {
    let remaining = install_worker_cost_clock_for_test(&[71]);
    assert_eq!(remaining, 0);
    let planner = CpuPlanner::without_workers();
    let disabled = planner.snapshot_worker_cost_for_experiment();
    let empty_enable = planner.enable_worker_cost_for_experiment([None; 4]);
    let unsupported_enable = planner.enable_worker_cost_for_experiment([
        None,
        Some(CpuProfile::RECOVERY_V62_EASY),
        None,
        None,
    ]);
    assert_eq!(disabled, None);
    assert_eq!(empty_enable, Err(()));
    assert_eq!(unsupported_enable, Err(()));

    let enabled = planner.enable_worker_cost_for_experiment(profiles());
    assert_eq!(enabled, Ok(()));
    let before_disable = planner.snapshot_worker_cost_for_experiment();
    let disabled_snapshot = planner.disable_worker_cost_for_experiment();
    let after_disable = planner.snapshot_worker_cost_for_experiment();
    let clocks_remaining = install_worker_cost_clock_for_test(&[]);
    assert!(before_disable.is_some());
    assert_eq!(disabled_snapshot, before_disable);
    assert_eq!(after_disable, None);
    assert_eq!(clocks_remaining, 1);

    let real = CpuPlanner::new().unwrap();
    let real_enable = real.enable_worker_cost_for_experiment(profiles());
    let real_snapshot = real.snapshot_worker_cost_for_experiment();
    assert_eq!(real_enable, Err(()));
    assert_eq!(real_snapshot, None);
}
