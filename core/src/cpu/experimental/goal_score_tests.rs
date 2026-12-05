use crate::cpu::{ObservedActor, WorkBudget};
use crate::game::{CellId, Position};

use super::navigation::{StrategicGoal, TerrainCache};
use super::rollout::BranchResult;
use super::scoring::{Score, score};
use super::{Objective, tests};

#[test]
fn all_positive_pickup_prefixes_precede_demolition() {
    let (observed, pickup_goal, start) = scoring_fixture(Objective::Pickup);
    let progress = branch(false, 0, north(start));
    let demolition = branch(false, 1, east(start));
    let progress_score = modeled_score(&observed, pickup_goal, &[progress, progress]);
    assert!(progress_score.components().2);
    assert!(progress_score > modeled_score(&observed, pickup_goal, &[demolition, demolition]));
}

#[test]
fn a_nonprogressing_required_branch_does_not_activate_pickup_priority() {
    let (observed, pickup_goal, start) = scoring_fixture(Objective::Pickup);
    let progress = branch(false, 0, north(start));
    let zero = branch(false, 0, start);
    let demolition = branch(false, 1, east(start));
    let mixed = modeled_score(&observed, pickup_goal, &[progress, zero]);
    assert!(!mixed.components().2);
    assert!(modeled_score(&observed, pickup_goal, &[demolition, demolition]) > mixed);
}

#[test]
fn zero_and_negative_pickup_progress_keep_demolition_ordering() {
    let (observed, pickup_goal, start) = scoring_fixture(Objective::Pickup);
    let zero = branch(false, 0, start);
    let demolition = branch(false, 1, east(start));
    assert!(
        modeled_score(&observed, pickup_goal, &[demolition])
            > modeled_score(&observed, pickup_goal, &[zero])
    );
}

#[test]
fn non_pickup_objectives_keep_demolition_ordering() {
    for objective in [Objective::None, Objective::Rival, Objective::Frontier] {
        let (observed, goal, start) = scoring_fixture(objective);
        let progress = branch(false, 0, north(start));
        let demolition = branch(false, 1, east(start));
        let progress_score = modeled_score(&observed, goal, &[progress]);
        assert!(!progress_score.components().2, "{objective:?}");
        assert!(
            modeled_score(&observed, goal, &[demolition]) > progress_score,
            "{objective:?}"
        );
    }
}

#[test]
fn all_hypotheses_win_precedes_positive_pickup_progress() {
    let (observed, pickup_goal, start) = scoring_fixture(Objective::Pickup);
    let positive = branch(false, 0, north(start));
    let winning = BranchResult {
        win: true,
        ..branch(false, 0, start)
    };
    assert!(
        modeled_score(&observed, pickup_goal, &[winning])
            > modeled_score(&observed, pickup_goal, &[positive])
    );
}

fn scoring_fixture(objective: Objective) -> (crate::cpu::Observation, StrategicGoal, Position) {
    let observed = tests::observation(12);
    let start = observed
        .parts()
        .actors
        .iter()
        .find_map(|actor| match actor {
            ObservedActor::Visible(actor) if actor.seat == observed.parts().recipient => {
                Some(actor.position)
            }
            _ => None,
        })
        .unwrap();
    (
        observed,
        StrategicGoal {
            objective,
            target: matches!(objective, Objective::Pickup | Objective::Frontier)
                .then_some(Position::center(CellId::new(7, 6))),
            rival_reachable: true,
        },
        start,
    )
}

fn branch(win: bool, own_demolition: u16, committed: Position) -> BranchResult {
    BranchResult {
        win,
        own_demolition,
        own_upgrade: 0,
        own_bomb_cell: None,
        own_bomb_range: None,
        own_bomb_detonation: None,
        own_speed_changed_during_escape: false,
        own_committed_endpoint: committed,
        own_endpoint: committed,
        rival_endpoint: Position::center(CellId::new(7, 6)),
    }
}

fn modeled_score(
    observation: &crate::cpu::Observation,
    goal: StrategicGoal,
    branches: &[BranchResult],
) -> Score {
    score(
        branches,
        observation,
        goal,
        &mut TerrainCache::default(),
        &mut WorkBudget::new(10_000),
    )
    .unwrap()
}

fn north(start: Position) -> Position {
    Position {
        y: start.y - 153,
        ..start
    }
}

fn east(start: Position) -> Position {
    Position {
        x: start.x + 153,
        ..start
    }
}
