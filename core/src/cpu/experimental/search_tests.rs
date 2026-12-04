use crate::cpu::{ManualIntent, MovementIntent, WorkBudget};
use crate::game::{CellId, Direction, PickupKind, Tick};

use super::tests::{confirmed_history, observation};
use super::*;

#[test]
fn completed_open_motion_candidate_returns_a_three_update_chunk() {
    let observed = observation(12);
    let history = confirmed_history(&observed);
    let decision = decide(&observed, &history, Tick(13), &mut WorkBudget::new(65_536));
    let proposal = decision.proposal.expect("open arena has a completed route");
    assert!(matches!(
        proposal.intent.movement,
        MovementIntent::Direction(_)
    ));
    assert_eq!(proposal.intent.manual, None);
    assert_eq!(proposal.hold_ticks, 3);
    assert_eq!(proposal.execution_tick, Tick(13));
    assert!(decision.diagnostics.completed_candidates > 0);
    assert!(decision.diagnostics.model_updates > 0);
    assert!(decision.diagnostics.work_spent <= 65_536);
}

#[test]
fn useful_plant_is_returned_only_after_its_full_escape_rollouts_complete() {
    let mut parts = observation(12).into_parts();
    parts.arena.blocks.push(CellId::new(8, 7));
    let observed = super::tests::rebuild(parts);
    let history = confirmed_history(&observed);
    let decision = decide(&observed, &history, Tick(13), &mut WorkBudget::new(65_536));
    let proposal = decision
        .proposal
        .expect("visible block and open retreat have a complete plant");
    assert_eq!(proposal.intent.manual, Some(ManualIntent::Bomb));
    assert!(matches!(
        proposal.intent.movement,
        MovementIntent::Direction(
            Direction::North | Direction::South | Direction::East | Direction::West
        )
    ));
    assert_eq!(proposal.hold_ticks, 3);
    assert!(decision.diagnostics.completed_candidates > 0);
    assert!(decision.diagnostics.model_updates >= 180 + 30);
}

#[test]
fn exhaustion_keeps_a_completed_fallback_but_never_a_partial_safety_claim() {
    let observed = observation(12);
    let history = confirmed_history(&observed);
    let tiny = decide(&observed, &history, Tick(13), &mut WorkBudget::new(4));
    assert_eq!(tiny.proposal, Err(NoPlan::WorkExhausted));
    assert_eq!(tiny.diagnostics.completed_candidates, 0);
}

#[test]
fn execution_must_be_exactly_the_next_update_without_overflow() {
    let observed = observation(12);
    let history = confirmed_history(&observed);
    for execution_tick in [Tick(12), Tick(14), Tick(u64::MAX)] {
        let decision = decide(
            &observed,
            &history,
            execution_tick,
            &mut WorkBudget::new(65_536),
        );
        assert_eq!(decision.proposal, Err(NoPlan::UnsupportedScene));
        assert_eq!(decision.diagnostics.work_spent, 0);
        assert_eq!(decision.diagnostics.model_updates, 0);
    }

    let mut overflow_parts = observation(12).into_parts();
    overflow_parts.tick = Tick(u64::MAX);
    let overflow = super::tests::rebuild(overflow_parts);
    let overflow_history = confirmed_history(&overflow);
    let decision = decide(
        &overflow,
        &overflow_history,
        Tick(u64::MAX),
        &mut WorkBudget::new(65_536),
    );
    assert_eq!(decision.proposal, Err(NoPlan::UnsupportedScene));
    assert_eq!(decision.diagnostics.work_spent, 0);
}

#[test]
fn visible_speed_pickup_on_either_first_trace_refuses_fixed_speed_rollout() {
    for cell in [CellId::new(7, 7), CellId::new(1, 1)] {
        let mut parts = observation(12).into_parts();
        parts.pickups.push(crate::cpu::ObservedPickup {
            cell,
            kind: PickupKind::MovementSpeed,
        });
        let observed = super::tests::rebuild(parts);
        let history = confirmed_history(&observed);
        let decision = decide(&observed, &history, Tick(13), &mut WorkBudget::new(65_536));
        assert_eq!(decision.proposal, Err(NoPlan::NoCompletedCandidate));
        assert_eq!(decision.diagnostics.completed_candidates, 0);
    }
}
