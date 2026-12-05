use crate::game::rooms::roster_owner::driver::authentic_cost::{
    AuthenticCostSnapshot, PhaseObservationCost,
};

fn phase(calls: u64) -> PhaseObservationCost {
    PhaseObservationCost {
        gross_nanos: 19,
        diagnostic_excluded_nanos: 5,
        native_admission_excluded_nanos: 3,
        elapsed_nanos: 11,
        calls,
        diagnostic_exclusions: 1,
        native_admission_exclusions: 1,
    }
}

#[test]
fn observation_report_uses_exact_active_seats_in_physical_order() {
    let setup = AuthenticCostSnapshot {
        active: [true, false, true, false],
        observation: [
            phase(2),
            PhaseObservationCost::default(),
            phase(3),
            PhaseObservationCost::default(),
        ],
        ..AuthenticCostSnapshot::default()
    };
    let running = AuthenticCostSnapshot {
        active: setup.active,
        observation: [
            phase(5),
            PhaseObservationCost::default(),
            phase(7),
            PhaseObservationCost::default(),
        ],
        ..AuthenticCostSnapshot::default()
    };

    let report = super::observation_cost::report(Some(setup), Some(running))
        .expect("exact observation coverage");
    assert_eq!(report.scope, "authentic-observation-v1");
    assert!(!report.complete_controller_compute);
    assert_eq!(report.memory, "unmeasured");
    assert_eq!(report.resource_acceptance, "pending-threshold");
    assert_eq!(
        report
            .seats
            .iter()
            .map(|seat| (seat.seat, seat.setup.calls, seat.running.calls))
            .collect::<Vec<_>>(),
        [("one", 2, 5), ("three", 3, 7)]
    );
}

#[test]
fn observation_report_rejects_missing_empty_mismatched_or_inactive_costs() {
    let active = AuthenticCostSnapshot {
        active: [true, false, false, false],
        observation: [
            phase(1),
            PhaseObservationCost::default(),
            PhaseObservationCost::default(),
            PhaseObservationCost::default(),
        ],
        ..AuthenticCostSnapshot::default()
    };
    assert!(super::observation_cost::report(None, Some(active)).is_none());
    assert!(super::observation_cost::report(Some(active), None).is_none());
    assert!(
        super::observation_cost::report(
            Some(AuthenticCostSnapshot::default()),
            Some(AuthenticCostSnapshot::default()),
        )
        .is_none()
    );

    let mismatched = AuthenticCostSnapshot {
        active: [false, true, false, false],
        ..AuthenticCostSnapshot::default()
    };
    assert!(super::observation_cost::report(Some(active), Some(mismatched)).is_none());

    let inactive_cost = AuthenticCostSnapshot {
        active: [true, false, false, false],
        observation: [
            phase(1),
            phase(1),
            PhaseObservationCost::default(),
            PhaseObservationCost::default(),
        ],
        ..AuthenticCostSnapshot::default()
    };
    assert!(super::observation_cost::report(Some(active), Some(inactive_cost)).is_none());
    assert!(super::observation_cost::report(Some(inactive_cost), Some(active)).is_none());
}

#[test]
fn observation_report_keeps_an_active_zero_call_lifecycle_available() {
    let setup = AuthenticCostSnapshot {
        active: [true, false, false, false],
        observation: [
            phase(1),
            PhaseObservationCost::default(),
            PhaseObservationCost::default(),
            PhaseObservationCost::default(),
        ],
        ..AuthenticCostSnapshot::default()
    };
    let running = AuthenticCostSnapshot {
        active: setup.active,
        ..AuthenticCostSnapshot::default()
    };

    let report = super::observation_cost::report(Some(setup), Some(running))
        .expect("active zero-call lifecycle remains available");
    assert_eq!(report.seats.len(), 1);
    assert_eq!(report.seats[0].running, PhaseObservationCost::default());
}

#[test]
fn observation_phase_arithmetic_is_preserved_in_camel_case_json() {
    let snapshot = AuthenticCostSnapshot {
        active: [true, false, false, false],
        observation: [
            phase(9),
            PhaseObservationCost::default(),
            PhaseObservationCost::default(),
            PhaseObservationCost::default(),
        ],
        ..AuthenticCostSnapshot::default()
    };
    let report = super::observation_cost::report(Some(snapshot), Some(snapshot)).unwrap();
    let json = serde_json::to_value(report).unwrap();
    assert_eq!(
        json,
        serde_json::json!({
            "scope": "authentic-observation-v1",
            "completeControllerCompute": false,
            "memory": "unmeasured",
            "resourceAcceptance": "pending-threshold",
            "seats": [{
                "seat": "one",
                "setup": {
                    "grossNanos": 19,
                    "diagnosticExcludedNanos": 5,
                    "nativeAdmissionExcludedNanos": 3,
                    "elapsedNanos": 11,
                    "calls": 9,
                    "diagnosticExclusions": 1,
                    "nativeAdmissionExclusions": 1
                },
                "running": {
                    "grossNanos": 19,
                    "diagnosticExcludedNanos": 5,
                    "nativeAdmissionExcludedNanos": 3,
                    "elapsedNanos": 11,
                    "calls": 9,
                    "diagnosticExclusions": 1,
                    "nativeAdmissionExclusions": 1
                }
            }]
        })
    );
}
