use std::collections::BTreeSet;

use crate::cpu::MovementIntent;
use crate::game::arena::{ARENA_CELL_COUNT, ARENA_HEIGHT, ARENA_WIDTH};
use crate::game::{
    ActorInit, Arena, BombTrigger, CellId, Direction, EntityId, InputAction, PickupKind, Position,
    SeatId, SeatInput, SpeedLevel, State, StepEventKind, StepReport, Terrain, Tick, World,
};

use super::tests::observation;

pub(super) const OWN: SeatId = SeatId::Two;
pub(super) const RIVAL: SeatId = SeatId::One;

#[test]
fn map37_counter_bomb_chains_early_and_shortens_the_incoming_blast() {
    let mut control = fixture();
    let mut counter = fixture();

    let _ = step_tape(&mut control, false, Tick(7_054));
    let _ = step_tape(&mut counter, true, Tick(6_898));
    let planted = counter
        .world()
        .bombs()
        .values()
        .find(|bomb| bomb.owner() == EntityId(2))
        .copied()
        .expect("ordinary placement creates the counter bomb");
    assert_eq!(planted.cell(), CellId::new(12, 11));
    assert_eq!(planted.range(), 3);
    assert_eq!(planted.placed_at(), Tick(6_898));
    assert_eq!(
        planted.trigger(),
        BombTrigger::Timed {
            detonates_at: Tick(7_078)
        }
    );

    let detonation = step_tape(&mut counter, true, Tick(7_054));
    let detonated = detonation
        .events
        .iter()
        .filter_map(|event| match event.kind {
            StepEventKind::BombDetonated(bomb) => Some(bomb.id),
            _ => None,
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(detonation.tick, Tick(7_054));
    assert_eq!(detonated, BTreeSet::from([EntityId(26), planted.id()]));
    assert!(control.world().hazards().contains_key(&CellId::new(8, 11)));
    assert!(!control.actors()[OWN.index()].alive());
    assert!(control.result().is_some());
    assert!(
        counter.world().bombs().is_empty(),
        "the old blast chains the new bomb"
    );
    assert!(counter.world().hazards().contains_key(&CellId::new(9, 11)));
    assert!(!counter.world().hazards().contains_key(&CellId::new(8, 11)));
    assert!(counter.actors()[OWN.index()].alive());
    assert_eq!(
        counter.actors()[OWN.index()].position().cell(),
        Some(CellId::new(8, 11))
    );
    assert!(counter.actors()[RIVAL.index()].alive());
    assert_eq!(counter.result(), None);

    let _ = step_tape(&mut counter, true, Tick(7_083));
    assert_eq!(
        counter.world().hazards().get(&CellId::new(9, 11)),
        Some(&Tick(7_084))
    );
    let _ = step_tape(&mut counter, true, Tick(7_084));
    assert!(counter.world().hazards().is_empty());
    let _ = step_tape(&mut counter, true, Tick(7_085));
    assert!(counter.world().hazards().is_empty());
    assert!(counter.actors()[OWN.index()].alive());
    assert!(counter.actors()[RIVAL.index()].alive());
    assert_eq!(counter.result(), None);
}

pub(super) fn fixture() -> State {
    let mut terrain = [Terrain::Floor; ARENA_CELL_COUNT];
    for row in 0..ARENA_HEIGHT {
        for column in 0..ARENA_WIDTH {
            if row == 0
                || column == 0
                || row == ARENA_HEIGHT - 1
                || column == ARENA_WIDTH - 1
                || (row.is_multiple_of(2) && column.is_multiple_of(2))
            {
                terrain[usize::from(row * ARENA_WIDTH + column)] = Terrain::Wall;
            }
        }
    }
    let blocks = [
        (9, 2),
        (6, 3),
        (8, 3),
        (1, 4),
        (3, 4),
        (5, 4),
        (7, 4),
        (9, 4),
        (1, 5),
        (2, 5),
        (3, 5),
        (13, 5),
        (1, 6),
        (3, 6),
        (5, 6),
        (7, 6),
        (9, 6),
        (1, 7),
        (2, 7),
        (3, 7),
        (1, 8),
        (3, 8),
        (5, 8),
        (7, 8),
        (9, 8),
        (1, 9),
        (3, 9),
        (5, 9),
        (6, 9),
        (8, 9),
        (9, 9),
        (3, 10),
        (5, 10),
        (7, 10),
        (9, 10),
        (11, 10),
        (3, 11),
        (4, 11),
        (7, 11),
    ]
    .into_iter()
    .map(|(column, row)| CellId::new(column, row))
    .collect::<BTreeSet<_>>();
    let arena = Arena::new(terrain, blocks, [CellId::new(1, 1), CellId::new(13, 11)]).unwrap();
    let rules = super::model_differential_tests::rules(&observation(1));
    let mut state = State::new_at_tick(
        rules,
        World::new(arena),
        [
            actor(
                1,
                RIVAL,
                Position {
                    x: 13_824,
                    y: 10_883,
                },
                Direction::North,
            ),
            actor(
                2,
                OWN,
                Position {
                    x: 12_505,
                    y: 11_776,
                },
                Direction::East,
            ),
        ],
        Tick(6_887),
    )
    .unwrap();
    for upgrade in 0..10 {
        state.insert_test_pickup(
            CellId::new(13, 10),
            if upgrade < 7 {
                PickupKind::BombCapacity
            } else {
                PickupKind::BlastRange
            },
        );
        if upgrade < 2 {
            state.insert_test_pickup(
                CellId::new(12, 11),
                if upgrade == 0 {
                    PickupKind::BombCapacity
                } else {
                    PickupKind::BlastRange
                },
            );
        }
        state.step(&[]).unwrap();
    }
    state.set_test_actor_pose(
        OWN,
        Position {
            x: 12_505,
            y: 11_776,
        },
        Direction::East,
    );
    state.set_test_actor_pose(
        RIVAL,
        Position {
            x: 13_824,
            y: 10_883,
        },
        Direction::North,
    );
    assert_eq!(state.actors()[OWN.index()].bomb_capacity(), 2);
    assert_eq!(state.actors()[OWN.index()].bomb_range(), 3);
    assert_eq!(state.actors()[RIVAL.index()].bomb_capacity(), 8);
    assert_eq!(state.actors()[RIVAL.index()].bomb_range(), 5);
    state
        .insert_test_bomb(
            EntityId(26),
            CellId::new(13, 11),
            EntityId(1),
            5,
            Tick(6_874),
            BombTrigger::Timed {
                detonates_at: Tick(7_054),
            },
        )
        .unwrap();
    assert_eq!(state.live_bomb_count(RIVAL), 1);
    state
}

fn actor(id: u32, seat: SeatId, position: Position, heading: Direction) -> ActorInit {
    ActorInit {
        id: EntityId(id),
        seat,
        position,
        heading,
        speed: SpeedLevel::Base,
    }
}

fn step_tape(state: &mut State, place: bool, end: Tick) -> StepReport {
    step_tape_with_stop(state, place, end, Tick(6_982))
}

pub(super) fn step_tape_with_stop(
    state: &mut State,
    place: bool,
    end: Tick,
    own_stop: Tick,
) -> StepReport {
    let mut last = None;
    while state.tick() < end && state.result().is_none() {
        let next = Tick(state.tick().0 + 1);
        let mut inputs = Vec::new();
        if next == Tick(6_898) {
            inputs.push(SeatInput {
                seat: OWN,
                action: InputAction::Press(Direction::West),
            });
            inputs.push(SeatInput {
                seat: RIVAL,
                action: InputAction::Press(Direction::North),
            });
            if place {
                inputs.push(SeatInput {
                    seat: OWN,
                    action: InputAction::PlaceBomb,
                });
            }
        }
        if next == Tick(6_922) {
            inputs.push(SeatInput {
                seat: RIVAL,
                action: InputAction::Clear,
            });
            inputs.push(SeatInput {
                seat: RIVAL,
                action: InputAction::Press(Direction::West),
            });
        }
        if next == own_stop {
            inputs.push(SeatInput {
                seat: OWN,
                action: InputAction::Clear,
            });
        }
        last = Some(state.step(&inputs).unwrap());
    }
    assert_eq!(
        state.tick(),
        end,
        "declared tape terminated the round early"
    );
    last.expect("tape advances at least one update")
}

pub(super) fn apply_three_controller(state: &mut State, movement: MovementIntent, bomb: bool) {
    for offset in 0..3 {
        if state.result().is_some() {
            return;
        }
        let next = Tick(state.tick().0 + 1);
        let mut inputs = Vec::new();
        if offset == 0 {
            inputs.push(SeatInput {
                seat: OWN,
                action: match movement {
                    MovementIntent::Direction(direction) => InputAction::Press(direction),
                    MovementIntent::Stop => InputAction::Clear,
                },
            });
            if bomb {
                inputs.push(SeatInput {
                    seat: OWN,
                    action: InputAction::PlaceBomb,
                });
            }
        }
        if next == Tick(6_898) {
            inputs.push(SeatInput {
                seat: RIVAL,
                action: InputAction::Press(Direction::North),
            });
        } else if next == Tick(6_922) {
            inputs.push(SeatInput {
                seat: RIVAL,
                action: InputAction::Clear,
            });
            inputs.push(SeatInput {
                seat: RIVAL,
                action: InputAction::Press(Direction::West),
            });
        }
        state.step(&inputs).unwrap();
    }
}
