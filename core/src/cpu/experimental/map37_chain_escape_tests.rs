use std::collections::BTreeSet;

use crate::cpu::{ManualIntent, MovementIntent, WorkBudget};
use crate::game::{CellId, Direction, StepEventKind, Tick};

use super::foreign_escape_tests::observe;
use super::map37_counterplay_tests::{OWN, apply_three_controller, fixture, step_tape_with_stop};
use super::tests::confirmed_history;
use super::{OwnAdmission, decide};

#[test]
fn map37_seventy_five_update_shield_escape_survives_chain_and_flame_retirement() {
    let mut state = fixture();
    let planted = step_tape_with_stop(&mut state, true, Tick(7_054), Tick(6_973));
    let detonated = planted
        .events
        .iter()
        .filter_map(|event| match event.kind {
            StepEventKind::BombDetonated(bomb) => Some(bomb.id),
            _ => None,
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(detonated.len(), 2);
    assert!(state.actors()[OWN.index()].alive());
    assert_eq!(
        state.actors()[OWN.index()].position().cell(),
        Some(CellId::new(8, 11))
    );
    let _ = step_tape_with_stop(&mut state, true, Tick(7_084), Tick(6_973));
    assert!(state.world().hazards().is_empty());
    assert!(state.actors()[OWN.index()].alive());
    assert_eq!(state.result(), None);
}

#[test]
fn map37_planner_selects_the_seventy_five_update_chain_bound_escape() {
    let state = fixture();
    let observed = observe(&state, OWN);
    let history = confirmed_history(&observed);
    let decision = decide(
        &observed,
        &history,
        Tick(6_898),
        &mut WorkBudget::new(65_536),
    );
    let proposal = decision
        .proposal
        .expect("bounded planner finds the shield escape");
    assert_eq!(proposal.intent.manual, Some(ManualIntent::Bomb));
    assert_eq!(
        proposal.intent.movement,
        MovementIntent::Direction(Direction::West)
    );
    let continuation = decision
        .continuation
        .expect("escape is retained across publications");
    assert_eq!(continuation.end_at, Tick(6_973));
    assert_eq!(continuation.retire_at, Tick(7_084));
    assert_eq!(continuation.expected_detonation, Some(Tick(7_054)));
}

#[test]
fn map37_chain_bound_escape_renews_until_real_flame_retirement() {
    let mut state = fixture();
    let mut observed = observe(&state, OWN);
    let mut history = confirmed_history(&observed);
    let mut planted = false;
    while state.tick() < Tick(7_084) && state.result().is_none() {
        let execution_tick = Tick(state.tick().0 + 1);
        let decision = decide(
            &observed,
            &history,
            execution_tick,
            &mut WorkBudget::new(65_536),
        );
        let proposal = decision.proposal.expect("chain-bound escape renews");
        let continuation = decision.continuation.expect("escape remains retained");
        assert_eq!(continuation.end_at, Tick(6_973));
        assert_eq!(continuation.expected_detonation, Some(Tick(7_054)));
        let bomb = proposal.intent.manual == Some(ManualIntent::Bomb);
        assert_eq!(bomb, !planted);
        planted |= bomb;
        history.remember_decision(&decision);
        history
            .admitted(OwnAdmission {
                key: history.key(),
                execution_tick,
                movement: Some(proposal.intent.movement),
                bomb_accepted: bomb,
            })
            .unwrap();
        apply_three_controller(&mut state, proposal.intent.movement, bomb);
        if state.result().is_some() || state.tick() >= Tick(7_084) {
            break;
        }
        observed = observe(&state, OWN);
        history
            .observe(&observed, &mut WorkBudget::new(2_000))
            .unwrap();
    }
    assert!(planted);
    assert!(state.tick() >= Tick(7_084));
    assert!(state.world().hazards().is_empty());
    assert!(state.actors()[OWN.index()].alive());
    assert_eq!(state.result(), None);
}
