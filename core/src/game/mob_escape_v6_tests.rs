use super::*;
use crate::game::{EnabledItems, RoundAssignment, SimulationSeed, Terrain};
use crate::room::SpikePitConfig;

fn uncertain_state(trigger: BombTrigger) -> State {
    let arena = corridor_arena(BTreeSet::from([CellId::new(2, 3), CellId::new(4, 3)]));
    state_in_arena(MobNavigationPolicy::SightEscapeV6, arena, trigger)
}

fn state_in_arena(policy: MobNavigationPolicy, arena: Arena, trigger: BombTrigger) -> State {
    let actors = SeatId::DUEL.map(|seat| ActorInit {
        id: EntityId(10 + seat.index() as u32),
        seat,
        position: Position::center(arena.spawns()[seat.index()]),
        heading: Direction::East,
        speed: SpeedLevel::Base,
    });
    let settings = RoomSettings::DEFAULT.with_enabled_items(EnabledItems::ALL);
    let rules = RulesConfig::environment_v10_with_mob_navigation(
        settings,
        StormCloudConfig::Disabled,
        RespawnLairConfig::Enabled(RespawnLairSettings::new(60).unwrap()),
        SpikePitConfig::Disabled,
        policy,
    );
    let mut state = State::new_at_tick_with_assignment_and_seed(
        rules,
        World::new(arena),
        actors,
        Tick(0),
        RoundAssignment::first(),
        SimulationSeed::new([6; 32]),
    )
    .unwrap();
    state.insert_test_mob(MOB_ID, Position::center(START), Direction::South);
    state
        .insert_test_bomb(
            BOMB_ID,
            CellId::new(3, 5),
            EntityId(10),
            3,
            Tick(0),
            trigger,
        )
        .unwrap();
    state
}

#[test]
fn keeps_its_timed_commitment_across_unchanged_hazardous_transit_cells() {
    let mut game = state(MobNavigationPolicy::SightEscapeV6, 73);

    for _ in 0..73 {
        game.step(&[]).unwrap();
    }

    assert_eq!(game.mobs().len(), 1);
    assert_eq!(game.mobs()[0].position.cell(), Some(CellId::new(3, 1)));
}

#[test]
fn retreats_when_a_new_short_deadline_makes_the_committed_destination_unsafe() {
    for policy in [
        MobNavigationPolicy::SightEscapeV6,
        MobNavigationPolicy::SightEscapeV7,
    ] {
        let mut game = state_in_arena(
            policy,
            corridor_arena(BTreeSet::new()),
            BombTrigger::Timed {
                detonates_at: Tick(200),
            },
        );
        let origin = Position::center(START);

        game.step(&[]).unwrap();
        assert!(game.mobs()[0].position.x > origin.x);
        game.insert_test_bomb(
            EntityId(92),
            CellId::new(6, 3),
            EntityId(11),
            2,
            Tick(1),
            BombTrigger::Timed {
                detonates_at: Tick(50),
            },
        )
        .unwrap();
        game.insert_test_bomb(
            EntityId(93),
            CellId::new(3, 1),
            EntityId(10),
            2,
            Tick(1),
            BombTrigger::Timed {
                detonates_at: Tick(49),
            },
        )
        .unwrap();

        game.step(&[]).unwrap();
        assert_eq!(game.mobs()[0].position, origin);
        assert_eq!(game.mobs()[0].heading, Direction::West);
        for _ in 2..50 {
            game.step(&[]).unwrap();
        }
        assert_eq!(game.mobs().len(), 1);
    }
}

#[test]
fn moves_toward_refuge_when_a_remote_bomb_prevents_timing() {
    assert_uncertain_bomb_starts_escape(BombTrigger::Remote);
}

#[test]
fn moves_toward_refuge_when_a_contact_bomb_prevents_timing() {
    assert_uncertain_bomb_starts_escape(BombTrigger::Contact);
}

fn assert_uncertain_bomb_starts_escape(trigger: BombTrigger) {
    let mut game = uncertain_state(trigger);
    let origin = Position::center(START);

    game.step(&[]).unwrap();
    let first = game.mobs()[0].position;
    game.step(&[]).unwrap();

    assert!(first.y < origin.y);
    assert!(game.mobs()[0].position.y < first.y);
}

#[test]
fn uses_best_effort_when_an_unrelated_remote_hides_a_timed_fuse() {
    let mut game = uncertain_state(BombTrigger::Timed {
        detonates_at: Tick(100),
    });
    game.insert_test_bomb(
        EntityId(92),
        CellId::new(7, 5),
        EntityId(11),
        0,
        Tick(0),
        BombTrigger::Remote,
    )
    .unwrap();

    for _ in 0..100 {
        game.step(&[]).unwrap();
    }

    assert_eq!(game.mobs().len(), 1);
}

#[test]
fn reserved_search_work_survives_projection_exhaustion() {
    let mut game = uncertain_state(BombTrigger::Timed {
        detonates_at: Tick(100),
    });
    let occupied = BTreeSet::from([
        START,
        CellId::new(3, 1),
        CellId::new(3, 2),
        CellId::new(3, 4),
        CellId::new(3, 5),
    ]);
    let extra_cells = (1..game.world().arena().height() - 1)
        .flat_map(|row| {
            (1..game.world().arena().width() - 1).map(move |column| CellId::new(column, row))
        })
        .filter(|cell| game.world().arena().terrain(*cell) == Some(Terrain::Floor))
        .filter(|cell| !game.world().arena().blocks().contains(cell))
        .filter(|cell| !occupied.contains(cell))
        .take(64)
        .collect::<Vec<_>>();
    assert_eq!(extra_cells.len(), 64);
    for (offset, cell) in extra_cells.into_iter().enumerate() {
        game.insert_test_bomb(
            EntityId(100 + offset as u32),
            cell,
            EntityId(11),
            0,
            Tick(0),
            BombTrigger::Timed {
                detonates_at: Tick(1_000),
            },
        )
        .unwrap();
    }
    let mut exhausted = WorkBudget::new();
    assert!(TimedMobHazards::build(game.world(), Tick(1), &mut exhausted).is_none());

    game.step(&[]).unwrap();

    assert!(game.mobs()[0].position.y < Position::center(START).y);
}
