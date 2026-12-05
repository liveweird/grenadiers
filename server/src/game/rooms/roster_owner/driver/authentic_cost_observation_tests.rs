use std::{cell::Cell, time::Duration};

use grenadiers_core::game::SeatId;

use super::{
    AuthenticCost, ObservationExclusions, PhaseObservationCost, PhaseProjectionCost,
    PhaseSubmissionCost, SeatSubmissionCost, SubmissionKind,
};

#[test]
fn observation_scope_reconciles_exact_gross_diagnostic_native_and_elapsed_cost() {
    let mut ledger = AuthenticCost::new();
    ledger.enable([false, false, true, false]);
    let origin = std::time::Instant::now();

    ledger.begin_observation_with(SeatId::Three, || origin);
    let native =
        ledger.begin_native_admission_with(SeatId::Three, || origin + Duration::from_nanos(40));
    ledger
        .finish_native_admission_with(SeatId::Three, native, || origin + Duration::from_nanos(55));
    ledger.finish_observation_with(
        ObservationExclusions {
            diagnostic_nanos: 20,
            diagnostic_exclusions: 3,
        },
        || origin + Duration::from_nanos(100),
    );

    let snapshot = ledger.take().unwrap();
    assert_eq!(
        snapshot.observation[SeatId::Three.index()],
        PhaseObservationCost {
            gross_nanos: 100,
            diagnostic_excluded_nanos: 20,
            native_admission_excluded_nanos: 15,
            elapsed_nanos: 65,
            calls: 1,
            diagnostic_exclusions: 3,
            native_admission_exclusions: 1,
        }
    );
}

#[test]
fn disabled_and_inactive_observation_scopes_do_not_call_any_clock() {
    let mut ledger = AuthenticCost::new();
    let calls = Cell::new(0);
    let mut clock = || {
        calls.set(calls.get() + 1);
        std::time::Instant::now()
    };

    ledger.begin_observation_with(SeatId::One, &mut clock);
    let native = ledger.begin_native_admission_with(SeatId::One, &mut clock);
    ledger.finish_native_admission_with(SeatId::One, native, &mut clock);
    ledger.finish_observation_with(ObservationExclusions::default(), &mut clock);
    ledger.enable([false, true, false, false]);
    ledger.begin_observation_with(SeatId::One, &mut clock);
    ledger.finish_observation_with(ObservationExclusions::default(), &mut clock);

    assert_eq!(calls.get(), 0);
    let snapshot = ledger.take().unwrap();
    assert_eq!(snapshot.observation, [PhaseObservationCost::default(); 4]);
}

#[test]
fn take_resets_observation_totals_and_disable_discards_active_scope() {
    let mut ledger = AuthenticCost::new();
    ledger.enable([false, true, false, false]);
    let origin = std::time::Instant::now();
    ledger.begin_observation_with(SeatId::Two, || origin);
    ledger.finish_observation_with(ObservationExclusions::default(), || {
        origin + Duration::from_nanos(7)
    });
    let first = ledger.take().unwrap();
    let second = ledger.take().unwrap();
    assert_eq!(first.observation[1].calls, 1);
    assert_eq!(second.observation[1].calls, 0);

    ledger.begin_observation_with(SeatId::Two, || origin);
    ledger.disable_without_snapshot();
    let disabled = ledger.take();
    assert!(disabled.is_none());
}

#[test]
fn submission_cost_still_accumulates_exact_outcomes_by_physical_seat() {
    let mut ledger = AuthenticCost::new();
    ledger.enable([false, false, true, false]);
    let origin = std::time::Instant::now();
    let first = ledger.begin_with(SeatId::Three, || origin);
    ledger.finish_with(SeatId::Three, SubmissionKind::Ordinary, first, true, || {
        origin + Duration::from_nanos(17)
    });
    let second = ledger.begin_with(SeatId::Three, || origin + Duration::from_nanos(20));
    ledger.finish_with(
        SeatId::Three,
        SubmissionKind::Ordinary,
        second,
        false,
        || origin + Duration::from_nanos(29),
    );
    let snapshot = ledger.take().unwrap();
    assert_eq!(
        snapshot.seats[SeatId::Three.index()].ordinary,
        PhaseSubmissionCost {
            elapsed_nanos: 26,
            attempts: 2,
            enqueued: 1,
            declined: 1,
        }
    );
}

#[test]
fn take_resets_existing_costs_and_preserves_active_seats() {
    let mut ledger = AuthenticCost::new();
    ledger.enable([false, true, false, true]);
    let origin = std::time::Instant::now();
    let started = ledger.begin_with(SeatId::Two, || origin);
    ledger.finish_with(SeatId::Two, SubmissionKind::Refuge, started, true, || {
        origin + Duration::from_nanos(5)
    });
    let projection_started = ledger.begin_with(SeatId::Four, || origin);
    ledger.finish_projection_with(SeatId::Four, projection_started, false, || {
        origin + Duration::from_nanos(7)
    });
    let first = ledger.take().unwrap();
    let second = ledger.take().unwrap();
    assert_eq!(first.active, [false, true, false, true]);
    assert_eq!(first.seats[1].refuge.attempts, 1);
    assert_eq!(first.projection[3].failed, 1);
    assert_eq!(second.seats, [SeatSubmissionCost::default(); 4]);
    assert_eq!(second.projection, [PhaseProjectionCost::default(); 4]);
}
