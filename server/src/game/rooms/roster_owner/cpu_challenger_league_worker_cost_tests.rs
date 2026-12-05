use grenadiers_core::room::CpuProfile;

use super::worker_cost;
use crate::game::rooms::cpu::{
    SeatWorkerCost, SuccessfulDequeueCost, WorkerCostSnapshot, WorkerExecutionCost,
};

fn seat_cost(jobs: u64) -> SeatWorkerCost {
    SeatWorkerCost {
        dequeue: SuccessfulDequeueCost {
            elapsed_nanos: jobs * 2,
            jobs,
        },
        execution: WorkerExecutionCost {
            gross_nanos: jobs * 7,
            elapsed_nanos: jobs * 5,
            excluded_nanos: jobs * 2,
            jobs,
            delivered: jobs,
            diagnostic_preparations: jobs,
            ..WorkerExecutionCost::default()
        },
    }
}

fn snapshot(
    profiles: [Option<CpuProfile>; 4],
    one: SeatWorkerCost,
    two: SeatWorkerCost,
    unattributed: SeatWorkerCost,
) -> WorkerCostSnapshot {
    WorkerCostSnapshot {
        profiles,
        seats: [
            one,
            two,
            SeatWorkerCost::default(),
            SeatWorkerCost::default(),
        ],
        unattributed,
    }
}

#[test]
fn worker_report_preserves_three_lifecycles_and_shared_numeric_dtos() {
    let profiles = [
        Some(CpuProfile::HARD_V70),
        Some(CpuProfile::RECOVERY_V62_STANDARD),
        None,
        None,
    ];
    let setup = snapshot(
        profiles,
        seat_cost(1),
        seat_cost(2),
        SeatWorkerCost::default(),
    );
    let running = snapshot(
        profiles,
        seat_cost(3),
        seat_cost(4),
        SeatWorkerCost::default(),
    );
    let terminal = snapshot(
        profiles,
        seat_cost(5),
        seat_cost(6),
        SeatWorkerCost::default(),
    );

    let report = worker_cost::report(Some(setup), Some(running), Some(terminal))
        .expect("complete worker coverage");

    assert_eq!(report.scope, "authentic-worker-pump-v1");
    assert!(!report.complete_controller_compute);
    assert_eq!(report.memory, "unmeasured");
    assert_eq!(report.resource_acceptance, "pending-threshold");
    assert!(report.attribution_complete);
    assert_eq!(report.seats.len(), 2);
    assert_eq!(report.seats[0].seat, "one");
    assert_eq!(report.seats[0].profile, "hard-v70-authentic-driver");
    assert_eq!(report.seats[0].setup.execution.jobs, 1);
    assert_eq!(report.seats[0].running.execution.jobs, 3);
    assert_eq!(report.seats[0].terminal_drain.execution.jobs, 5);
    assert_eq!(report.seats[1].seat, "two");
    assert_eq!(report.seats[1].profile, "standard-v62-authentic-driver");
    assert_eq!(report.seats[1].setup.execution.jobs, 2);
    assert_eq!(report.seats[1].running.execution.jobs, 4);
    assert_eq!(report.seats[1].terminal_drain.execution.jobs, 6);
    assert_eq!(
        serde_json::to_value(report.seats[0].setup).expect("serialize shared worker DTO")["execution"]
            ["grossNanos"],
        7
    );
}

#[test]
fn worker_report_retains_unattributed_work_and_marks_attribution_incomplete() {
    let profiles = [Some(CpuProfile::HARD_V70), None, None, None];
    let report = worker_cost::report(
        Some(snapshot(
            profiles,
            seat_cost(1),
            SeatWorkerCost::default(),
            seat_cost(2),
        )),
        Some(snapshot(
            profiles,
            seat_cost(3),
            SeatWorkerCost::default(),
            seat_cost(4),
        )),
        Some(snapshot(
            profiles,
            seat_cost(5),
            SeatWorkerCost::default(),
            seat_cost(6),
        )),
    )
    .expect("worker report with explicit unattributed bucket");

    assert!(!report.attribution_complete);
    assert_eq!(report.unattributed.setup.execution.jobs, 2);
    assert_eq!(report.unattributed.running.execution.jobs, 4);
    assert_eq!(report.unattributed.terminal_drain.execution.jobs, 6);
}

#[test]
fn worker_report_rejects_missing_mismatched_or_empty_profile_coverage() {
    let hard = [Some(CpuProfile::HARD_V70), None, None, None];
    let standard = [Some(CpuProfile::RECOVERY_V62_STANDARD), None, None, None];
    let hard_snapshot = snapshot(
        hard,
        SeatWorkerCost::default(),
        SeatWorkerCost::default(),
        SeatWorkerCost::default(),
    );
    let standard_snapshot = snapshot(
        standard,
        SeatWorkerCost::default(),
        SeatWorkerCost::default(),
        SeatWorkerCost::default(),
    );

    assert!(worker_cost::report(None, Some(hard_snapshot), Some(hard_snapshot)).is_none());
    assert!(
        worker_cost::report(
            Some(hard_snapshot),
            Some(standard_snapshot),
            Some(hard_snapshot),
        )
        .is_none()
    );
    assert!(
        worker_cost::report(
            Some(WorkerCostSnapshot::default()),
            Some(WorkerCostSnapshot::default()),
            Some(WorkerCostSnapshot::default()),
        )
        .is_none()
    );
}
