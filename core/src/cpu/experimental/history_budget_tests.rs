use crate::cpu::{MovementIntent, WorkBudget};
use crate::game::{Direction, Tick};

use super::tests::{confirmed_history, observation};
use super::*;

fn admission(
    observed: &crate::cpu::Observation,
    tick: u64,
    movement: MovementIntent,
) -> OwnAdmission {
    OwnAdmission {
        key: crate::cpu::MemoryKey {
            world: observed.parts().world,
            cpu_seat: observed.parts().recipient,
        },
        execution_tick: Tick(tick),
        movement: Some(movement),
        bomb_accepted: false,
    }
}

#[test]
fn residual_renewal_rejects_a_gap_beyond_the_physics_horizon() {
    let basis = observation(2);
    let history = confirmed_history(&basis);
    let distant = observation(300);
    assert_eq!(
        decide(&distant, &history, Tick(301), &mut WorkBudget::new(65_536),).proposal,
        Err(NoPlan::UnconfirmedStop)
    );
}

#[test]
fn evicted_admissions_cannot_be_reconstructed_as_a_contiguous_input_tape() {
    let basis = observation(2);
    let mut history = confirmed_history(&basis);
    for tick in 3..=35 {
        let direction = if tick % 2 == 0 {
            Direction::East
        } else {
            Direction::West
        };
        history
            .admitted(admission(
                &basis,
                tick,
                MovementIntent::Direction(direction),
            ))
            .unwrap();
    }
    let current = observation(36);
    assert_eq!(
        decide(&current, &history, Tick(37), &mut WorkBudget::new(65_536),).proposal,
        Err(NoPlan::UnconfirmedStop)
    );
}

#[test]
fn observation_before_a_recorded_future_admission_is_rejected() {
    let basis = observation(10);
    let mut history = confirmed_history(&basis);
    history
        .admitted(admission(&basis, 12, MovementIntent::Stop))
        .unwrap();
    assert_eq!(
        history.observe(&observation(11), &mut WorkBudget::new(100)),
        Err(HistoryError::RegressingTick)
    );
}

#[test]
fn residual_replay_is_charged_before_each_elapsed_update() {
    let basis = observation(10);
    let mut history = confirmed_history(&basis);
    history
        .admitted(admission(
            &basis,
            11,
            MovementIntent::Direction(Direction::East),
        ))
        .unwrap();
    let current = observation(12);
    let own = match &current.parts().actors[1] {
        crate::cpu::ObservedActor::Visible(actor) => actor,
        crate::cpu::ObservedActor::Hidden { .. } => unreachable!(),
    };
    let mut work = WorkBudget::new(4);
    assert_eq!(
        history.exact_residual(
            current.parts().tick,
            own.position,
            own.heading,
            own.speed,
            &mut work,
        ),
        Err(super::history::ExactError::WorkExhausted)
    );
    assert_eq!(work.spent(), 4);
}

#[test]
fn direction_history_does_not_cross_the_automatic_input_expiry() {
    let basis = observation(10);
    let mut history = confirmed_history(&basis);
    history
        .admitted(admission(
            &basis,
            11,
            MovementIntent::Direction(Direction::East),
        ))
        .unwrap();
    assert!(reconstructed_residual(&history, 25).is_ok());
    assert_eq!(
        reconstructed_residual(&history, 26),
        Err(super::history::ExactError::Unconfirmed)
    );

    history
        .admitted(admission(
            &basis,
            26,
            MovementIntent::Direction(Direction::East),
        ))
        .unwrap();
    assert!(reconstructed_residual(&history, 26).is_ok());
}

#[test]
fn a_later_direction_does_not_hide_an_expired_interval() {
    let basis = observation(10);
    let mut history = confirmed_history(&basis);
    for tick in [11, 27] {
        history
            .admitted(admission(
                &basis,
                tick,
                MovementIntent::Direction(Direction::East),
            ))
            .unwrap();
    }
    assert_eq!(
        reconstructed_residual(&history, 27),
        Err(super::history::ExactError::Unconfirmed)
    );
}

#[test]
fn same_update_stop_clears_the_residual_before_a_new_direction() {
    let basis = observation(10);
    let mut history = confirmed_history(&basis);
    let east = MovementIntent::Direction(Direction::East);
    history.admitted(admission(&basis, 11, east)).unwrap();
    let single_step = reconstructed_residual(&history, 11).unwrap();
    history
        .admitted(admission(&basis, 12, MovementIntent::Stop))
        .unwrap();
    history.admitted(admission(&basis, 12, east)).unwrap();
    assert_eq!(reconstructed_residual(&history, 12), Ok(single_step));
}

fn reconstructed_residual(history: &History, tick: u64) -> Result<u16, super::history::ExactError> {
    let current = observation(tick);
    let own = match &current.parts().actors[1] {
        crate::cpu::ObservedActor::Visible(actor) => actor,
        crate::cpu::ObservedActor::Hidden { .. } => unreachable!(),
    };
    history.exact_residual(
        current.parts().tick,
        own.position,
        own.heading,
        own.speed,
        &mut WorkBudget::new(100),
    )
}
