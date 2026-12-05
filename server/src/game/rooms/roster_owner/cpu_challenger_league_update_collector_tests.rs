use grenadiers_core::game::SeatId;

use super::{
    Focal, LeagueCase, ReferenceProfile,
    control_report::LaboratoryCostRouting,
    update_collector::{CollectionError, CollectorInputs, UpdateCostCollector},
    update_collector_finish::FinalAuthorities,
    update_delta::DeltaError,
};
use crate::game::rooms::{
    cpu::{
        PumpReport, SeatWorkerCost, SuccessfulDequeueCost, WorkerCostSnapshot, WorkerExecutionCost,
    },
    roster_owner::driver::authentic_cost::{AuthenticCostSnapshot, PhaseProjectionCost},
};

pub(super) fn case() -> LeagueCase {
    LeagueCase {
        label: "update-collector-test",
        arena_seed: 11,
        simulation_seed: 101,
        focal_seed: 47,
        reference_seed: 31,
        focal: Focal::Hard70,
        focal_seat: SeatId::One,
        reference: ReferenceProfile::Hard70,
    }
}

pub(super) fn search_case() -> LeagueCase {
    LeagueCase {
        focal: Focal::Search,
        reference: ReferenceProfile::Hard70,
        ..case()
    }
}

pub(super) fn inputs(
    authentic: Option<AuthenticCostSnapshot>,
    worker: Option<WorkerCostSnapshot>,
) -> CollectorInputs<'static> {
    CollectorInputs {
        authentic,
        worker,
        laboratory_projection: None,
        laboratory_control: None,
        laboratory_decisions: [(0, 0); 4],
    }
}

pub(super) fn authentic(projection: PhaseProjectionCost) -> AuthenticCostSnapshot {
    let mut snapshot = AuthenticCostSnapshot::default();
    for seat in [SeatId::One, SeatId::Two] {
        snapshot.active[seat.index()] = true;
        snapshot.projection[seat.index()] = projection;
    }
    snapshot
}

pub(super) fn worker() -> WorkerCostSnapshot {
    let mut snapshot = WorkerCostSnapshot::default();
    for seat in [SeatId::One, SeatId::Two] {
        snapshot.profiles[seat.index()] = Some(grenadiers_core::room::CpuProfile::HARD_V70);
    }
    snapshot
}

pub(super) fn search_snapshots() -> (AuthenticCostSnapshot, WorkerCostSnapshot) {
    let mut authentic = AuthenticCostSnapshot::default();
    authentic.active[SeatId::Two.index()] = true;
    let mut worker = WorkerCostSnapshot::default();
    worker.profiles[SeatId::Two.index()] = Some(grenadiers_core::room::CpuProfile::HARD_V70);
    (authentic, worker)
}

pub(super) fn laboratory_inputs<'a>(
    costs: &'a LaboratoryCostRouting,
    authentic: AuthenticCostSnapshot,
    worker: WorkerCostSnapshot,
) -> CollectorInputs<'a> {
    CollectorInputs {
        authentic: Some(authentic),
        worker: Some(worker),
        laboratory_projection: costs.projection.as_ref(),
        laboratory_control: costs.control.as_ref(),
        laboratory_decisions: [(0, 0); 4],
    }
}

type NativeFixture = (
    UpdateCostCollector,
    AuthenticCostSnapshot,
    WorkerCostSnapshot,
);

fn sampled_native() -> NativeFixture {
    let authentic = authentic(PhaseProjectionCost::default());
    let worker = worker();
    let mut collector =
        UpdateCostCollector::new(case(), 1, inputs(Some(authentic), Some(worker))).unwrap();
    collector.sample(inputs(Some(authentic), Some(worker)));
    (collector, authentic, worker)
}

fn reconcile_native(
    collector: UpdateCostCollector,
    authentic: AuthenticCostSnapshot,
    worker: WorkerCostSnapshot,
) -> Result<super::update_series::UpdateCostReport, CollectionError> {
    collector.finish_reconciled(
        1,
        FinalAuthorities {
            running_authentic: Some(authentic),
            setup_worker: Some(worker),
            running_worker: Some(worker),
            terminal_worker: Some(worker),
            queue: &PumpReport::default(),
            final_legacy: [(0, 0); 4],
        },
    )
}

fn assert_coverage(result: Result<UpdateCostCollector, CollectionError>) {
    assert_eq!(result.err(), Some(CollectionError::CoverageChanged));
}

#[test]
fn zero_updates_and_one_zero_work_update_are_distinct() {
    let snapshot = authentic(PhaseProjectionCost::default());
    let worker = worker();
    let empty = UpdateCostCollector::new(case(), 4, inputs(Some(snapshot), Some(worker)))
        .unwrap()
        .finish(0)
        .unwrap();
    let mut one =
        UpdateCostCollector::new(case(), 4, inputs(Some(snapshot), Some(worker))).unwrap();
    one.sample(inputs(Some(snapshot), Some(worker)));
    let one = one.finish(1).unwrap();

    assert_eq!(empty.running_updates, 0);
    assert_eq!(one.running_updates, 1);
    assert!(
        one.seats[0]
            .phases
            .iter()
            .all(|series| series.values_nanos == [0] && series.counts == [0])
    );
}

#[test]
fn missing_and_regressing_snapshots_are_retained_until_finalization() {
    let baseline = authentic(PhaseProjectionCost::default());
    let worker = worker();
    let mut missing =
        UpdateCostCollector::new(case(), 1, inputs(Some(baseline), Some(worker))).unwrap();
    missing.sample(inputs(None, None));
    let mut regressing =
        UpdateCostCollector::new(case(), 2, inputs(Some(baseline), Some(worker))).unwrap();
    regressing.sample(inputs(
        Some(authentic(PhaseProjectionCost {
            elapsed_nanos: 8,
            attempts: 2,
            succeeded: 2,
            failed: 0,
        })),
        Some(worker),
    ));
    regressing.sample(inputs(
        Some(authentic(PhaseProjectionCost {
            elapsed_nanos: 7,
            attempts: 1,
            succeeded: 1,
            failed: 0,
        })),
        Some(worker),
    ));

    assert_eq!(missing.finish(1), Err(CollectionError::MissingSnapshot));
    assert_eq!(
        regressing.finish(2),
        Err(CollectionError::Delta(DeltaError::CounterRegression))
    );
}

#[test]
fn unattributed_worker_jobs_remain_in_separate_series() {
    let authentic = authentic(PhaseProjectionCost::default());
    let mut worker = worker();
    let mut collector =
        UpdateCostCollector::new(case(), 1, inputs(Some(authentic), Some(worker))).unwrap();
    worker.unattributed = SeatWorkerCost {
        dequeue: SuccessfulDequeueCost {
            elapsed_nanos: 3,
            jobs: 1,
        },
        execution: WorkerExecutionCost {
            gross_nanos: 5,
            elapsed_nanos: 5,
            jobs: 1,
            delivered: 1,
            diagnostic_preparations: 1,
            ..WorkerExecutionCost::default()
        },
    };
    collector.sample(inputs(Some(authentic), Some(worker)));
    let report = collector.finish(1).unwrap();
    let unattributed = report.unattributed_worker.unwrap();

    assert!(!report.worker_attribution_complete);
    assert_eq!(unattributed.dequeue.counts, [1]);
    assert_eq!(unattributed.dequeue.values_nanos, [3]);
    assert_eq!(unattributed.execution.counts, [1]);
    assert_eq!(unattributed.execution.values_nanos, [5]);
}

#[test]
fn expected_native_snapshots_and_profiles_are_required_at_baseline() {
    let snapshot = authentic(PhaseProjectionCost::default());
    let mut wrong_profile = worker();
    wrong_profile.profiles[SeatId::One.index()] =
        Some(grenadiers_core::room::CpuProfile::RECOVERY_V62_STANDARD);

    assert_eq!(
        UpdateCostCollector::new(case(), 1, inputs(None, None)).err(),
        Some(CollectionError::MissingSnapshot)
    );
    assert_eq!(
        UpdateCostCollector::new(case(), 1, inputs(Some(snapshot), None)).err(),
        Some(CollectionError::MissingSnapshot)
    );
    assert_eq!(
        UpdateCostCollector::new(case(), 1, inputs(Some(snapshot), Some(wrong_profile))).err(),
        Some(CollectionError::CoverageChanged)
    );
}

#[test]
fn laboratory_rows_and_identities_are_required_at_baseline() {
    let league_case = search_case();
    let (search_authentic, search_worker) = search_snapshots();
    let missing = LaboratoryCostRouting::default();
    let mut wrong = LaboratoryCostRouting::new(true, league_case, true, false);
    wrong.projection.as_mut().unwrap().seats[0].controller_identity = "wrong-controller";

    assert_eq!(
        UpdateCostCollector::new(
            league_case,
            1,
            laboratory_inputs(&missing, search_authentic, search_worker),
        )
        .err(),
        Some(CollectionError::CoverageChanged)
    );
    assert_eq!(
        UpdateCostCollector::new(
            league_case,
            1,
            laboratory_inputs(&wrong, search_authentic, search_worker),
        )
        .err(),
        Some(CollectionError::CoverageChanged)
    );
}

#[test]
fn laboratory_projection_non_primary_regression_is_retained() {
    let league_case = search_case();
    let (search_authentic, search_worker) = search_snapshots();
    let mut costs = LaboratoryCostRouting::new(true, league_case, true, false);
    let mut collector = UpdateCostCollector::new(
        league_case,
        2,
        laboratory_inputs(&costs, search_authentic, search_worker),
    )
    .unwrap();
    costs.projection.as_mut().unwrap().seats[0].running = PhaseProjectionCost {
        elapsed_nanos: 8,
        attempts: 2,
        succeeded: 2,
        failed: 0,
    };
    collector.sample(laboratory_inputs(&costs, search_authentic, search_worker));
    costs.projection.as_mut().unwrap().seats[0].running = PhaseProjectionCost {
        elapsed_nanos: 8,
        attempts: 2,
        succeeded: 1,
        failed: 1,
    };
    collector.sample(laboratory_inputs(&costs, search_authentic, search_worker));

    assert_eq!(
        collector.finish(2),
        Err(CollectionError::Delta(DeltaError::CounterRegression))
    );
}

#[test]
fn final_reconciliation_rejects_raw_series_that_disagree_with_running_ledgers() {
    let (mut collector, authentic, worker) = sampled_native();
    collector.seats[0].phases[0].values_nanos[0] = 1;
    assert_eq!(
        reconcile_native(collector, authentic, worker),
        Err(CollectionError::Reconciliation)
    );
}

#[test]
fn final_reconciliation_rejects_short_unattributed_worker_vectors() {
    let (mut missing_dequeue_value, authentic, worker) = sampled_native();
    missing_dequeue_value
        .unattributed_worker
        .as_mut()
        .unwrap()
        .dequeue
        .values_nanos
        .pop();
    let (mut missing_execution_count, _, _) = sampled_native();
    missing_execution_count
        .unattributed_worker
        .as_mut()
        .unwrap()
        .execution
        .counts
        .pop();
    for collector in [missing_dequeue_value, missing_execution_count] {
        assert_eq!(
            reconcile_native(collector, authentic, worker),
            Err(CollectionError::Reconciliation)
        );
    }
}

#[test]
fn nonzero_post_setup_baselines_are_rejected() {
    let nonzero_projection = authentic(PhaseProjectionCost {
        elapsed_nanos: 1,
        attempts: 1,
        succeeded: 1,
        failed: 0,
    });
    let mut nonzero_worker = worker();
    nonzero_worker.unattributed = SeatWorkerCost {
        dequeue: SuccessfulDequeueCost {
            elapsed_nanos: 1,
            jobs: 1,
        },
        execution: WorkerExecutionCost {
            gross_nanos: 1,
            elapsed_nanos: 1,
            jobs: 1,
            delivered: 1,
            diagnostic_preparations: 1,
            ..WorkerExecutionCost::default()
        },
    };
    let league_case = search_case();
    let (search_authentic, search_worker) = search_snapshots();
    let mut costs = LaboratoryCostRouting::new(true, league_case, true, false);
    costs.projection.as_mut().unwrap().seats[0].running = PhaseProjectionCost {
        elapsed_nanos: 1,
        attempts: 1,
        succeeded: 1,
        failed: 0,
    };
    let mut decisions = laboratory_inputs(&costs, search_authentic, search_worker);
    decisions.laboratory_decisions[league_case.focal_seat.index()] = (1, 1);
    assert_coverage(UpdateCostCollector::new(
        case(),
        0,
        inputs(Some(nonzero_projection), Some(worker())),
    ));
    assert_coverage(UpdateCostCollector::new(
        case(),
        0,
        inputs(
            Some(authentic(PhaseProjectionCost::default())),
            Some(nonzero_worker),
        ),
    ));
    assert_coverage(UpdateCostCollector::new(league_case, 0, decisions));
}
