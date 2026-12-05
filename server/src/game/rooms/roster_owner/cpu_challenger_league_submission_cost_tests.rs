use grenadiers_core::game::SeatId;
use serde_json::Value;

use super::{
    AuthenticProjectionCost, AuthenticSubmissionCost, AuthenticWorkerCost, Focal, LeagueCase,
    LeagueReport, ReferenceProfile, run_with_authentic_cost,
};
use crate::game::rooms::cpu::SeatWorkerCost;
use crate::game::rooms::roster_owner::driver::authentic_cost::AuthenticCostSnapshot;

fn case(
    label: &'static str,
    focal: Focal,
    focal_seat: SeatId,
    reference: ReferenceProfile,
) -> LeagueCase {
    LeagueCase {
        label,
        arena_seed: 31,
        simulation_seed: 47,
        focal_seed: 59,
        reference_seed: 61,
        focal,
        focal_seat,
        reference,
    }
}

pub(super) fn assert_nontiming_parity(enabled: &LeagueReport, disabled: &LeagueReport) {
    fn remove_timing_fields(report: &LeagueReport) -> Value {
        let mut value = serde_json::to_value(report).expect("serialize parity report");
        let root = value.as_object_mut().expect("league report object");
        root.remove("authenticSubmissionCost");
        root.remove("authenticProjectionCost");
        root.remove("authenticObservationCost");
        root.remove("authenticServiceCost");
        root.remove("authenticWorkerCost");
        root.remove("laboratoryControlCost");
        root.remove("laboratoryProjectionCost");
        root.remove("updateCost");
        root.remove("waitMetricStartCaptureTimeNanos");
        root["queue"]
            .as_object_mut()
            .expect("queue object")
            .remove("timeNanos");
        for side in root["sides"].as_array_mut().expect("sides array") {
            let side = side.as_object_mut().expect("side object");
            side.remove("controllerTimeNanos");
            if let Some(wait) = side
                .get_mut("finiteWaitMetrics")
                .and_then(Value::as_object_mut)
            {
                wait.remove("evaluatorTimeNanos");
            }
        }
        value
    }

    assert_eq!(
        remove_timing_fields(enabled),
        remove_timing_fields(disabled)
    );
}

fn assert_balanced(cost: &AuthenticSubmissionCost) {
    assert_eq!(cost.scope, "authentic-submission-v1");
    assert!(!cost.complete_controller_compute);
    assert_eq!(cost.resource_acceptance, "pending-threshold");
    assert_eq!(cost.memory, "unmeasured");
    for seat in &cost.seats {
        for lifecycle in [&seat.setup, &seat.running] {
            for phase in [&lifecycle.ordinary, &lifecycle.refuge] {
                assert_eq!(phase.attempts, phase.enqueued + phase.declined);
            }
        }
    }
}

fn assert_projection_balanced(cost: &AuthenticProjectionCost) {
    assert_eq!(cost.scope, "authentic-projection-v1");
    assert!(!cost.complete_controller_compute);
    assert_eq!(cost.resource_acceptance, "pending-threshold");
    assert_eq!(cost.memory, "unmeasured");
    for seat in &cost.seats {
        for phase in [&seat.setup, &seat.running] {
            assert_eq!(phase.attempts, phase.succeeded + phase.failed);
        }
    }
}

fn assert_worker_reconciles(report: &LeagueReport, cost: &AuthenticWorkerCost) {
    assert_eq!(cost.scope, "authentic-worker-pump-v1");
    assert!(!cost.complete_controller_compute);
    assert_eq!(cost.resource_acceptance, "pending-threshold");
    assert_eq!(cost.memory, "unmeasured");
    assert!(cost.attribution_complete);

    let lifecycles = cost
        .seats
        .iter()
        .flat_map(|seat| [&seat.setup, &seat.running, &seat.terminal_drain])
        .chain([
            &cost.unattributed.setup,
            &cost.unattributed.running,
            &cost.unattributed.terminal_drain,
        ]);
    let mut total = SeatWorkerCost::default();
    for lifecycle in lifecycles {
        assert_eq!(lifecycle.dequeue.jobs, lifecycle.execution.jobs);
        assert_eq!(
            lifecycle.execution.gross_nanos,
            lifecycle.execution.elapsed_nanos + lifecycle.execution.excluded_nanos
        );
        assert_eq!(
            lifecycle.execution.jobs,
            lifecycle.execution.delivered
                + lifecycle.execution.cancelled_before_plan
                + lifecycle.execution.cancelled_after_plan
                + lifecycle.execution.failed
                + lifecycle.execution.dropped_full
                + lifecycle.execution.dropped_disconnected
        );
        assert_eq!(
            lifecycle.execution.diagnostic_preparations,
            lifecycle.execution.jobs - lifecycle.execution.cancelled_before_plan
        );
        assert!(
            lifecycle.execution.witness_callbacks
                <= lifecycle.execution.jobs
                    - lifecycle.execution.cancelled_before_plan
                    - lifecycle.execution.failed
        );
        total.dequeue.jobs += lifecycle.dequeue.jobs;
        total.execution.delivered += lifecycle.execution.delivered;
        total.execution.cancelled_before_plan += lifecycle.execution.cancelled_before_plan;
        total.execution.cancelled_after_plan += lifecycle.execution.cancelled_after_plan;
        total.execution.failed += lifecycle.execution.failed;
        total.execution.dropped_full += lifecycle.execution.dropped_full;
        total.execution.dropped_disconnected += lifecycle.execution.dropped_disconnected;
    }
    assert_eq!(total.dequeue.jobs, report.queue.dequeued as u64);
    assert_eq!(total.execution.delivered, report.queue.delivered as u64);
    assert_eq!(
        total.execution.cancelled_before_plan + total.execution.cancelled_after_plan,
        report.queue.cancelled as u64
    );
    assert_eq!(total.execution.failed, report.queue.failed as u64);
    assert_eq!(
        total.execution.dropped_full + total.execution.dropped_disconnected,
        report.queue.dropped as u64
    );
}

fn enabled_and_disabled(case: LeagueCase) -> (LeagueReport, LeagueReport) {
    let enabled = run_with_authentic_cost(case, 240).expect("authentic-cost league");
    let disabled = super::run(case, 240).expect("ordinary league");
    assert_nontiming_parity(&enabled, &disabled);
    (enabled, disabled)
}

#[test]
fn mismatched_lifecycle_seat_coverage_disables_the_addon() {
    let setup = AuthenticCostSnapshot {
        active: [true, false, false, false],
        ..AuthenticCostSnapshot::default()
    };
    let running = AuthenticCostSnapshot {
        active: [false, true, false, false],
        ..AuthenticCostSnapshot::default()
    };

    let reports = super::authentic_cost::reports(Some(setup), Some(running));
    assert!(reports.submission.is_none());
    assert!(reports.projection.is_none());
    assert!(super::observation_cost::report(Some(setup), Some(running)).is_none());
    let missing = super::authentic_cost::reports(None, Some(running));
    assert!(missing.submission.is_none());
    assert!(missing.projection.is_none());
    assert!(super::observation_cost::report(None, Some(running)).is_none());
}

#[test]
fn hard70_standard62_reports_two_physical_seats_in_order_and_both_lifecycles() {
    let (enabled, disabled) = enabled_and_disabled(case(
        "submission-two-authentic",
        Focal::Hard70,
        SeatId::One,
        ReferenceProfile::Standard62,
    ));

    assert!(disabled.authentic_submission_cost.is_none());
    assert!(disabled.authentic_projection_cost.is_none());
    assert!(disabled.authentic_observation_cost.is_none());
    assert!(disabled.authentic_service_cost.is_none());
    assert!(disabled.authentic_worker_cost.is_none());
    let cost = enabled
        .authentic_submission_cost
        .as_ref()
        .expect("two authentic seats");
    assert_balanced(cost);
    let projection = enabled
        .authentic_projection_cost
        .as_ref()
        .expect("two authentic projection seats");
    assert_projection_balanced(projection);
    let worker = enabled
        .authentic_worker_cost
        .as_ref()
        .expect("two authentic worker seats");
    assert_worker_reconciles(&enabled, worker);
    assert!(enabled.authentic_observation_cost.is_some());
    assert!(enabled.authentic_service_cost.is_some());
    assert_eq!(
        cost.seats.iter().map(|seat| seat.seat).collect::<Vec<_>>(),
        ["one", "two"]
    );
    assert_eq!(
        projection
            .seats
            .iter()
            .map(|seat| seat.seat)
            .collect::<Vec<_>>(),
        ["one", "two"]
    );
    assert_eq!(
        worker
            .seats
            .iter()
            .map(|seat| (seat.seat, seat.profile))
            .collect::<Vec<_>>(),
        [
            ("one", "hard-v70-authentic-driver"),
            ("two", "standard-v62-authentic-driver")
        ]
    );
    let setup_attempts = cost
        .seats
        .iter()
        .map(|seat| seat.setup.ordinary.attempts + seat.setup.refuge.attempts)
        .sum::<u64>();
    let running_attempts = cost
        .seats
        .iter()
        .map(|seat| seat.running.ordinary.attempts + seat.running.refuge.attempts)
        .sum::<u64>();
    assert_eq!(setup_attempts, 0);
    assert!(running_attempts > 0);
    assert!(projection.seats.iter().all(|seat| {
        seat.setup.attempts > 0
            && seat.running.attempts > 0
            && seat.setup.attempts == seat.setup.succeeded + seat.setup.failed
            && seat.running.attempts == seat.running.succeeded + seat.running.failed
    }));
    assert!(enabled.shadow_exact && enabled.replay_exact);
}

#[test]
fn search_hard70_attributes_only_the_physical_reference_seat() {
    let (enabled, _) = enabled_and_disabled(case(
        "submission-reference-only",
        Focal::Search,
        SeatId::One,
        ReferenceProfile::Hard70,
    ));
    let cost = enabled
        .authentic_submission_cost
        .as_ref()
        .expect("authentic reference cost");
    assert_balanced(cost);
    assert_eq!(cost.seats.len(), 1);
    assert_eq!(cost.seats[0].seat, "two");
    let projection = enabled
        .authentic_projection_cost
        .as_ref()
        .expect("authentic reference projection cost");
    assert_projection_balanced(projection);
    assert_eq!(projection.seats.len(), 1);
    assert_eq!(projection.seats[0].seat, "two");
    assert_eq!(
        enabled.authentic_service_cost.as_ref().unwrap().seats[0].seat,
        "two"
    );
    assert_eq!(
        enabled
            .authentic_observation_cost
            .as_ref()
            .expect("authentic reference observation cost")
            .seats[0]
            .seat,
        "two"
    );
    let worker = enabled
        .authentic_worker_cost
        .as_ref()
        .expect("authentic reference worker cost");
    assert_worker_reconciles(&enabled, worker);
    assert_eq!(worker.seats.len(), 1);
    assert_eq!(worker.seats[0].seat, "two");
    assert_eq!(worker.seats[0].profile, "hard-v70-authentic-driver");
}

#[test]
fn hard70_reactive_attributes_only_the_physical_focal_seat() {
    let (enabled, disabled) = enabled_and_disabled(case(
        "submission-focal-only",
        Focal::Hard70,
        SeatId::One,
        ReferenceProfile::AggressiveReactive,
    ));
    let cost = enabled
        .authentic_submission_cost
        .as_ref()
        .expect("authentic focal cost");
    assert_balanced(cost);
    assert_eq!(cost.seats.len(), 1);
    assert_eq!(cost.seats[0].seat, "one");
    let projection = enabled
        .authentic_projection_cost
        .as_ref()
        .expect("authentic focal projection cost");
    assert_projection_balanced(projection);
    assert_eq!(projection.seats.len(), 1);
    assert_eq!(projection.seats[0].seat, "one");
    assert_eq!(
        enabled.authentic_service_cost.as_ref().unwrap().seats[0].seat,
        "one"
    );
    assert_eq!(
        enabled
            .authentic_observation_cost
            .as_ref()
            .expect("authentic focal observation cost")
            .seats[0]
            .seat,
        "one"
    );
    assert!(disabled.authentic_worker_cost.is_none());
    let worker = enabled
        .authentic_worker_cost
        .as_ref()
        .expect("authentic focal worker cost");
    assert_worker_reconciles(&enabled, worker);
    assert_eq!(worker.seats.len(), 1);
    assert_eq!(worker.seats[0].seat, "one");
    assert_eq!(worker.seats[0].profile, "hard-v70-authentic-driver");
}

#[test]
fn search_reactive_omits_the_inapplicable_addon() {
    let (enabled, disabled) = enabled_and_disabled(case(
        "submission-inapplicable",
        Focal::Search,
        SeatId::Two,
        ReferenceProfile::AggressiveReactive,
    ));
    assert!(enabled.authentic_submission_cost.is_none());
    assert!(enabled.authentic_projection_cost.is_none());
    assert!(enabled.authentic_observation_cost.is_none());
    assert!(enabled.authentic_service_cost.is_none());
    assert!(enabled.authentic_worker_cost.is_none());
    assert!(disabled.authentic_submission_cost.is_none());
    assert!(disabled.authentic_projection_cost.is_none());
    assert!(disabled.authentic_observation_cost.is_none());
    assert!(disabled.authentic_service_cost.is_none());
    assert!(disabled.authentic_worker_cost.is_none());
    let json = serde_json::to_value(enabled).expect("serialize inapplicable report");
    assert!(json.get("authenticSubmissionCost").is_none());
    assert!(json.get("authenticProjectionCost").is_none());
    assert!(json.get("authenticObservationCost").is_none());
    assert!(json.get("authenticServiceCost").is_none());
    assert!(json.get("authenticWorkerCost").is_none());
}

#[test]
#[ignore = "opt-in compact release authentic-cost probe; run alone with one test thread"]
fn authentic_cost_compact_release_probe() {
    super::cost_probe::run();
}
