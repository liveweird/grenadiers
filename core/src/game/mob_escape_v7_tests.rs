use super::*;
use crate::game::arena::{ARENA_CELL_COUNT, ARENA_HEIGHT, ARENA_WIDTH};
use crate::game::{EnabledItems, RoundAssignment, SimulationSeed, Terrain};
use crate::room::SpikePitConfig;

fn sight_chase_state(origin: CellId, player: CellId) -> State {
    let arena = open_lair_arena();
    let actors =
        [(SeatId::One, player), (SeatId::Two, CellId::new(11, 9))].map(|(seat, cell)| ActorInit {
            id: EntityId(10 + seat.index() as u32),
            seat,
            position: Position::center(cell),
            heading: Direction::East,
            speed: SpeedLevel::Base,
        });
    let rules = RulesConfig::environment_v10_with_mob_navigation(
        RoomSettings::DEFAULT.with_enabled_items(EnabledItems::ALL),
        StormCloudConfig::Disabled,
        RespawnLairConfig::Enabled(RespawnLairSettings::new(60).unwrap()),
        SpikePitConfig::Disabled,
        MobNavigationPolicy::SightEscapeV7,
    );
    let mut state = State::new_at_tick_with_assignment_and_seed(
        rules,
        World::new(arena),
        actors,
        Tick(0),
        RoundAssignment::first(),
        SimulationSeed::new([7; 32]),
    )
    .unwrap();
    state.insert_test_mob(MOB_ID, Position::center(origin), Direction::South);
    state
}

fn open_lair_arena() -> Arena {
    let mut terrain = [Terrain::Floor; ARENA_CELL_COUNT];
    for row in 0..ARENA_HEIGHT {
        for column in 0..ARENA_WIDTH {
            if column == 0 || row == 0 || column == ARENA_WIDTH - 1 || row == ARENA_HEIGHT - 1 {
                terrain[usize::from(row * ARENA_WIDTH + column)] = Terrain::Wall;
            }
        }
    }
    for cell in [CellId::new(6, 6), CellId::new(8, 6)] {
        terrain[usize::from(cell.row * ARENA_WIDTH + cell.column)] = Terrain::Wall;
    }
    Arena::new(
        terrain,
        BTreeSet::new(),
        crate::game::fixtures::classic_spawns(),
    )
    .unwrap()
}

#[test]
fn sight_chase_retreat_reaches_a_center_and_survives_the_new_blast() {
    let origin_cell = CellId::new(5, 5);
    for (player, chase_ticks) in [
        CellId::new(5, 3),
        CellId::new(7, 5),
        CellId::new(5, 7),
        CellId::new(3, 5),
    ]
    .into_iter()
    .flat_map(|player| [5, 10, 15, 25, 35, 39].map(|ticks| (player, ticks)))
    {
        let mut game = sight_chase_state(origin_cell, player);
        let origin = Position::center(origin_cell);
        for _ in 0..chase_ticks {
            game.step(&[]).unwrap();
        }
        let approaching = game.mobs()[0].position;
        assert!(manhattan(approaching, origin) > 0);

        let deadline = Tick(game.tick().0 + 100);
        game.insert_test_bomb(
            BOMB_ID,
            player,
            EntityId(10),
            2,
            game.tick(),
            BombTrigger::Timed {
                detonates_at: deadline,
            },
        )
        .unwrap();
        game.step(&[]).unwrap();
        let first_retreat = game.mobs()[0].position;
        assert!(manhattan(first_retreat, origin) < manhattan(approaching, origin));

        game.step(&[]).unwrap();
        assert!(manhattan(game.mobs()[0].position, origin) < manhattan(first_retreat, origin));

        for _ in game.tick().0..deadline.0 {
            game.step(&[]).unwrap();
        }
        assert_eq!(
            game.mobs().len(),
            1,
            "player {player:?}, chase {chase_ticks}"
        );
    }
}

#[test]
fn sight_chase_retreat_reaches_a_center_with_unknown_bomb_timing() {
    let origin_cell = CellId::new(5, 5);
    let player = CellId::new(7, 5);
    for trigger in [BombTrigger::Remote, BombTrigger::Contact] {
        let mut game = sight_chase_state(origin_cell, player);
        let origin = Position::center(origin_cell);
        for _ in 0..10 {
            game.step(&[]).unwrap();
        }
        let approaching = game.mobs()[0].position;
        game.insert_test_bomb(BOMB_ID, player, EntityId(10), 2, game.tick(), trigger)
            .unwrap();

        game.step(&[]).unwrap();
        let first_retreat = game.mobs()[0].position;
        game.step(&[]).unwrap();

        assert!(manhattan(first_retreat, origin) < manhattan(approaching, origin));
        assert!(manhattan(game.mobs()[0].position, origin) < manhattan(first_retreat, origin));
    }
}

#[test]
fn sight_chase_chooses_the_center_with_a_feasible_complete_escape() {
    let origin_cell = CellId::new(5, 5);
    let mut game = sight_chase_state(origin_cell, CellId::new(7, 5));
    for _ in 0..10 {
        game.step(&[]).unwrap();
    }
    let origin_deadline = Tick(game.tick().0 + 30);
    let destination_deadline = Tick(game.tick().0 + 100);
    game.insert_test_bomb(
        BOMB_ID,
        CellId::new(5, 3),
        EntityId(10),
        2,
        game.tick(),
        BombTrigger::Timed {
            detonates_at: origin_deadline,
        },
    )
    .unwrap();
    game.insert_test_bomb(
        EntityId(92),
        CellId::new(8, 5),
        EntityId(11),
        2,
        game.tick(),
        BombTrigger::Timed {
            detonates_at: destination_deadline,
        },
    )
    .unwrap();

    game.step(&[]).unwrap();
    let first_retreat = game.mobs()[0].position;
    game.step(&[]).unwrap();

    assert!(game.mobs()[0].position.x > first_retreat.x);
    for _ in game.tick().0..destination_deadline.0 {
        game.step(&[]).unwrap();
    }
    assert_eq!(game.mobs().len(), 1);
}

fn manhattan(left: Position, right: Position) -> u64 {
    i64::from(left.x).abs_diff(i64::from(right.x)) + i64::from(left.y).abs_diff(i64::from(right.y))
}
