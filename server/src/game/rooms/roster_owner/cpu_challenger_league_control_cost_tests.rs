use std::{cell::RefCell, time::Instant};

use super::control_cost::{ControlScope, NativeControlKind, PhaseControlCost};

thread_local! {
    static CLOCK: RefCell<Vec<Instant>> = const { RefCell::new(Vec::new()) };
}

fn clock() -> Instant {
    CLOCK.with(|values| values.borrow_mut().remove(0))
}

fn set_clock(nanos: &[u64]) {
    let origin = Instant::now();
    CLOCK.with(|values| {
        *values.borrow_mut() = nanos
            .iter()
            .map(|nanos| origin + std::time::Duration::from_nanos(*nanos))
            .collect();
    });
}

#[test]
fn control_scope_records_exact_success_and_all_exclusion_kinds() {
    set_clock(&[0, 1, 4, 5, 7, 8, 11, 15]);
    let mut phase = PhaseControlCost::default();
    let mut scope = ControlScope::new(&mut phase, clock);

    let action = scope.measure_native(NativeControlKind::Action, || 23);
    let witness = scope.measure_diagnostic(|| None::<u8>);
    scope.measure_native(NativeControlKind::Publication, || ());
    scope.finish(false);

    assert_eq!(action, 23);
    assert_eq!(witness, None);
    assert_eq!(
        phase,
        PhaseControlCost {
            gross_nanos: 15,
            native_boundary_excluded_nanos: 6,
            diagnostic_excluded_nanos: 2,
            elapsed_nanos: 7,
            calls: 1,
            errors: 0,
            action_calls: 1,
            publication_calls: 1,
            witness_calls: 1,
        }
    );
}

#[test]
fn control_scope_records_exact_error_arithmetic() {
    set_clock(&[0, 2]);
    let mut phase = PhaseControlCost::default();
    ControlScope::new(&mut phase, clock).finish(true);

    assert_eq!(
        phase,
        PhaseControlCost {
            gross_nanos: 2,
            elapsed_nanos: 2,
            calls: 1,
            errors: 1,
            ..PhaseControlCost::default()
        }
    );
}

#[test]
fn control_scope_saturates_existing_totals() {
    set_clock(&[0, 2]);
    let mut phase = PhaseControlCost {
        gross_nanos: u64::MAX,
        native_boundary_excluded_nanos: u64::MAX,
        diagnostic_excluded_nanos: u64::MAX,
        elapsed_nanos: u64::MAX,
        calls: u64::MAX,
        errors: u64::MAX,
        action_calls: u64::MAX,
        publication_calls: u64::MAX,
        witness_calls: u64::MAX,
    };
    ControlScope::new(&mut phase, clock).finish(true);

    assert_eq!(
        phase,
        PhaseControlCost {
            gross_nanos: u64::MAX,
            native_boundary_excluded_nanos: u64::MAX,
            diagnostic_excluded_nanos: u64::MAX,
            elapsed_nanos: u64::MAX,
            calls: u64::MAX,
            errors: u64::MAX,
            action_calls: u64::MAX,
            publication_calls: u64::MAX,
            witness_calls: u64::MAX,
        }
    );
}

#[test]
fn control_cost_serializes_the_nine_fields_in_camel_case() {
    let json = serde_json::to_value(PhaseControlCost {
        gross_nanos: 1,
        native_boundary_excluded_nanos: 2,
        diagnostic_excluded_nanos: 3,
        elapsed_nanos: 4,
        calls: 5,
        errors: 6,
        action_calls: 7,
        publication_calls: 8,
        witness_calls: 9,
    })
    .unwrap();

    assert_eq!(
        json,
        serde_json::json!({
            "grossNanos": 1,
            "nativeBoundaryExcludedNanos": 2,
            "diagnosticExcludedNanos": 3,
            "elapsedNanos": 4,
            "calls": 5,
            "errors": 6,
            "actionCalls": 7,
            "publicationCalls": 8,
            "witnessCalls": 9,
        })
    );
}
