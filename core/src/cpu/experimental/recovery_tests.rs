use crate::cpu::{ManualIntent, ObservedFlame, WorkBudget};
use crate::game::{CellId, Tick};

use super::decide;
use super::tests::{confirmed_history, observation, rebuild};

#[test]
fn visible_flames_without_bombing_value_preserve_observed_recovery() {
    let mut parts = observation(20).into_parts();
    parts.flames.push(ObservedFlame {
        cell: CellId::new(3, 3),
        remaining_ticks: 20,
    });
    let observed = rebuild(parts);
    let decision = decide(
        &observed,
        &confirmed_history(&observed),
        Tick(21),
        &mut WorkBudget::new(65_536),
    );
    let proposal = decision
        .proposal
        .expect("distant visible fire has a safe route");
    assert_ne!(proposal.intent.manual, Some(ManualIntent::Bomb));
    assert!(
        decision.continuation.is_none(),
        "do not invent a bomb anchor for a flame"
    );
}
