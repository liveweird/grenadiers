use crate::cpu::{MovementIntent, WorkBudget};
use crate::game::{CellId, Direction, Position, SeatId, Tick};

use super::foreign_escape_tests::{
    actor, apply_three, fixture, observe, run_closed_loop_with_history, stopped_history,
};
use super::{OwnAdmission, decide};

#[test]
fn stationary_bomb_recovery_aligns_then_escapes_the_map43_corridor() {
    let mut state = fixture(
        Tick(7_086),
        [
            actor(
                1,
                SeatId::One,
                Position {
                    x: 11_776,
                    y: 8_025,
                },
                Direction::North,
                crate::game::SpeedLevel::Base,
            ),
            actor(
                2,
                SeatId::Two,
                Position { x: 7_680, y: 4_072 },
                Direction::North,
                crate::game::SpeedLevel::Two,
            ),
        ],
        SeatId::One,
        CellId::new(11, 5),
        6,
        true,
        Tick(7_141),
    );
    let observed = observe(&state, SeatId::One);
    let mut history = stopped_history(&observed);
    let first = decide(
        &observed,
        &history,
        Tick(7_087),
        &mut WorkBudget::new(65_536),
    );
    let proposal = first.proposal.expect("supported exact recovery");
    assert_ne!(proposal.intent.movement, MovementIntent::Stop);
    assert_eq!(proposal.intent.manual, None);
    let continuation = first.continuation.expect("retained alignment program");
    assert_eq!(continuation.switch_at, Tick(7_096));
    assert!(first.diagnostics.work_spent <= 65_536);

    history.remember_decision(&first);
    history
        .admitted(OwnAdmission {
            key: history.key(),
            execution_tick: proposal.execution_tick,
            movement: Some(proposal.intent.movement),
            bomb_accepted: false,
        })
        .unwrap();
    apply_three(
        &mut state,
        SeatId::One,
        SeatId::Two,
        proposal.intent.movement,
        false,
    );
    let mut observed = observe(&state, SeatId::One);
    history
        .observe(&observed, &mut WorkBudget::new(1_000))
        .unwrap();
    while state.tick() < Tick(7_102) {
        let execution_tick = Tick(state.tick().0 + 1);
        let renewed = decide(
            &observed,
            &history,
            execution_tick,
            &mut WorkBudget::new(65_536),
        );
        assert_eq!(renewed.continuation, Some(continuation));
        let proposal = renewed
            .proposal
            .expect("the admitted alignment remains executable");
        assert_eq!(proposal.intent.manual, None);
        assert_eq!(
            proposal.intent.movement,
            continuation.movement_at(execution_tick)
        );
        history.remember_decision(&renewed);
        history
            .admitted(OwnAdmission {
                key: history.key(),
                execution_tick,
                movement: Some(proposal.intent.movement),
                bomb_accepted: false,
            })
            .unwrap();
        apply_three(
            &mut state,
            SeatId::One,
            SeatId::Two,
            proposal.intent.movement,
            false,
        );
        observed = observe(&state, SeatId::One);
        history
            .observe(&observed, &mut WorkBudget::new(1_000))
            .unwrap();
    }

    run_closed_loop_with_history(
        &mut state,
        SeatId::One,
        SeatId::Two,
        Tick(7_175),
        &mut history,
    );
    assert!(state.actors()[SeatId::One.index()].alive());
}
