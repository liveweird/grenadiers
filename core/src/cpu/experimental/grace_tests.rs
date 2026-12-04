use std::collections::BTreeSet;

use crate::game::{
    ActorInit, Arena, CellId, Direction, EntityId, InputAction, Position, SeatId, SeatInput,
    SpeedLevel, State, Tick, World,
};

use super::grace::BombGrace;
use super::model_differential_tests::rules;
use super::tests::{observation, rebuild};

#[test]
fn placement_grants_bounded_grace_to_every_overlapping_actor_until_exit() {
    let bomb_cell = CellId::new(5, 5);
    let own = Position::center(bomb_cell);
    let rival = Position {
        x: i32::from(6_u16) * crate::game::types::UNITS_PER_CELL
            + crate::game::types::HALF_FOOTPRINT
            - 1,
        y: own.y,
    };
    let mut own_grace = BombGrace::default();
    let mut rival_grace = BombGrace::default();
    assert!(own_grace.grant_if_overlapping(bomb_cell, own));
    assert!(rival_grace.grant_if_overlapping(bomb_cell, rival));
    assert!(own_grace.permits(bomb_cell));
    assert!(rival_grace.permits(bomb_cell));
    assert_eq!(real_grace_counts(own, rival), [1, 1]);

    own_grace.retain_overlapping(Position::center(CellId::new(7, 5)));
    assert!(!own_grace.permits(bomb_cell));
}

#[test]
fn grace_tracks_at_most_two_distinct_overlapping_bombs() {
    let position = Position {
        x: 6 * crate::game::types::UNITS_PER_CELL,
        y: Position::center(CellId::new(5, 5)).y,
    };
    let mut grace = BombGrace::default();
    assert!(grace.grant_if_overlapping(CellId::new(5, 5), position));
    assert!(grace.grant_if_overlapping(CellId::new(6, 5), position));
    assert!(!grace.grant_if_overlapping(CellId::new(5, 6), position));
}

fn real_grace_counts(own: Position, rival: Position) -> [usize; 2] {
    let mut parts = observation(12).into_parts();
    let crate::cpu::ObservedActor::Visible(one) = &mut parts.actors[0] else {
        unreachable!()
    };
    one.position = own;
    let crate::cpu::ObservedActor::Visible(two) = &mut parts.actors[1] else {
        unreachable!()
    };
    two.position = rival;
    let observed = rebuild(parts);
    let terrain: [crate::game::Terrain; crate::game::arena::ARENA_CELL_COUNT] =
        observed.parts().arena.terrain.clone().try_into().unwrap();
    let arena = Arena::new(
        terrain,
        BTreeSet::new(),
        [CellId::new(1, 1), CellId::new(13, 11)],
    )
    .unwrap();
    let actors = [
        ActorInit {
            id: EntityId(1),
            seat: SeatId::One,
            position: own,
            heading: Direction::East,
            speed: SpeedLevel::Base,
        },
        ActorInit {
            id: EntityId(2),
            seat: SeatId::Two,
            position: rival,
            heading: Direction::West,
            speed: SpeedLevel::Base,
        },
    ];
    let mut state =
        State::new_at_tick(rules(&observed), World::new(arena), actors, Tick(12)).unwrap();
    state
        .step(&[SeatInput {
            seat: SeatId::One,
            action: InputAction::PlaceBomb,
        }])
        .unwrap();
    [
        state.actors()[0].bomb_grace.len(),
        state.actors()[1].bomb_grace.len(),
    ]
}
