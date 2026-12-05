use crate::cpu::{ManualIntent, MovementIntent, WorkBudget};
use crate::game::{CellId, Direction, Position, SeatId, Tick};

use super::foreign_escape_tests::{
    actor, apply_three, fixture, observe, run_closed_loop_with_history, stopped_history,
};
use super::{Decision, Diagnostics, EscapeContinuation, OwnAdmission, Proposal, decide};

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

#[test]
fn off_center_north_plant_renews_while_public_heading_is_still_west() {
    let mut state = fixture(
        Tick(9_540),
        [
            actor(
                1,
                SeatId::One,
                Position {
                    x: 11_776,
                    y: 2_642,
                },
                Direction::North,
                crate::game::SpeedLevel::Two,
            ),
            actor(
                2,
                SeatId::Two,
                Position {
                    x: 10_050,
                    y: 5_632,
                },
                Direction::West,
                crate::game::SpeedLevel::Base,
            ),
        ],
        SeatId::Two,
        CellId::new(1, 11),
        2,
        true,
        Tick(9_688),
    );
    let mut observed = observe(&state, SeatId::Two);
    let mut history = stopped_history(&observed);
    history
        .admitted(OwnAdmission {
            key: history.key(),
            execution_tick: Tick(9_541),
            movement: Some(MovementIntent::Direction(Direction::West)),
            bomb_accepted: false,
        })
        .unwrap();
    apply_three(
        &mut state,
        SeatId::Two,
        SeatId::One,
        MovementIntent::Direction(Direction::West),
        false,
    );
    observed = observe(&state, SeatId::Two);
    history
        .observe(&observed, &mut WorkBudget::new(1_000))
        .unwrap();
    assert_eq!(state.actors()[SeatId::Two.index()].position().x, 9_897);

    let continuation = EscapeContinuation {
        owner: crate::game::EntityId(2),
        bomb_cell: CellId::new(9, 5),
        bomb_range: 2,
        placed_at: Tick(9_544),
        started_at: Tick(9_544),
        root: Direction::North,
        turn: Direction::North,
        switch_at: Tick(9_604),
        end_at: Tick(9_604),
        retire_at: Tick(9_754),
        expected_detonation: None,
        observed_bomb: None,
        speed: crate::game::SpeedLevel::Base,
        initial_residual: 36,
    };
    let planted = Decision {
        proposal: Ok(Proposal {
            intent: crate::cpu::Intent::moving(Direction::North).with_manual(ManualIntent::Bomb),
            hold_ticks: 3,
            execution_tick: Tick(9_544),
        }),
        continuation: Some(continuation),
        diagnostics: Diagnostics::default(),
    };
    history.remember_decision(&planted);
    history
        .admitted(OwnAdmission {
            key: history.key(),
            execution_tick: Tick(9_544),
            movement: Some(MovementIntent::Direction(Direction::North)),
            bomb_accepted: true,
        })
        .unwrap();
    apply_three(
        &mut state,
        SeatId::Two,
        SeatId::One,
        MovementIntent::Direction(Direction::North),
        true,
    );
    observed = observe(&state, SeatId::Two);
    history
        .observe(&observed, &mut WorkBudget::new(1_000))
        .unwrap();
    assert_eq!(state.actors()[SeatId::Two.index()].position().x, 9_743);
    assert_eq!(
        state.actors()[SeatId::Two.index()].heading(),
        Direction::West
    );

    let renewed = decide(
        &observed,
        &history,
        Tick(9_547),
        &mut WorkBudget::new(65_536),
    );
    assert_eq!(renewed.continuation, Some(continuation));
    assert_eq!(
        renewed.proposal.unwrap().intent.movement,
        MovementIntent::Direction(Direction::North)
    );

    while history.continuation().is_some() {
        let execution_tick = Tick(state.tick().0 + 1);
        let renewed = decide(
            &observed,
            &history,
            execution_tick,
            &mut WorkBudget::new(65_536),
        );
        let proposal = renewed.proposal.unwrap_or_else(|error| {
            panic!(
                "the admitted program remains safe at {:?} {:?}: {error:?}",
                observed.parts().tick,
                state.actors()[SeatId::Two.index()].position(),
            )
        });
        assert_eq!(renewed.continuation, Some(continuation));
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
            SeatId::Two,
            SeatId::One,
            proposal.intent.movement,
            false,
        );
        observed = observe(&state, SeatId::Two);
        history
            .observe(&observed, &mut WorkBudget::new(1_000))
            .unwrap();
    }
    assert!(state.actors()[SeatId::Two.index()].alive());
    assert!(observed.parts().flames.is_empty());
}
