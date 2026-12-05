use std::collections::{BTreeMap, BTreeSet};

use grenadiers_core::game::{
    ActorInit, Arena, CellId, Direction, EntityId, PickupKind, Position, RoundAssignment, SeatId,
    SimulationSeed, State, World, fixed_arena,
};
use grenadiers_core::room::RoomSettings;

use super::STARTS;

pub(super) fn controlled_state(basis: &State, settings: RoomSettings) -> State {
    let fixed = fixed_arena();
    let terrain = std::array::from_fn(|index| {
        fixed
            .terrain(CellId::new((index % 15) as u16, (index / 15) as u16))
            .unwrap()
    });
    let arena = Arena::new(
        terrain,
        blocks(),
        [
            CellId::new(1, 1),
            CellId::new(13, 1),
            CellId::new(1, 11),
            CellId::new(13, 11),
        ],
    )
    .unwrap();
    let pickups = BTreeMap::from([
        (STARTS[2], PickupKind::ShortFuse),
        (STARTS[3], PickupKind::ShortFuse),
    ]);
    let world = World::with_pickups(arena, BTreeMap::new(), BTreeMap::new(), pickups).unwrap();
    let actors = SeatId::ALL.map(|seat| ActorInit {
        id: EntityId(seat.index() as u32 + 1),
        seat,
        position: Position::center(STARTS[seat.index()]),
        heading: Direction::South,
        speed: settings.starting_speed(),
    });
    State::new_at_tick_with_assignment_and_seed(
        *basis.rules(),
        world,
        actors,
        basis.tick(),
        RoundAssignment::first(),
        SimulationSeed::new([35; 32]),
    )
    .unwrap()
}

fn blocks() -> BTreeSet<CellId> {
    const RAW: &[(u16, u16)] = &[
        (3, 1),
        (4, 1),
        (6, 1),
        (7, 1),
        (8, 1),
        (10, 1),
        (3, 2),
        (5, 2),
        (9, 2),
        (11, 2),
        (1, 3),
        (2, 3),
        (5, 3),
        (6, 3),
        (8, 3),
        (9, 3),
        (12, 3),
        (1, 4),
        (5, 4),
        (7, 4),
        (9, 4),
        (13, 4),
        (2, 5),
        (3, 5),
        (5, 5),
        (6, 5),
        (7, 5),
        (8, 5),
        (9, 5),
        (11, 5),
        (12, 5),
        (1, 6),
        (3, 6),
        (5, 6),
        (7, 6),
        (9, 6),
        (11, 6),
        (13, 6),
        (2, 7),
        (3, 7),
        (5, 7),
        (6, 7),
        (7, 7),
        (8, 7),
        (9, 7),
        (11, 7),
        (12, 7),
        (1, 8),
        (5, 8),
        (7, 8),
        (9, 8),
        (13, 8),
        (2, 9),
        (5, 9),
        (6, 9),
        (8, 9),
        (9, 9),
        (12, 9),
        (3, 10),
        (5, 10),
        (9, 10),
        (11, 10),
        (4, 11),
        (6, 11),
        (7, 11),
        (8, 11),
        (10, 11),
    ];
    RAW.iter()
        .map(|&(column, row)| CellId::new(column, row))
        .collect()
}
