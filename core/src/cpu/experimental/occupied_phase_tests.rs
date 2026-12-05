use std::collections::{BTreeMap, BTreeSet};

use crate::cpu::{
    BombKnowledge, ObservedActor, ObservedBomb, ObservedBombTrigger, UnknownBombFacts, WorkBudget,
};
use crate::game::arena::{ARENA_CELL_COUNT, ARENA_HEIGHT, ARENA_WIDTH};
use crate::game::{
    ActorInit, Arena, BlastKind, CellId, Direction, EnabledItems, EntityId, InputAction,
    PickupKind, Position, PunchActivationPolicy, RulesConfig, SeatId, SeatInput, SpeedLevel, State,
    StormCloudConfig, Terrain, Tick, World,
};
use crate::room::{RespawnLairConfig, RoomSettings, SpikePitConfig};

use super::Diagnostics;
use super::pair::MovementOrder;
use super::program::{OwnProgram, RivalProgram};
use super::rollout::rollout_branch;
use super::scenario_build::{ScenarioCache, build_scenario};
use super::scene::TacticalScene;
use super::tests::{confirmed_history, observation, rebuild};

fn bomb(id: u32, placed_at: u64, cell: CellId, owner: EntityId, remaining: u16) -> ObservedBomb {
    ObservedBomb {
        id: EntityId(id),
        placed_at: Tick(placed_at),
        cell,
        owner,
        range: 2,
        trigger: ObservedBombTrigger::Timed {
            remaining_ticks: remaining,
            paused: false,
        },
        blast: BlastKind::Standard,
        unknown: UnknownBombFacts::ALL,
    }
}

#[test]
fn e0_newborn_rival_death_returns_before_e1_changes_the_own_endpoint() {
    let mut parts = observation(180).into_parts();
    let ObservedActor::Visible(rival) = &mut parts.actors[0] else {
        unreachable!()
    };
    rival.bomb_capacity = 2;
    rival.live_bomb_count = 1;
    parts.bombs = BombKnowledge::Visible(vec![bomb(40, 1, CellId::new(3, 1), rival.id, 1)]);
    let observed = rebuild(parts);
    let scene = TacticalScene::new(
        &observed,
        &confirmed_history(&observed),
        &mut WorkBudget::new(1_000),
    )
    .unwrap();
    let mut work = WorkBudget::new(65_536);
    let empty = build_scenario(&observed, &[], &mut work).unwrap();
    let result = rollout_branch(
        &observed,
        &scene,
        &empty,
        Tick(181),
        OwnProgram::Plant(Direction::North),
        RivalProgram::Counter,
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

    assert!(result.win);
    let mut terrain = [Terrain::Floor; ARENA_CELL_COUNT];
    for row in 0..ARENA_HEIGHT {
        for column in 0..ARENA_WIDTH {
            if column == 0 || row == 0 || column == ARENA_WIDTH - 1 || row == ARENA_HEIGHT - 1 {
                terrain[usize::from(row) * usize::from(ARENA_WIDTH) + usize::from(column)] =
                    Terrain::Wall;
            }
        }
    }
    let arena = Arena::new(
        terrain,
        BTreeSet::new(),
        [CellId::new(1, 1), CellId::new(13, 11)],
    )
    .unwrap();
    let rules = RulesConfig::environment_v10(
        RoomSettings::DEFAULT.with_enabled_items(EnabledItems::EMPTY),
        StormCloudConfig::Disabled,
        RespawnLairConfig::Disabled,
        SpikePitConfig::Disabled,
    )
    .with_punch_activation_policy(PunchActivationPolicy::ContactV2);
    let actor = |id, seat, cell, heading| ActorInit {
        id: EntityId(id),
        seat,
        position: Position::center(cell),
        heading,
        speed: SpeedLevel::Base,
    };
    let world = World::with_pickups(
        arena,
        BTreeMap::new(),
        BTreeMap::new(),
        [(CellId::new(1, 1), PickupKind::BombCapacity)]
            .into_iter()
            .collect(),
    )
    .unwrap();
    let mut real = State::new_at_tick(
        rules,
        world,
        [
            actor(1, SeatId::One, CellId::new(1, 1), Direction::East),
            actor(2, SeatId::Two, CellId::new(7, 7), Direction::West),
        ],
        Tick(179),
    )
    .unwrap();
    crate::game::test_support::add_test_bomb_with_deadline(
        &mut real,
        EntityId(40),
        CellId::new(3, 1),
        EntityId(1),
        2,
        Tick(1),
        Tick(181),
    )
    .unwrap();
    real.step(&[]).unwrap();
    assert_eq!(real.actors()[0].bomb_capacity(), 2);
    real.step(&[
        SeatInput {
            seat: SeatId::Two,
            action: InputAction::Press(Direction::North),
        },
        SeatInput {
            seat: SeatId::Two,
            action: InputAction::PlaceBomb,
        },
        SeatInput {
            seat: SeatId::One,
            action: InputAction::Press(Direction::East),
        },
        SeatInput {
            seat: SeatId::One,
            action: InputAction::PlaceBomb,
        },
    ])
    .unwrap();
    assert_eq!(result.own_endpoint, real.actors()[1].position());
    assert!(!real.actors()[0].alive());
}

#[test]
fn occupied_rollout_visits_a_flame_born_and_expired_inside_the_legacy_60_to_180_jump() {
    let mut parts = observation(100).into_parts();
    let ObservedActor::Visible(rival) = &mut parts.actors[0] else {
        unreachable!()
    };
    rival.live_bomb_count = 1;
    parts.bombs = BombKnowledge::Visible(vec![bomb(40, 11, CellId::new(7, 4), rival.id, 91)]);
    let observed = rebuild(parts);
    let scene = TacticalScene::new(
        &observed,
        &confirmed_history(&observed),
        &mut WorkBudget::new(1_000),
    )
    .unwrap();
    let mut work = WorkBudget::new(65_536);
    let empty = build_scenario(&observed, &[], &mut work).unwrap();
    let result = rollout_branch(
        &observed,
        &scene,
        &empty,
        Tick(101),
        OwnProgram::Move(Direction::North),
        RivalProgram::Continue,
        Direction::South,
        MovementOrder::OwnFirst,
        false,
        None,
        &mut ScenarioCache::default(),
        &mut work,
        &mut Diagnostics::default(),
    )
    .unwrap();

    assert_eq!(result, None);
}
