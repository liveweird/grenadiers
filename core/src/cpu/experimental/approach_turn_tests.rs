use crate::cpu::{ObservedActor, WorkBudget};
use crate::game::{CellId, Direction, Position, SpeedLevel, Tick};

use super::approach_turn::{CompletedDirections, approach_turn_programs};
use super::navigation::{StrategicGoal, TerrainCache};
use super::program::BendProgram;
use super::program::retreat_direction;
use super::scenario_build::{ScenarioCache, build_scenario};
use super::tests::{confirmed_history, observation, rebuild};
use super::{Diagnostics, NoPlan, Objective, TacticalScene};

fn scene_at(position: Position, speed: SpeedLevel) -> (crate::cpu::Observation, TacticalScene) {
    let mut parts = observation(20).into_parts();
    let ObservedActor::Visible(own) = &mut parts.actors[1] else {
        unreachable!()
    };
    own.position = position;
    own.speed = speed;
    let observed = rebuild(parts);
    let scene = TacticalScene::new(
        &observed,
        &confirmed_history(&observed),
        &mut WorkBudget::new(1_000),
    )
    .unwrap();
    (observed, scene)
}

#[test]
fn current_center_generates_zero_switch_turns_without_a_root_pulse() {
    let center = Position::center(CellId::new(7, 7));
    let (observed, scene) = scene_at(center, SpeedLevel::Base);
    let programs = approach_turn_programs(&observed, &scene, &mut WorkBudget::new(1_000)).unwrap();

    assert!(programs.contains(&BendProgram {
        root: Direction::North,
        turn: Direction::West,
        switch_offset: 0,
        end_offset: 60,
    }));
    assert!(programs.contains(&BendProgram {
        root: Direction::North,
        turn: Direction::East,
        switch_offset: 0,
        end_offset: 60,
    }));
    assert_eq!(programs.len(), 4);
    for turn in [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West,
    ] {
        assert_eq!(
            programs
                .iter()
                .filter(|program| program.switch_offset == 0 && program.turn == turn)
                .count(),
            1
        );
    }
}

#[test]
fn zero_switch_scoring_can_select_east_and_south_semantic_programs() {
    let center = Position::center(CellId::new(7, 7));
    let (observed, scene) = scene_at(center, SpeedLevel::Base);
    for (turn, target) in [
        (Direction::East, CellId::new(10, 7)),
        (Direction::South, CellId::new(7, 10)),
    ] {
        let mut work = WorkBudget::new(65_536);
        let scenario = build_scenario(&observed, &[], &mut work).unwrap();
        let retreat = retreat_direction(
            &observed,
            scene.own.position,
            scene.rival.position,
            &mut work,
        )
        .unwrap();
        let completed = super::approach_turn::search_programs(
            &observed,
            &scene,
            &scenario,
            Tick(21),
            retreat,
            StrategicGoal {
                objective: Objective::Frontier,
                target: Some(Position::center(target)),
                rival_reachable: false,
            },
            &mut ScenarioCache::default(),
            &mut TerrainCache::default(),
            &mut work,
            &mut Diagnostics::default(),
        )
        .unwrap();

        assert_eq!(
            completed.proposal.intent.movement,
            crate::cpu::MovementIntent::Direction(turn)
        );
        assert_eq!(completed.selected.turn, Some(turn));
    }
}

#[test]
fn nearest_junction_uses_floor_and_ceiling_cadence_timings() {
    let start = Position::center(CellId::new(7, 7));
    let (mut observed, _) = scene_at(start, SpeedLevel::Base);
    let mut parts = observed.into_parts();
    parts.arena.blocks.extend([
        CellId::new(6, 7),
        CellId::new(8, 7),
        CellId::new(6, 6),
        CellId::new(8, 6),
    ]);
    observed = rebuild(parts);
    let scene = TacticalScene::new(
        &observed,
        &confirmed_history(&observed),
        &mut WorkBudget::new(1_000),
    )
    .unwrap();
    let programs = approach_turn_programs(&observed, &scene, &mut WorkBudget::new(1_000)).unwrap();
    let north = programs
        .iter()
        .filter(|program| program.root == Direction::North)
        .copied()
        .collect::<Vec<_>>();

    assert_eq!(north.len(), 4);
    assert_eq!(
        north
            .iter()
            .map(|program| program.switch_offset)
            .collect::<Vec<_>>(),
        vec![39, 42, 39, 42]
    );
    assert!(
        north
            .iter()
            .all(|program| program.end_offset == program.switch_offset + 60)
    );
}

#[test]
fn blocked_first_corridor_cell_prevents_farther_junction_generation() {
    let center = Position::center(CellId::new(7, 7));
    let (mut observed, _) = scene_at(center, SpeedLevel::Base);
    let mut parts = observed.into_parts();
    parts
        .arena
        .blocks
        .extend([CellId::new(6, 7), CellId::new(8, 7), CellId::new(7, 6)]);
    observed = rebuild(parts);
    let scene = TacticalScene::new(
        &observed,
        &confirmed_history(&observed),
        &mut WorkBudget::new(1_000),
    )
    .unwrap();

    let programs = approach_turn_programs(&observed, &scene, &mut WorkBudget::new(1_000)).unwrap();
    assert!(
        programs
            .iter()
            .all(|program| program.root != Direction::North)
    );
}

#[test]
fn generation_has_an_exact_charged_budget_boundary() {
    let center = Position::center(CellId::new(7, 7));
    let (observed, scene) = scene_at(center, SpeedLevel::Base);
    let mut ample = WorkBudget::new(1_000);
    let expected = approach_turn_programs(&observed, &scene, &mut ample).unwrap();
    let exact_units = ample.spent();

    let mut below = WorkBudget::new(exact_units - 1);
    assert_eq!(
        approach_turn_programs(&observed, &scene, &mut below),
        Err(NoPlan::WorkExhausted)
    );
    let mut exact = WorkBudget::new(exact_units);
    assert_eq!(
        approach_turn_programs(&observed, &scene, &mut exact),
        Ok(expected)
    );
    assert_eq!(exact.spent(), exact_units);
}

#[test]
fn completed_semantic_directions_remain_seen_across_a_mixed_sequence() {
    let zero_west = BendProgram {
        root: Direction::North,
        turn: Direction::West,
        switch_offset: 0,
        end_offset: 60,
    };
    let positive_east = BendProgram {
        root: Direction::East,
        turn: Direction::North,
        switch_offset: 21,
        end_offset: 81,
    };
    let later_west = BendProgram {
        root: Direction::West,
        turn: Direction::South,
        switch_offset: 24,
        end_offset: 84,
    };
    let mut completed = CompletedDirections::default();

    completed.insert(zero_west);
    assert!(!completed.contains(positive_east));
    completed.insert(positive_east);
    assert!(completed.contains(later_west));
}
