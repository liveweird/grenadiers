use std::collections::BTreeSet;

use crate::cpu::{ManualIntent, WorkBudget};
use crate::game::{
    ActorInit, Arena, CellId, Direction, EntityId, PickupKind, Position, SeatId, SpeedLevel, State,
    Terrain, Tick, World,
};

use super::diagnostics::SelectionKind;
use super::evaluation::evaluate_root;
use super::foreign_escape_tests::{apply_three, observe, stopped_history};
use super::navigation::{StrategicGoal, TerrainCache, TerrainField};
use super::program::{OwnProgram, bend_program, retreat_direction};
use super::scenario_build::{ScenarioCache, build_owned_scenario};
use super::{Decision, Diagnostics, Objective, OwnAdmission, TacticalScene, decide};

const OWN: SeatId = SeatId::Two;
const RIVAL: SeatId = SeatId::One;
const PICKUP: CellId = CellId::new(7, 6);
const BLOCK: CellId = CellId::new(7, 5);

#[test]
fn useful_pickup_goal_prefers_committed_progress_over_safe_demolition() {
    let mut state = fixture();
    state.insert_test_pickup(PICKUP, PickupKind::BombCapacity);
    let mut observed = observe(&state, OWN);
    let mut history = stopped_history(&observed);
    let execution_tick = Tick(state.tick().0 + 1);
    let moving = completed_program(
        &observed,
        &history,
        execution_tick,
        OwnProgram::Move(Direction::North),
    );
    let planting = completed_program(
        &observed,
        &history,
        execution_tick,
        OwnProgram::Plant(Direction::East),
    );
    let move_components = moving.score.components();
    let plant_components = planting.score.components();
    let (_, _, move_progresses, move_demolition, _, move_progress) = move_components;
    let (_, _, plant_progresses, plant_demolition, _, plant_progress) = plant_components;
    assert_eq!((move_components.0, move_components.1), (0, 0));
    assert_eq!(
        (plant_components.0, plant_components.1),
        (move_components.0, move_components.1),
        "the comparison must not override terminal or winning-hypothesis priority"
    );
    assert!(move_progresses && move_progress > 0);
    assert_eq!(move_demolition, 0);
    assert!(!plant_progresses && plant_progress <= 0);
    assert!(plant_demolition > 0);
    assert!(
        moving.score > planting.score,
        "positive Pickup-prefix progress must outrank safe demolition: \
         move={move_components:?}, plant={plant_components:?}"
    );

    let mut decisions = 0;
    while state.world().exposed_pickups().contains_key(&PICKUP) && decisions < 10 {
        let start = state.actor(OWN).unwrap().position();
        let start_cost = pickup_cost(&observed, start);
        let decision = decide(
            &observed,
            &history,
            Tick(state.tick().0 + 1),
            &mut WorkBudget::new(65_536),
        );
        assert_eq!(decision.diagnostics.objective, Objective::Pickup);
        assert_eq!(decision.diagnostics.objective_target, Some(PICKUP));
        assert_eq!(
            decision.diagnostics.selected.map(|selected| selected.kind),
            Some(SelectionKind::ProjectedMove)
        );
        let bomb_accepted =
            apply_public_decision(&mut state, &mut observed, &mut history, &decision);
        assert!(!bomb_accepted);
        let committed_cost = pickup_cost(&observed, state.actor(OWN).unwrap().position());
        assert!(
            committed_cost < start_cost || !state.world().exposed_pickups().contains_key(&PICKUP)
        );
        decisions += 1;
    }
    assert!(decisions * 3 <= 30);
    assert!(!state.world().exposed_pickups().contains_key(&PICKUP));
    let own = state.actor(OWN).unwrap();
    assert!(own.alive());
    assert_eq!(own.bomb_capacity(), 2);
}

#[test]
fn a_planted_demolition_names_retained_escape_as_a_safety_interruption() {
    let mut state = fixture();
    state.insert_test_pickup(PICKUP, PickupKind::BombCapacity);
    let mut observed = observe(&state, OWN);
    let mut history = stopped_history(&observed);
    let execution_tick = Tick(state.tick().0 + 1);
    let bent = {
        let mut work = WorkBudget::new(1_000);
        let scene = TacticalScene::new(&observed, &history, &mut work).unwrap();
        bend_program(&observed, &scene, Direction::East, &mut work)
            .unwrap()
            .expect("the authored east/south escape bends")
    };
    let completed = completed_program(
        &observed,
        &history,
        execution_tick,
        OwnProgram::BentPlant(bent),
    );
    let proposal = completed.proposal;
    assert_eq!(proposal.intent.manual, Some(ManualIntent::Bomb));
    assert!(
        completed.continuation.is_some(),
        "the completed plant is bound"
    );
    let forced = Decision {
        proposal: Ok(proposal),
        continuation: completed.continuation,
        diagnostics: Diagnostics {
            selected: Some(completed.selected),
            ..Diagnostics::default()
        },
    };
    let bomb_accepted = apply_public_decision(&mut state, &mut observed, &mut history, &forced);
    assert!(bomb_accepted);

    let second = decide(
        &observed,
        &history,
        Tick(state.tick().0 + 1),
        &mut WorkBudget::new(65_536),
    );
    assert_eq!(
        second.diagnostics.selected.map(|selected| selected.kind),
        Some(SelectionKind::RetainedEscape),
        "an admitted plant must identify its safety continuation"
    );
    assert_eq!(second.diagnostics.objective, Objective::None);
    assert!(state.world().exposed_pickups().contains_key(&PICKUP));
}

fn completed_program(
    observation: &crate::cpu::Observation,
    history: &super::History,
    execution_tick: Tick,
    program: OwnProgram,
) -> super::evaluation::Completed {
    let mut work = WorkBudget::new(65_536);
    let scene = TacticalScene::new(observation, history, &mut work).unwrap();
    let empty = build_owned_scenario(
        observation,
        &[],
        scene.origin_grace,
        scene.observed_owned_bomb,
        &mut work,
    )
    .unwrap();
    let goal = StrategicGoal::select(observation, &scene, &mut work).unwrap();
    let retreat = retreat_direction(
        observation,
        scene.own.position,
        scene.rival.position,
        &mut work,
    )
    .unwrap();
    evaluate_root(
        observation,
        &scene,
        &empty,
        execution_tick,
        program,
        retreat,
        goal,
        &mut ScenarioCache::default(),
        &mut TerrainCache::default(),
        &mut work,
        &mut Diagnostics::default(),
    )
    .unwrap()
    .expect("the authored program completes")
}

fn apply_public_decision(
    state: &mut State,
    observed: &mut crate::cpu::Observation,
    history: &mut super::History,
    decision: &Decision,
) -> bool {
    let proposal = decision.proposal.expect("the authored decision completes");
    history.remember_decision(decision);
    apply_three(
        state,
        OWN,
        RIVAL,
        proposal.intent.movement,
        proposal.intent.manual == Some(ManualIntent::Bomb),
    );
    let bomb_accepted = state
        .world()
        .bombs()
        .values()
        .any(|bomb| bomb.owner() == EntityId(2) && bomb.placed_at() == proposal.execution_tick);
    history
        .admitted(OwnAdmission {
            key: history.key(),
            execution_tick: proposal.execution_tick,
            movement: Some(proposal.intent.movement),
            bomb_accepted,
        })
        .unwrap();
    *observed = observe(state, OWN);
    history
        .observe(observed, &mut WorkBudget::new(1_000))
        .unwrap();
    bomb_accepted
}

fn pickup_cost(observation: &crate::cpu::Observation, position: Position) -> u32 {
    TerrainField::new(
        observation,
        Position::center(PICKUP),
        &mut WorkBudget::new(2_000),
    )
    .unwrap()
    .cost(position)
}

fn fixture() -> State {
    let template = super::tests::observation(30);
    let mut terrain = template.parts().arena.terrain.clone();
    for wall in [CellId::new(6, 6), CellId::new(8, 6)] {
        let index = template.parts().arena.index(wall).unwrap();
        terrain[index] = Terrain::Wall;
    }
    let terrain = terrain.try_into().unwrap();
    let arena = Arena::new(
        terrain,
        BTreeSet::from([BLOCK]),
        [CellId::new(1, 1), CellId::new(13, 11)],
    )
    .unwrap();
    State::new_at_tick(
        super::model_differential_tests::rules(&template),
        World::new(arena),
        [
            actor(1, RIVAL, CellId::new(11, 10), Direction::West),
            actor(2, OWN, CellId::new(7, 7), Direction::North),
        ],
        Tick(30),
    )
    .unwrap()
}

fn actor(id: u32, seat: SeatId, cell: CellId, heading: Direction) -> ActorInit {
    ActorInit {
        id: EntityId(id),
        seat,
        position: Position::center(cell),
        heading,
        speed: SpeedLevel::Base,
    }
}
