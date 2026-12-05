use std::{cell::Cell, time::Duration};

use grenadiers_core::game::SeatId;

use super::{AuthenticCost, NativeServiceKind, PhaseServiceCost, ServiceDiagnosticExclusions};

#[test]
fn service_scope_reconciles_all_exclusions_and_native_kinds() {
    let mut ledger = AuthenticCost::new();
    ledger.enable([false, false, true, false]);
    let origin = std::time::Instant::now();

    let began = ledger.begin_service_with(SeatId::Three, || origin);
    assert!(began);
    let output =
        ledger.begin_native_service_with(SeatId::Three, || origin + Duration::from_nanos(10));
    ledger.finish_native_service_with(SeatId::Three, NativeServiceKind::Output, output, || {
        origin + Duration::from_nanos(20)
    });
    let fence =
        ledger.begin_native_service_with(SeatId::Three, || origin + Duration::from_nanos(25));
    ledger.finish_native_service_with(SeatId::Three, NativeServiceKind::InputFence, fence, || {
        origin + Duration::from_nanos(30)
    });
    let manual =
        ledger.begin_native_service_with(SeatId::Three, || origin + Duration::from_nanos(32));
    ledger.finish_native_service_with(SeatId::Three, NativeServiceKind::ManualId, manual, || {
        origin + Duration::from_nanos(36)
    });
    let diagnostic =
        ledger.begin_service_diagnostic_with(SeatId::Three, || origin + Duration::from_nanos(40));
    ledger.finish_service_diagnostic_with(SeatId::Three, diagnostic, || {
        origin + Duration::from_nanos(47)
    });
    ledger.finish_service_with(
        ServiceDiagnosticExclusions {
            nanos: 9,
            exclusions: 2,
        },
        || origin + Duration::from_nanos(100),
    );

    let snapshot = ledger.take().unwrap();
    assert_eq!(
        snapshot.service[SeatId::Three.index()],
        PhaseServiceCost {
            gross_nanos: 100,
            diagnostic_excluded_nanos: 16,
            native_boundary_excluded_nanos: 19,
            elapsed_nanos: 65,
            calls: 1,
            diagnostic_exclusions: 3,
            output_calls: 1,
            input_fence_calls: 1,
            manual_id_calls: 1,
        }
    );
}

#[test]
fn disabled_inactive_and_wrong_seat_service_do_not_read_clocks() {
    let mut ledger = AuthenticCost::new();
    let calls = Cell::new(0);
    let clock = || {
        calls.set(calls.get() + 1);
        std::time::Instant::now()
    };

    let disabled = ledger.begin_service_with(SeatId::One, clock);
    let disabled_native = ledger.begin_native_service_with(SeatId::One, clock);
    assert!(!disabled);
    assert!(disabled_native.is_none());
    ledger.enable([false, true, false, false]);
    let inactive = ledger.begin_service_with(SeatId::One, clock);
    let active = ledger.begin_service_with(SeatId::Two, clock);
    let wrong_native = ledger.begin_native_service_with(SeatId::One, clock);
    let wrong_diagnostic = ledger.begin_service_diagnostic_with(SeatId::One, clock);
    assert!(!inactive);
    assert!(active);
    assert!(wrong_native.is_none());
    assert!(wrong_diagnostic.is_none());
    ledger.finish_service_with(ServiceDiagnosticExclusions::default(), clock);

    assert_eq!(calls.get(), 2);
}

#[test]
fn take_resets_service_totals_and_disable_discards_active_scope() {
    let mut ledger = AuthenticCost::new();
    ledger.enable([true, false, false, false]);
    let origin = std::time::Instant::now();
    ledger.begin_service_with(SeatId::One, || origin);
    ledger.finish_service_with(ServiceDiagnosticExclusions::default(), || {
        origin + Duration::from_nanos(7)
    });
    let first = ledger.take().unwrap();
    let second = ledger.take().unwrap();
    assert_eq!(first.service[0].calls, 1);
    assert_eq!(second.service, [PhaseServiceCost::default(); 4]);

    ledger.begin_service_with(SeatId::One, || origin);
    ledger.disable_without_snapshot();
    let disabled = ledger.take();
    assert!(disabled.is_none());
}
