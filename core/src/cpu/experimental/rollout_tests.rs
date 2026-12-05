use crate::cpu::{ObservedPickup, WorkBudget};
use crate::game::{CellId, Direction, PickupKind, Tick};

use super::continuation_binding::bind_plant_continuation;
use super::navigation::{StrategicGoal, TerrainCache};
use super::pair::MovementOrder;
use super::program::{BendProgram, OwnProgram, RivalProgram, retreat_direction};
use super::rollout::{BranchResult, rollout_branch};
use super::scenario_build::{ScenarioCache, build_scenario};
use super::scoring::score;
use super::tests::{confirmed_history, observation, rebuild};
use super::{Diagnostics, TacticalScene};

const RIVAL_GOAL: StrategicGoal = StrategicGoal {
    objective: super::Objective::Rival,
    target: None,
    rival_reachable: true,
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
        own_bomb_cell: None,
        own_bomb_range: None,
        own_bomb_detonation: None,
        own_speed_changed_during_escape: false,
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
        own_bomb_cell: None,
        own_bomb_range: None,
        own_bomb_detonation: None,
        own_speed_changed_during_escape: false,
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
        rival_reachable: false,
    };
    let late_approach = BranchResult {
        win: false,
        own_demolition: 0,
        own_upgrade: 0,
        own_bomb_cell: None,
        own_bomb_range: None,
        own_bomb_detonation: None,
        own_speed_changed_during_escape: false,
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
fn bent_candidate_binding_refuses_disagreeing_fair_branch_placement_cells() {
    let observed = observation(12);
    let scene = TacticalScene::new(
        &observed,
        &confirmed_history(&observed),
        &mut WorkBudget::new(1_000),
    )
    .unwrap();
    let mut branch = BranchResult {
        win: false,
        own_demolition: 1,
        own_upgrade: 0,
        own_bomb_cell: Some(CellId::new(7, 7)),
        own_bomb_range: Some(2),
        own_bomb_detonation: Some(Tick(193)),
        own_speed_changed_during_escape: false,
        own_committed_endpoint: scene.own.position,
        own_endpoint: scene.own.position,
        rival_endpoint: scene.rival.position,
    };
    let first = branch;
    branch.own_bomb_cell = Some(CellId::new(6, 7));
    assert_eq!(
        bind_plant_continuation(
            &observed,
            &[first, branch],
            &scene,
            Tick(13),
            BendProgram {
                root: Direction::West,
                turn: Direction::South,
                switch_offset: 21,
                end_offset: 60,
            }
        ),
        Ok(None)
    );
}

#[test]
fn bent_candidate_refuses_speed_pickups_at_birth_and_on_the_escape_leg() {
    let bend = BendProgram {
        root: Direction::West,
        turn: Direction::South,
        switch_offset: 21,
        end_offset: 60,
    };
    for pickup_cell in [CellId::new(7, 7), CellId::new(6, 7)] {
        let mut parts = observation(12).into_parts();
        parts.pickups.push(ObservedPickup {
            cell: pickup_cell,
            kind: PickupKind::MovementSpeed,
        });
        let observed = rebuild(parts);
        let scene = TacticalScene::new(
            &observed,
            &confirmed_history(&observed),
            &mut WorkBudget::new(1_000),
        )
        .unwrap();
        let mut work = WorkBudget::new(65_536);
        let empty = build_scenario(&observed, &[], &mut work).unwrap();
        let branch = rollout_branch(
            &observed,
            &scene,
            &empty,
            Tick(13),
            OwnProgram::BentPlant(bend),
            RivalProgram::Continue,
            Direction::South,
            MovementOrder::OwnFirst,
            true,
            None,
            &mut ScenarioCache::default(),
            &mut work,
            &mut Diagnostics::default(),
        )
        .unwrap()
        .unwrap();
        assert!(branch.own_speed_changed_during_escape);
        assert_eq!(
            bind_plant_continuation(&observed, &[branch; 4], &scene, Tick(13), bend),
            Ok(None)
        );
    }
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
