use super::*;
use crate::game::{
    ActorInit, Arena, Bomb, BombTrigger, EffectKind, EntityId, Equipment, OilState, Position,
    RulesConfig, SeatId, SpeedLevel, State, StormCloudConfig, fixed_arena, fixtures,
};
use crate::room::{RespawnLairConfig, RespawnLairSettings, RoomSettings};
use std::collections::BTreeMap;

fn clear_world() -> World {
    let mut world = World::new(fixed_arena());
    let blocks = world.arena.blocks().clone();
    world.arena.remove_blocks(&blocks);
    world
}

fn world_with_blocks(blocks: impl IntoIterator<Item = CellId>) -> World {
    World::new(
        Arena::new(
            fixtures::classic_terrain(),
            blocks.into_iter().collect(),
            fixtures::classic_spawns(),
        )
        .unwrap(),
    )
}

fn target(rank: usize, column: u16, row: u16) -> SightTarget {
    SightTarget {
        rank,
        cell: CellId::new(column, row),
    }
}

fn choice(
    world: &World,
    origin: CellId,
    heading: Direction,
    targets: &[SightTarget],
) -> Option<Direction> {
    choose_direction(
        origin,
        heading,
        world,
        &BTreeSet::new(),
        None,
        targets,
        Tick(1),
    )
    .map(|index| {
        [
            Direction::North,
            Direction::East,
            Direction::South,
            Direction::West,
        ][index as usize]
    })
}

#[test]
fn visible_targets_are_chased_on_every_axis() {
    let world = clear_world();
    let origin = CellId::new(5, 5);
    for (target, expected) in [
        (target(0, 5, 2), Direction::North),
        (target(0, 8, 5), Direction::East),
        (target(0, 5, 8), Direction::South),
        (target(0, 2, 5), Direction::West),
    ] {
        assert_eq!(
            choice(&world, origin, Direction::South, &[target]),
            Some(expected)
        );
    }
}

#[test]
fn nearest_visible_target_wins_then_round_order_breaks_ties() {
    let world = clear_world();
    let origin = CellId::new(5, 5);
    assert_eq!(
        choice(
            &world,
            origin,
            Direction::South,
            &[target(1, 5, 2), target(0, 7, 5)],
        ),
        Some(Direction::East)
    );
    assert_eq!(
        choice(
            &world,
            origin,
            Direction::South,
            &[target(0, 5, 3), target(1, 7, 5)],
        ),
        Some(Direction::North)
    );
}

#[test]
fn diagonal_and_around_corner_targets_do_not_override_patrol() {
    let world = clear_world();
    assert_eq!(
        choice(
            &world,
            CellId::new(5, 5),
            Direction::East,
            &[target(0, 7, 7)],
        ),
        Some(Direction::East)
    );
}

#[test]
fn wall_soft_block_and_bomb_occlude_through_the_target_cell() {
    let origin = CellId::new(1, 1);
    let target_cell = CellId::new(5, 1);

    let wall_world = clear_world();
    assert_ne!(
        choice(
            &wall_world,
            CellId::new(1, 2),
            Direction::South,
            &[target(0, 3, 2)],
        ),
        Some(Direction::East)
    );

    let soft_world = world_with_blocks([CellId::new(3, 1)]);
    assert_eq!(
        choice(&soft_world, origin, Direction::South, &[target(0, 5, 1)]),
        Some(Direction::South)
    );

    let mut bomb_world = clear_world();
    bomb_world.bombs.insert(
        EntityId(90),
        Bomb::new(
            EntityId(90),
            target_cell,
            EntityId(1),
            2,
            Tick(0),
            BombTrigger::Remote,
        )
        .unwrap(),
    );
    assert_eq!(
        choice(&bomb_world, origin, Direction::South, &[target(0, 5, 1)]),
        Some(Direction::South)
    );
}

#[test]
fn unlit_oil_occludes_sight() {
    let mut arena = fixed_arena();
    let blocks = arena.blocks().clone();
    arena.remove_blocks(&blocks);
    let world = World::with_pickups_and_oil(
        arena,
        BTreeMap::new(),
        BTreeMap::new(),
        BTreeMap::new(),
        BTreeMap::from([(CellId::new(3, 1), OilState::Unlit)]),
    )
    .unwrap();
    assert_eq!(
        choice(
            &world,
            CellId::new(1, 1),
            Direction::South,
            &[target(0, 5, 1)],
        ),
        Some(Direction::South)
    );
}

#[test]
fn patrol_prefers_forward_left_right_and_reverses_only_at_a_dead_end() {
    let origin = CellId::new(5, 5);
    let world = clear_world();
    assert_eq!(
        choice(&world, origin, Direction::East, &[]),
        Some(Direction::East)
    );

    let world = world_with_blocks([CellId::new(6, 5)]);
    assert_eq!(
        choice(&world, origin, Direction::East, &[]),
        Some(Direction::North)
    );

    let world = world_with_blocks([CellId::new(6, 5), CellId::new(5, 4)]);
    assert_eq!(
        choice(&world, origin, Direction::East, &[]),
        Some(Direction::South)
    );

    let world = world_with_blocks([CellId::new(6, 5), CellId::new(5, 4), CellId::new(5, 6)]);
    assert_eq!(
        choice(&world, origin, Direction::East, &[]),
        Some(Direction::West)
    );
}

#[test]
fn visible_chase_yields_to_immediate_hazards() {
    let world = clear_world();
    let origin = CellId::new(5, 5);
    let danger = BTreeSet::from([CellId::new(6, 5)]);
    let direction = choose_direction(
        origin,
        Direction::East,
        &world,
        &danger,
        None,
        &[target(0, 8, 5)],
        Tick(1),
    );

    assert_eq!(direction, Some(0));
}

#[test]
fn same_cell_target_stays_still() {
    let world = clear_world();
    let origin = CellId::new(5, 5);
    assert_eq!(
        choice(&world, origin, Direction::East, &[target(0, 5, 5)]),
        None
    );
    assert_eq!(Position::center(origin), Position::center(origin));
}

#[test]
fn sight_navigation_policies_keep_their_escape_capabilities() {
    let policy = crate::game::MobNavigationPolicy::SightPatrolV5;
    assert_eq!(policy.version(), 5);
    assert!(policy.has_escape_navigation());
    assert!(policy.has_timed_escape_navigation());

    let policy = crate::game::MobNavigationPolicy::SightEscapeV6;
    assert_eq!(policy.version(), 6);
    assert!(policy.has_escape_navigation());
    assert!(policy.has_timed_escape_navigation());
    assert!(policy.has_sight_navigation());

    let policy = crate::game::MobNavigationPolicy::SightEscapeV7;
    assert_eq!(policy.version(), 7);
    assert!(policy.has_escape_navigation());
    assert!(policy.has_timed_escape_navigation());
    assert!(policy.has_sight_navigation());
}

fn sight_game(
    policy: crate::game::MobNavigationPolicy,
    one: CellId,
    two: CellId,
    mob: CellId,
    heading: Direction,
) -> State {
    let rules = RulesConfig::environment_v9_with_mob_navigation(
        RoomSettings::DEFAULT,
        StormCloudConfig::Disabled,
        RespawnLairConfig::Enabled(RespawnLairSettings::new(60).unwrap()),
        policy,
    );
    let actors = [(SeatId::One, one), (SeatId::Two, two)].map(|(seat, cell)| ActorInit {
        id: EntityId(10 + seat.index() as u32),
        seat,
        position: Position::center(cell),
        heading: Direction::East,
        speed: SpeedLevel::Base,
    });
    let mut game = State::new(rules, clear_world(), actors).unwrap();
    game.insert_test_mob(EntityId(90), Position::center(mob), heading);
    game
}

#[test]
fn live_v5_chases_visible_targets_but_cloaked_relocation_cannot_change_patrol() {
    let origin = CellId::new(5, 5);
    let mut visible = sight_game(
        crate::game::MobNavigationPolicy::SightPatrolV5,
        CellId::new(8, 5),
        CellId::new(11, 9),
        origin,
        Direction::South,
    );
    visible.step(&[]).unwrap();
    assert_eq!(visible.mobs()[0].heading, Direction::East);

    let mut hidden = sight_game(
        crate::game::MobNavigationPolicy::SightPatrolV5,
        CellId::new(8, 5),
        CellId::new(11, 9),
        origin,
        Direction::South,
    );
    hidden.apply_test_effect(SeatId::One, EffectKind::InvisibilityCloak, Tick(0));
    let mut relocated = hidden.clone();
    relocated.set_test_actor_pose(
        SeatId::One,
        Position::center(CellId::new(5, 2)),
        Direction::South,
    );
    hidden.step(&[]).unwrap();
    relocated.step(&[]).unwrap();

    assert_eq!(hidden.mobs(), relocated.mobs());
    assert_eq!(hidden.mobs()[0].heading, Direction::South);
}

#[test]
fn live_v6_retains_v5_sight_and_patrol_outside_hazards() {
    let origin = CellId::new(5, 5);
    let mut v5 = sight_game(
        crate::game::MobNavigationPolicy::SightPatrolV5,
        CellId::new(8, 5),
        CellId::new(11, 9),
        origin,
        Direction::South,
    );
    let mut v6 = sight_game(
        crate::game::MobNavigationPolicy::SightEscapeV6,
        CellId::new(8, 5),
        CellId::new(11, 9),
        origin,
        Direction::South,
    );

    for _ in 0..80 {
        v5.step(&[]).unwrap();
        v6.step(&[]).unwrap();
        assert_eq!(v6.mobs(), v5.mobs());
    }
}

#[test]
fn live_v5_same_cell_contact_stays_centered_and_remains_damaging() {
    let origin = CellId::new(5, 5);
    let mut game = sight_game(
        crate::game::MobNavigationPolicy::SightPatrolV5,
        origin,
        CellId::new(11, 9),
        origin,
        Direction::North,
    );
    game.replace_test_actor_equipment(SeatId::One, Equipment::Heart);

    game.step(&[]).unwrap();
    assert_eq!(game.mobs()[0].position, Position::center(origin));
    assert!(game.actors()[0].alive());
    assert_eq!(game.actors()[0].inventory().equipment(), None);

    for _ in 0..120 {
        if !game.actors()[0].alive() {
            break;
        }
        game.step(&[]).unwrap();
        assert_eq!(game.mobs()[0].position, Position::center(origin));
    }
    assert!(!game.actors()[0].alive());
}
