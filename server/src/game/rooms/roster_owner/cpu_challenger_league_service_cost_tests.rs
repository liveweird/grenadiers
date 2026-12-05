use crate::game::rooms::roster_owner::driver::authentic_cost::{
    AuthenticCostSnapshot, PhaseServiceCost,
};

fn phase() -> PhaseServiceCost {
    PhaseServiceCost {
        gross_nanos: 31,
        diagnostic_excluded_nanos: 7,
        native_boundary_excluded_nanos: 11,
        elapsed_nanos: 13,
        calls: 2,
        diagnostic_exclusions: 3,
        output_calls: 2,
        input_fence_calls: 1,
        manual_id_calls: 1,
    }
}

fn snapshot() -> AuthenticCostSnapshot {
    AuthenticCostSnapshot {
        active: [true, false, true, false],
        service: [
            phase(),
            PhaseServiceCost::default(),
            phase(),
            PhaseServiceCost::default(),
        ],
        ..AuthenticCostSnapshot::default()
    }
}

#[test]
fn service_report_uses_exact_physical_seats_and_preserves_all_native_kinds() {
    let setup = snapshot();
    let running = snapshot();
    let report = super::service_cost::report(Some(setup), Some(running)).unwrap();
    assert_eq!(report.scope, "authentic-service-v1");
    assert!(!report.complete_controller_compute);
    assert_eq!(report.memory, "unmeasured");
    assert_eq!(report.resource_acceptance, "pending-threshold");
    assert_eq!(
        report.seats.iter().map(|s| s.seat).collect::<Vec<_>>(),
        ["one", "three"]
    );
    assert_eq!(report.seats[0].running, phase());
    assert_eq!(report.seats[1].setup, phase());
}

#[test]
fn service_report_keeps_covered_zero_work_phases() {
    let setup = AuthenticCostSnapshot {
        active: [false, true, false, false],
        ..AuthenticCostSnapshot::default()
    };
    let report = super::service_cost::report(Some(setup), Some(setup)).unwrap();
    assert_eq!(report.seats.len(), 1);
    assert_eq!(report.seats[0].seat, "two");
    assert_eq!(report.seats[0].setup, PhaseServiceCost::default());
    assert_eq!(report.seats[0].running, PhaseServiceCost::default());
}

#[test]
fn service_report_rejects_missing_empty_mismatched_and_inactive_coverage() {
    let snapshot = snapshot();
    assert!(super::service_cost::report(None, Some(snapshot)).is_none());
    assert!(super::service_cost::report(Some(snapshot), None).is_none());
    let empty = AuthenticCostSnapshot::default();
    assert!(super::service_cost::report(Some(empty), Some(empty)).is_none());
    let different = AuthenticCostSnapshot {
        active: [false, true, true, false],
        ..snapshot
    };
    assert!(super::service_cost::report(Some(snapshot), Some(different)).is_none());
    let mut inactive = snapshot;
    inactive.service[1] = phase();
    assert!(super::service_cost::report(Some(inactive), Some(snapshot)).is_none());
    assert!(super::service_cost::report(Some(snapshot), Some(inactive)).is_none());
}

#[test]
fn service_report_rejects_inconsistent_arithmetic_or_unaccounted_exclusions() {
    for kind in 0..4 {
        let valid = snapshot();
        let mut bad = valid;
        match kind {
            0 => bad.service[0].elapsed_nanos += 1,
            1 => bad.service[0].calls = 0,
            2 => bad.service[0].diagnostic_exclusions = 0,
            _ => {
                bad.service[0].output_calls = 0;
                bad.service[0].input_fence_calls = 0;
                bad.service[0].manual_id_calls = 0;
            }
        }
        assert!(
            super::service_cost::report(Some(valid), Some(bad)).is_none(),
            "kind={kind}"
        );
    }
}

#[test]
fn service_report_has_exact_camel_case_schema() {
    let snapshot = snapshot();
    let report = super::service_cost::report(Some(snapshot), Some(snapshot)).unwrap();
    let value = serde_json::to_value(report).unwrap();
    assert_eq!(value.as_object().unwrap().len(), 5);
    assert_eq!(value["scope"], "authentic-service-v1");
    assert_eq!(value["completeControllerCompute"], false);
    assert_eq!(value["memory"], "unmeasured");
    assert_eq!(value["resourceAcceptance"], "pending-threshold");
    assert_eq!(value["seats"][0].as_object().unwrap().len(), 3);
    assert_eq!(
        value["seats"][0]["running"],
        serde_json::json!({
            "grossNanos": 31,
            "diagnosticExcludedNanos": 7,
            "nativeBoundaryExcludedNanos": 11,
            "elapsedNanos": 13,
            "calls": 2,
            "diagnosticExclusions": 3,
            "outputCalls": 2,
            "inputFenceCalls": 1,
            "manualIdCalls": 1,
        })
    );
}
