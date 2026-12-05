use grenadiers_core::{
    cpu::{MovementIntent, survival::FiniteStopAuthority},
    game::{Direction, SeatId, Tick},
    room::SeatControl,
};

use super::{RosterAction, running_driver};
use crate::game::rooms::roster_owner::driver::wait_witness::WaitWitnessSource;

#[test]
fn zero_cpu_labs_clear_coverage_on_accepted_replacement() {
    let mut driver = running_driver(&[SeatControl::Human, SeatControl::Human], None, &[]);
    driver.enable_wait_witnesses_for_experiment();
    let context = driver.wait_context_for_experiment(SeatId::One).unwrap();
    driver
        .runtime
        .action(
            SeatId::One,
            context.command_epoch,
            RosterAction::Movement(None),
        )
        .unwrap();
    let receipt = driver
        .register_accepted_movement_for_experiment(SeatId::One, MovementIntent::Stop)
        .unwrap();
    let authority = FiniteStopAuthority {
        first_update: Tick(context.admission_tick.0 + 1),
        last_update: Tick(context.admission_tick.0 + 3),
        validated_at: context.admission_tick,
    };
    assert!(driver.annotate_wait_witness_for_experiment(
        receipt,
        authority,
        WaitWitnessSource::SearchRetainedTail,
    ));
    assert_eq!(
        driver
            .current_wait_witness_for_experiment(SeatId::One, Tick(context.admission_tick.0 + 2))
            .unwrap()
            .movement_receipt,
        receipt.id
    );
    driver.clear_wait_witness_for_experiment(SeatId::One);
    assert!(driver.annotate_wait_witness_for_experiment(
        receipt,
        authority,
        WaitWitnessSource::SearchRetainedTail,
    ));
    driver
        .runtime
        .action(
            SeatId::One,
            context.command_epoch,
            RosterAction::Movement(Some(Direction::East)),
        )
        .unwrap();
    let replacement = driver
        .register_accepted_movement_for_experiment(
            SeatId::One,
            MovementIntent::Direction(Direction::East),
        )
        .unwrap();
    assert!(replacement.id > receipt.id);
    assert!(!driver.annotate_wait_witness_for_experiment(
        receipt,
        authority,
        WaitWitnessSource::SearchRetainedTail,
    ));
    assert!(
        driver
            .current_wait_witness_for_experiment(SeatId::One, Tick(context.admission_tick.0 + 2))
            .is_none()
    );
}

#[test]
fn receipt_overflow_disables_only_the_affected_seat() {
    let mut driver = running_driver(&[SeatControl::Human, SeatControl::Human], None, &[]);
    driver.enable_wait_witnesses_for_experiment();
    driver.set_next_movement_receipt_for_test(SeatId::One, u64::MAX);
    assert!(
        driver
            .register_accepted_movement_for_experiment(SeatId::One, MovementIntent::Stop)
            .is_none()
    );
    assert!(
        driver
            .register_accepted_movement_for_experiment(SeatId::One, MovementIntent::Stop)
            .is_none()
    );
    assert!(
        driver
            .register_accepted_movement_for_experiment(SeatId::Two, MovementIntent::Stop)
            .is_some()
    );
}

#[test]
fn rejected_movement_creates_no_receipt_and_fence_clears_current() {
    let mut driver = running_driver(&[SeatControl::Human, SeatControl::Human], None, &[]);
    driver.enable_wait_witnesses_for_experiment();
    let context = driver.wait_context_for_experiment(SeatId::Two).unwrap();
    assert!(
        driver
            .runtime
            .action(
                SeatId::Two,
                context.command_epoch + 1,
                RosterAction::Movement(None),
            )
            .is_err()
    );
    assert!(
        driver
            .current_movement_receipt_for_experiment(SeatId::Two)
            .is_none()
    );
    driver
        .runtime
        .action(
            SeatId::Two,
            context.command_epoch,
            RosterAction::Movement(None),
        )
        .unwrap();
    assert!(
        driver
            .register_accepted_movement_for_experiment(SeatId::Two, MovementIntent::Stop)
            .is_some()
    );
    driver.fence_wait_witnesses_for_experiment();
    assert!(
        driver
            .current_movement_receipt_for_experiment(SeatId::Two)
            .is_none()
    );
}

#[test]
fn running_input_fence_clears_receipt_and_witness() {
    let mut driver = running_driver(&[SeatControl::Human, SeatControl::Human], None, &[]);
    driver.enable_wait_witnesses_for_experiment();
    let context = driver.wait_context_for_experiment(SeatId::One).unwrap();
    driver
        .runtime
        .action(
            SeatId::One,
            context.command_epoch,
            RosterAction::Movement(None),
        )
        .unwrap();
    let receipt = driver
        .register_accepted_movement_for_experiment(SeatId::One, MovementIntent::Stop)
        .unwrap();
    assert!(driver.annotate_wait_witness_for_experiment(
        receipt,
        FiniteStopAuthority {
            first_update: Tick(context.admission_tick.0 + 1),
            last_update: Tick(context.admission_tick.0 + 3),
            validated_at: context.admission_tick,
        },
        WaitWitnessSource::SearchRetainedTail,
    ));

    driver.fence_seat_inputs(SeatId::One);

    assert!(
        driver
            .current_movement_receipt_for_experiment(SeatId::One)
            .is_none()
    );
    assert!(
        driver
            .current_wait_witness_for_experiment(SeatId::One, Tick(context.admission_tick.0 + 1))
            .is_none()
    );
}
