use std::collections::BTreeSet;

use grenadiers_core::{
    cpu::{
        BombKnowledge, Observation, ObservationParts, ObservedActor, ObservedArena,
        ObservedEnvironment, ObservedRules, UnknownActorFacts, VisibleActor, WorldId,
    },
    game::{
        ActorInit, Arena, CellId, Direction, EnabledItems, EntityId, MobNavigationPolicy, Position,
        PunchActivationPolicy, SeatId, SimulationSeed, SpeedLevel, State, StormCloudConfig,
        Terrain, Tick, World,
    },
    room::RoomSettings,
};

use super::super::super::super::{
    replay_v43,
    roster_runtime::{EvaluationOperation, RosterAction, RosterRuntime},
};
use super::{
    intervention_capture::{CapturedFork, CapturedOperation},
    runtime::fixture,
};

const WIDTH: u16 = 15;
const HEIGHT: u16 = 13;

pub(super) fn observation(position: Position, speed: SpeedLevel) -> Observation {
    let mut terrain = vec![Terrain::Floor; usize::from(WIDTH) * usize::from(HEIGHT)];
    for column in 0..WIDTH {
        set_terrain(&mut terrain, CellId::new(column, 0), Terrain::Wall);
        set_terrain(&mut terrain, CellId::new(column, HEIGHT - 1), Terrain::Wall);
    }
    for row in 0..HEIGHT {
        set_terrain(&mut terrain, CellId::new(0, row), Terrain::Wall);
        set_terrain(&mut terrain, CellId::new(WIDTH - 1, row), Terrain::Wall);
    }
    rebuild(ObservationParts {
        world: WorldId {
            room_instance: 39,
            physical_round: 1,
        },
        tick: Tick(600),
        recipient: SeatId::Two,
        rules: ObservedRules {
            version: 10,
            punch_activation_policy: PunchActivationPolicy::ContactV2,
            tick_rate: 60,
            running_updates: 600,
            remaining_ticks: 9_000,
            settings: RoomSettings::DEFAULT.with_enabled_items(EnabledItems::EMPTY),
        },
        arena: ObservedArena {
            width: WIDTH,
            height: HEIGHT,
            terrain,
            blocks: Vec::new(),
        },
        actors: vec![
            actor(
                SeatId::One,
                1,
                Position::center(CellId::new(1, 1)),
                SpeedLevel::Base,
            ),
            actor(SeatId::Two, 2, position, speed),
        ],
        bombs: BombKnowledge::Visible(Vec::new()),
        flames: Vec::new(),
        oil: Vec::new(),
        pickups: Vec::new(),
    })
}

pub(super) fn rebuild(parts: ObservationParts) -> Observation {
    Observation::new_rules_v10(
        parts,
        ObservedEnvironment::new(StormCloudConfig::Disabled, None, vec![Some(0), Some(0)]),
        None,
        None,
    )
    .unwrap()
}

pub(super) fn authored_death_fork(late_reference_bomb: bool) -> CapturedFork {
    authored_death_fork_at(late_reference_bomb, 12)
}

pub(super) fn authored_death_fork_at(
    late_reference_bomb: bool,
    focal_bomb_update: u64,
) -> CapturedFork {
    authored_fork(
        if late_reference_bomb {
            ForkKind::LateDeath
        } else {
            ForkKind::Ordinary
        },
        focal_bomb_update,
    )
}

pub(super) fn authored_terminal_fork() -> CapturedFork {
    authored_fork(ForkKind::EarlyTerminal, 12)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ForkKind {
    Ordinary,
    LateDeath,
    EarlyTerminal,
}

fn authored_fork(kind: ForkKind, focal_bomb_update: u64) -> CapturedFork {
    let mut recording = replay_v43::RecordingRosterRuntime::new_for_evaluation(
        fixture::configuration(),
        fixture::settings(),
        fixture::generation_seeds(39),
        [93; 32],
        Vec::new(),
    )
    .unwrap();
    fixture::start_round(&mut recording).unwrap();
    let mut runtime = recording.runtime().clone();
    let basis = runtime.state_for_test().unwrap();
    let reference_cell = if kind == ForkKind::EarlyTerminal {
        CellId::new(4, 4)
    } else {
        CellId::new(8, 1)
    };
    let scene = authored_scene(basis, reference_cell);
    assert_eq!(scene.tick(), basis.tick(), "authored tick");
    assert_eq!(
        scene.running_updates(),
        basis.running_updates(),
        "authored updates"
    );
    assert_eq!(scene.rules(), basis.rules(), "authored rules");
    assert_eq!(
        scene.rules().room_settings(),
        Some(runtime.lifecycle().settings()),
        "authored settings"
    );
    assert_eq!(
        scene.rules().mob_navigation_policy(),
        MobNavigationPolicy::SightEscapeV7,
        "authored navigation"
    );
    assert_eq!(
        scene.round_assignment(),
        basis.round_assignment(),
        "authored assignment"
    );
    assert_eq!(
        scene.player_count(),
        basis.player_count(),
        "authored player count"
    );
    assert_eq!(
        scene.actors().len(),
        basis.actors().len(),
        "authored actors"
    );
    for (index, actor) in scene.actors().iter().enumerate() {
        assert_eq!(actor.id(), EntityId(u32::try_from(index + 1).unwrap()));
        assert_eq!(actor.seat(), SeatId::ALL[index]);
        assert!(actor.alive());
    }
    assert_eq!(
        scene.world().arena().board(),
        basis.world().arena().board(),
        "authored board"
    );
    assert!(scene.result().is_none(), "authored result");
    runtime.install_running_scene_for_test(scene).unwrap();
    runtime.enable_evaluation_trace_for_test();
    assert!(
        runtime
            .drain_evaluation_trace_for_test()
            .unwrap()
            .is_empty()
    );
    let checkpoint = runtime.clone();
    let checkpoint_state = checkpoint.state_for_test().unwrap();
    let checkpoint_update = checkpoint_state.running_updates();
    let checkpoint_tick = checkpoint_state.tick().0;
    let focal_actor = checkpoint_state.actors()[SeatId::Two.index()].id();
    let mut operations = Vec::new();

    loop {
        let update = runtime.state_for_test().unwrap().running_updates();
        if update.is_multiple_of(3) {
            operations.push(CapturedOperation::PublicationSlot {
                running_update: update,
            });
        }
        if kind == ForkKind::EarlyTerminal
            && (update == 0 || update >= 15 && update.is_multiple_of(3))
        {
            record_action(
                &mut runtime,
                &mut operations,
                SeatId::Two,
                RosterAction::Movement(Some(Direction::East)),
            );
        }
        if update == focal_bomb_update {
            record_action(
                &mut runtime,
                &mut operations,
                SeatId::Two,
                RosterAction::Bomb(1),
            );
        }
        if update == focal_bomb_update + 1 {
            record_action(
                &mut runtime,
                &mut operations,
                SeatId::Two,
                RosterAction::Movement(Some(Direction::West)),
            );
            record_action(
                &mut runtime,
                &mut operations,
                SeatId::Two,
                RosterAction::Bomb(2),
            );
            runtime.stop_seat_inputs(SeatId::Two);
            drain_into(&mut runtime, &mut operations);
        }
        if kind == ForkKind::LateDeath && update == 120 {
            record_action(
                &mut runtime,
                &mut operations,
                SeatId::One,
                RosterAction::Bomb(1),
            );
        }
        if kind == ForkKind::EarlyTerminal && update == 193 {
            record_action(
                &mut runtime,
                &mut operations,
                SeatId::One,
                RosterAction::Movement(Some(Direction::South)),
            );
        }
        if kind == ForkKind::EarlyTerminal && update == 213 {
            record_action(
                &mut runtime,
                &mut operations,
                SeatId::One,
                RosterAction::Movement(Some(Direction::East)),
            );
        }
        if kind == ForkKind::EarlyTerminal && update == 353 {
            record_action(
                &mut runtime,
                &mut operations,
                SeatId::One,
                RosterAction::Bomb(1),
            );
        }
        let tick = runtime.lifecycle().tick();
        runtime.settle_boundary([None; 4]).unwrap();
        drain_into(&mut runtime, &mut operations);
        if update == focal_bomb_update + 1 {
            assert_eq!(runtime.state_for_test().unwrap().world().bombs().len(), 1);
        }
        assert!(operations.last().is_some_and(|operation| {
            matches!(
                operation,
                CapturedOperation::Ordinary(EvaluationOperation::Settle {
                    tick: actual,
                    ..
                }) if *actual == tick
            )
        }));
        if !runtime.state_for_test().unwrap().actors()[SeatId::Two.index()].alive() {
            break;
        }
    }
    let death_update = runtime.state_for_test().unwrap().running_updates();
    let death_tick = runtime.state_for_test().unwrap().tick().0;
    CapturedFork {
        runtime: checkpoint,
        observation: observation(Position::center(CellId::new(5, 5)), SpeedLevel::Base),
        operations,
        expected: runtime.replay_inspection(),
        focal_seat: SeatId::Two,
        reference_seat: SeatId::One,
        focal_actor,
        checkpoint_update,
        checkpoint_tick,
        death_update,
        death_tick,
    }
}

fn authored_scene(basis: &State, reference_cell: CellId) -> State {
    let terrain = std::array::from_fn(|index| {
        let column = index % 15;
        let row = index / 15;
        if column == 0 || column == 14 || row == 0 || row == 12 {
            Terrain::Wall
        } else {
            Terrain::Floor
        }
    });
    let arena = Arena::new(
        terrain,
        BTreeSet::new(),
        [CellId::new(1, 1), CellId::new(13, 11)],
    )
    .unwrap();
    let settings = fixture::settings();
    State::new_at_tick_with_assignment_and_seed(
        *basis.rules(),
        World::new(arena),
        [
            ActorInit {
                id: EntityId(1),
                seat: SeatId::One,
                position: Position::center(reference_cell),
                heading: Direction::West,
                speed: settings.starting_speed(),
            },
            ActorInit {
                id: EntityId(2),
                seat: SeatId::Two,
                position: Position::center(CellId::new(5, 5)),
                heading: Direction::East,
                speed: settings.starting_speed(),
            },
        ],
        basis.tick(),
        basis.round_assignment(),
        SimulationSeed::new([93; 32]),
    )
    .unwrap()
}

fn record_action(
    runtime: &mut RosterRuntime,
    operations: &mut Vec<CapturedOperation>,
    seat: SeatId,
    action: RosterAction,
) {
    let epoch = runtime.lifecycle().round_attempt();
    runtime.action(seat, epoch, action).unwrap();
    drain_into(runtime, operations);
}

fn drain_into(runtime: &mut RosterRuntime, operations: &mut Vec<CapturedOperation>) {
    operations.extend(
        runtime
            .drain_evaluation_trace_for_test()
            .unwrap()
            .into_iter()
            .map(CapturedOperation::Ordinary),
    );
}

fn actor(seat: SeatId, id: u32, position: Position, speed: SpeedLevel) -> ObservedActor {
    ObservedActor::Visible(VisibleActor {
        id: EntityId(id),
        seat,
        position,
        heading: Direction::North,
        speed,
        alive: true,
        bomb_capacity: 1,
        bomb_range: 2,
        live_bomb_count: 0,
        equipment: None,
        weapon: None,
        effects: Vec::new(),
        damage_grace_remaining_ticks: 0,
        voluntary_actions_frozen: false,
        last_teleport_tick: None,
        unknown: UnknownActorFacts::ALL,
    })
}

fn set_terrain(terrain: &mut [Terrain], cell: CellId, value: Terrain) {
    terrain[usize::from(cell.row) * usize::from(WIDTH) + usize::from(cell.column)] = value;
}
