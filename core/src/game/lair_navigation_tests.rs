use super::*;
use crate::game::{EntityId, fixed_arena};
use MobNavigationPolicy::{EscapeV2, LegacyV1};

fn clear_world() -> World {
    let mut world = World::new(fixed_arena());
    let blocks = world.arena.blocks().clone();
    world.arena.remove_blocks(&blocks);
    world
}

fn mob(position: Position, heading: Direction, leg_origin: Position) -> Mob {
    Mob {
        id: EntityId(90),
        lair: 0,
        position,
        heading,
        residual: 36,
        leg_origin,
        retreat_anchor: None,
        hazard_escape: None,
    }
}

fn advance(
    mob: &mut Mob,
    world: &World,
    danger: &BTreeSet<CellId>,
    tick: u64,
    policy: MobNavigationPolicy,
) {
    let mut budget = crate::game::mob_hazards::WorkBudget::new();
    advance_mob(
        mob,
        world,
        NavigationHazards::new(danger, None),
        &[],
        false,
        NavigationParameters {
            tick: Tick(tick),
            policy,
            sight_targets: &[],
        },
        &mut budget,
    );
}

fn departed(origin: Position, heading: Direction) -> Position {
    let mut departed = origin;
    match heading {
        Direction::North => departed.y -= 25,
        Direction::East => departed.x += 25,
        Direction::South => departed.y += 25,
        Direction::West => departed.x -= 25,
    }
    departed
}

#[test]
fn escape_navigation_completes_the_exit_from_a_dangerous_origin_on_every_axis() {
    let world = clear_world();
    let origin = Position::center(CellId::new(3, 3));
    let danger = BTreeSet::from([origin.cell().unwrap()]);
    for heading in DIRECTIONS {
        let position = departed(origin, heading);
        let mut mob = mob(position, heading, origin);
        for tick in 2..=80 {
            advance(&mut mob, &world, &danger, tick, EscapeV2);
            if mob.position.cell() != origin.cell() {
                break;
            }
        }
        assert_ne!(
            mob.position.cell(),
            origin.cell(),
            "failed heading {heading:?}"
        );
        assert_eq!(mob.heading, heading);
        assert_eq!(mob.retreat_anchor, None);
    }
}

#[test]
fn legacy_navigation_retains_the_dangerous_origin_oscillation() {
    let world = clear_world();
    let origin = Position::center(CellId::new(3, 3));
    let danger = BTreeSet::from([origin.cell().unwrap()]);
    let departed = departed(origin, Direction::North);
    let mut mob = mob(departed, Direction::North, origin);

    advance(&mut mob, &world, &danger, 2, LegacyV1);
    assert_eq!(mob.position, origin);
    assert_eq!(mob.retreat_anchor, Some(origin));

    advance(&mut mob, &world, &danger, 3, LegacyV1);
    assert_eq!(mob.position, departed);
    assert_eq!(mob.heading, Direction::North);
}

#[test]
fn danger_after_crossing_a_boundary_retreats_to_the_true_leg_origin_on_every_axis() {
    let world = clear_world();
    let cases = [
        (
            Position::center(CellId::new(3, 3)),
            Position { x: 4_200, y: 3_584 },
            Direction::East,
        ),
        (
            Position::center(CellId::new(5, 3)),
            Position { x: 5_000, y: 3_584 },
            Direction::West,
        ),
        (
            Position::center(CellId::new(3, 3)),
            Position { x: 3_584, y: 4_200 },
            Direction::South,
        ),
        (
            Position::center(CellId::new(3, 5)),
            Position { x: 3_584, y: 5_000 },
            Direction::North,
        ),
    ];
    for (origin, position, heading) in cases {
        let danger = BTreeSet::from([position.cell().unwrap()]);
        let clear = BTreeSet::new();
        let mut mob = mob(position, heading, origin);
        mob.residual = 0;
        let before = manhattan(mob.position, origin);
        advance(&mut mob, &world, &danger, 1, EscapeV2);
        assert!(manhattan(mob.position, origin) < before);
        assert_eq!(mob.retreat_anchor, Some(origin));

        for tick in 2..80 {
            advance(&mut mob, &world, &clear, tick, EscapeV2);
            if mob.position == origin {
                break;
            }
        }
        assert_eq!(mob.position, origin);
        advance(&mut mob, &world, &clear, 80, EscapeV2);
        assert_eq!(mob.retreat_anchor, None);
    }
}

fn manhattan(left: Position, right: Position) -> u64 {
    i64::from(left.x).abs_diff(i64::from(right.x)) + i64::from(left.y).abs_diff(i64::from(right.y))
}

#[test]
fn sight_patrol_retreats_from_a_dynamically_blocked_leg_on_both_sides_of_the_boundary() {
    let destination = CellId::new(4, 3);
    let world = crate::game::World::new(
        crate::game::Arena::new(
            crate::game::fixtures::classic_terrain(),
            BTreeSet::from([destination]),
            crate::game::fixtures::classic_spawns(),
        )
        .unwrap(),
    );
    let origin = Position::center(CellId::new(3, 3));
    for policy in [
        MobNavigationPolicy::SightPatrolV5,
        MobNavigationPolicy::SightEscapeV6,
    ] {
        for offset in [100, 700] {
            let position = Position {
                x: origin.x + offset,
                y: origin.y,
            };
            let mut mob = mob(position, Direction::East, origin);
            mob.residual = 0;

            advance(&mut mob, &world, &BTreeSet::new(), 1, policy);

            assert!(
                mob.position.x < position.x,
                "policy {policy:?}, offset {offset}"
            );
            assert_eq!(mob.heading, Direction::West);
            assert_eq!(mob.retreat_anchor, Some(origin));
            for tick in 2..=40 {
                advance(&mut mob, &world, &BTreeSet::new(), tick, policy);
                if mob.position == origin {
                    break;
                }
            }
            assert_eq!(mob.position, origin, "policy {policy:?}, offset {offset}");
        }
    }
}

#[test]
fn sight_escape_commitment_still_retreats_from_a_new_hard_obstacle() {
    let destination = CellId::new(4, 3);
    let world = crate::game::World::new(
        crate::game::Arena::new(
            crate::game::fixtures::classic_terrain(),
            BTreeSet::from([destination]),
            crate::game::fixtures::classic_spawns(),
        )
        .unwrap(),
    );
    let origin = Position::center(CellId::new(3, 3));
    let position = Position {
        x: origin.x + 100,
        y: origin.y,
    };
    for policy in [
        MobNavigationPolicy::SightEscapeV6,
        MobNavigationPolicy::SightEscapeV7,
    ] {
        let mut mob = mob(position, Direction::East, origin);
        mob.hazard_escape = Some(super::super::escape_commitment::EscapeCommitment::for_test(
            destination,
        ));

        advance(
            &mut mob,
            &world,
            &BTreeSet::from([CellId::new(3, 3), destination]),
            1,
            policy,
        );

        assert!(mob.position.x < position.x);
        assert_eq!(mob.heading, Direction::West);
        assert_eq!(mob.retreat_anchor, Some(origin));
        assert!(mob.hazard_escape.is_none());
    }
}

#[test]
fn sight_escape_v7_does_not_continue_a_retreat_into_active_fire() {
    let origin = Position::center(CellId::new(3, 3));
    let position = Position {
        x: origin.x + 200,
        y: origin.y,
    };
    let mut mob = mob(position, Direction::West, origin);
    mob.retreat_anchor = Some(origin);
    let mut world = clear_world();
    world.hazards.insert(CellId::new(3, 3), Tick(100));

    advance(
        &mut mob,
        &world,
        &BTreeSet::from([CellId::new(3, 3), CellId::new(4, 3)]),
        1,
        MobNavigationPolicy::SightEscapeV7,
    );

    assert!(mob.position.x > position.x);
    assert_eq!(mob.heading, Direction::East);
    assert_ne!(mob.retreat_anchor, Some(origin));
}

#[test]
fn sight_patrol_does_not_retreat_for_a_block_beyond_the_next_center() {
    let world = crate::game::World::new(
        crate::game::Arena::new(
            crate::game::fixtures::classic_terrain(),
            BTreeSet::from([CellId::new(5, 3)]),
            crate::game::fixtures::classic_spawns(),
        )
        .unwrap(),
    );
    let origin = Position::center(CellId::new(3, 3));
    let position = Position {
        x: origin.x + 700,
        y: origin.y,
    };
    let mut mob = mob(position, Direction::East, origin);
    mob.residual = 0;

    advance(
        &mut mob,
        &world,
        &BTreeSet::new(),
        1,
        MobNavigationPolicy::SightPatrolV5,
    );

    assert!(mob.position.x > position.x);
    assert_eq!(mob.heading, Direction::East);
    assert_eq!(mob.retreat_anchor, None);
}
