use crate::cpu::{ObservedPickup, WorkBudget};
use crate::game::{CellId, Direction, PickupKind, Tick};

use super::navigation::{StrategicGoal, TerrainCache};
use super::pair::MovementOrder;
use super::program::{OwnProgram, RivalProgram, retreat_direction};
use super::rollout::{BranchResult, ScenarioCache, build_scenario, rollout_branch};
use super::search::score;
use super::tests::{confirmed_history, observation, rebuild};
use super::{Diagnostics, TacticalScene};

const RIVAL_GOAL: StrategicGoal = StrategicGoal {
    objective: super::Objective::Rival,
    target: None,
};

#[test]
fn counter_placement_changes_the_terminal_decision_with_the_same_retreat_and_residual() {
    let mut parts = observation(12).into_parts();
    let crate::cpu::ObservedActor::Visible(rival) = &mut parts.actors[0] else {
        unreachable!()
    };
    rival.heading = Direction::North;
    parts.arena.blocks.extend([
        crate::game::CellId::new(2, 1),
        crate::game::CellId::new(1, 2),
    ]);
    let observed = rebuild(parts);
    let history = confirmed_history(&observed);
    let scene = TacticalScene::new(&observed, &history, &mut WorkBudget::new(100)).unwrap();
    let mut work = WorkBudget::new(65_536);
    let empty = build_scenario(&observed, &[], &mut work).unwrap();
    let retreat = retreat_direction(
        &observed,
        scene.own.position,
        scene.rival.position,
        &mut work,
    )
    .unwrap();
    let mut diagnostics = Diagnostics::default();
    let mut cache = ScenarioCache::default();
    let without_placement = rollout_branch(
        &observed,
        &scene,
        &empty,
        Tick(13),
        OwnProgram::Move(Direction::North),
        RivalProgram::Counter,
        retreat,
        MovementOrder::OwnFirst,
        false,
        None,
        &mut cache,
        &mut work,
        &mut diagnostics,
    )
    .unwrap()
    .unwrap();
    let countered = rollout_branch(
        &observed,
        &scene,
        &empty,
        Tick(13),
        OwnProgram::Move(Direction::North),
        RivalProgram::Counter,
        retreat,
        MovementOrder::OwnFirst,
        true,
        None,
        &mut cache,
        &mut work,
        &mut diagnostics,
    )
    .unwrap()
    .unwrap();
    assert_ne!(without_placement.win, countered.win);
    assert!(work.spent() <= 65_536);
}

#[test]
fn approach_score_targets_each_simulated_rival_endpoint_not_the_observed_start() {
    let observed = observation(12);
    let west = crate::game::Position::center(crate::game::CellId::new(5, 7));
    let toward_stale_start = BranchResult {
        win: false,
        own_demolition: 0,
        own_upgrade: 0,
        own_committed_endpoint: crate::game::Position::center(crate::game::CellId::new(8, 7)),
        own_endpoint: crate::game::Position::center(crate::game::CellId::new(8, 7)),
        rival_endpoint: west,
    };
    let toward_modeled_end = BranchResult {
        own_endpoint: crate::game::Position::center(crate::game::CellId::new(6, 7)),
        ..toward_stale_start
    };
    let mut work = WorkBudget::new(10_000);
    let stale = score(
        &[toward_stale_start],
        &observed,
        RIVAL_GOAL,
        &mut TerrainCache::default(),
        &mut work,
    )
    .unwrap();
    let modeled = score(
        &[toward_modeled_end],
        &observed,
        RIVAL_GOAL,
        &mut TerrainCache::default(),
        &mut work,
    )
    .unwrap();
    assert!(modeled > stale);
}

#[test]
fn own_demolition_precedes_equal_terminal_and_approach_scores() {
    let observed = observation(12);
    let endpoint = crate::game::Position::center(crate::game::CellId::new(7, 7));
    let movement = BranchResult {
        win: false,
        own_demolition: 0,
        own_upgrade: 0,
        own_committed_endpoint: endpoint,
        own_endpoint: endpoint,
        rival_endpoint: endpoint,
    };
    let planting = BranchResult {
        own_demolition: 1,
        ..movement
    };
    let mut work = WorkBudget::new(10_000);
    let move_score = score(
        &[movement],
        &observed,
        RIVAL_GOAL,
        &mut TerrainCache::default(),
        &mut work,
    )
    .unwrap();
    let plant_score = score(
        &[planting],
        &observed,
        RIVAL_GOAL,
        &mut TerrainCache::default(),
        &mut work,
    )
    .unwrap();
    assert!(plant_score > move_score);
}

#[test]
fn committed_progress_precedes_a_better_late_approach_endpoint() {
    let mut parts = observation(12).into_parts();
    let crate::cpu::ObservedActor::Visible(own) = &mut parts.actors[1] else {
        unreachable!()
    };
    own.position = crate::game::Position { x: 2_150, y: 1_536 };
    let start = own.position;
    let observed = rebuild(parts);
    let target = crate::game::Position { x: 2_560, y: 1_536 };
    let goal = StrategicGoal {
        objective: super::Objective::Frontier,
        target: Some(target),
    };
    let late_approach = BranchResult {
        win: false,
        own_demolition: 0,
        own_upgrade: 0,
        own_committed_endpoint: start,
        own_endpoint: crate::game::Position { x: 2_752, y: 1_536 },
        rival_endpoint: target,
    };
    let immediate_progress = BranchResult {
        own_committed_endpoint: crate::game::Position { x: 2_304, y: 1_536 },
        own_endpoint: crate::game::Position { x: 2_138, y: 1_536 },
        ..late_approach
    };
    let mut work = WorkBudget::new(10_000);
    let late_score = score(
        &[late_approach],
        &observed,
        goal,
        &mut TerrainCache::default(),
        &mut work,
    )
    .unwrap();
    let committed_score = score(
        &[immediate_progress],
        &observed,
        goal,
        &mut TerrainCache::default(),
        &mut work,
    )
    .unwrap();
    assert!(committed_score > late_score);
}

#[test]
fn offset_zero_range_pickup_does_not_retroactively_change_bomb_birth_range() {
    let mut parts = observation(12).into_parts();
    parts.pickups.push(ObservedPickup {
        cell: CellId::new(7, 7),
        kind: PickupKind::BlastRange,
    });
    let observed = rebuild(parts);
    let history = confirmed_history(&observed);
    let scene = TacticalScene::new(&observed, &history, &mut WorkBudget::new(100)).unwrap();
    let mut work = WorkBudget::new(65_536);
    let empty = build_scenario(&observed, &[], &mut work).unwrap();
    let retreat = retreat_direction(
        &observed,
        scene.own.position,
        scene.rival.position,
        &mut work,
    )
    .unwrap();
    let mut cache = ScenarioCache::default();
    let _ = rollout_branch(
        &observed,
        &scene,
        &empty,
        Tick(13),
        OwnProgram::Plant(Direction::East),
        RivalProgram::Continue,
        retreat,
        MovementOrder::OwnFirst,
        true,
        None,
        &mut cache,
        &mut work,
        &mut Diagnostics::default(),
    );
    assert!(
        cache
            .placement_ranges()
            .contains(&(scene.own.id, scene.own.bomb_range))
    );
    assert!(
        !cache
            .placement_ranges()
            .contains(&(scene.own.id, scene.own.bomb_range + 1))
    );
}
