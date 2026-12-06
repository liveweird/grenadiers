use crate::cpu::{
    BombKnowledge, MemoryKey, MovementIntent, ObservedActor, ObservedBomb, ObservedBombTrigger,
    ObservedFlame, WorkBudget,
};
use crate::game::{
    ActorInit, Arena, BlastKind, BombTrigger, CellId, Direction, EntityId, InputAction, Position,
    SeatId, SeatInput, State, Terrain, Tick, World,
};

use super::tests::{observation, rebuild};
use super::{History, OwnAdmission, decide};

#[test]
fn map43_foreign_bomb_escape_rejects_body_blocked_progress_and_survives() {
    let mut state = fixture(
        Tick(3_759),
        [
            actor(
                1,
                SeatId::One,
                Position { x: 8_191, y: 9_728 },
                Direction::East,
                crate::game::SpeedLevel::Base,
            ),
            actor(
                2,
                SeatId::Two,
                Position { x: 8_984, y: 9_728 },
                Direction::East,
                crate::game::SpeedLevel::One,
            ),
        ],
        SeatId::One,
        CellId::new(7, 8),
        4,
        false,
        Tick(3_841),
    );
    let observed = observe(&state, SeatId::One);
    let decision = decide(
        &observed,
        &stopped_history(&observed),
        Tick(3_760),
        &mut WorkBudget::new(65_536),
    );
    assert!(
        decision.continuation.is_some(),
        "foreign-bomb escape must persist across the next held-3 observation"
    );
    let first = decision
        .proposal
        .expect("the foreign bomb has a public escape route");
    assert_ne!(
        first.intent.movement,
        MovementIntent::Direction(Direction::East),
        "the stationary-rival hypothesis must reject phantom eastward progress"
    );

    run_closed_loop(&mut state, SeatId::One, SeatId::Two, Tick(3_875));
    assert!(state.actors()[SeatId::One.index()].alive());
}

#[test]
fn rotated_map43_foreign_bomb_escape_stays_committed_past_late_fuse() {
    let mut state = fixture(
        Tick(3_720),
        [
            actor(
                1,
                SeatId::One,
                Position { x: 2_635, y: 1_536 },
                Direction::East,
                crate::game::SpeedLevel::One,
            ),
            actor(
                2,
                SeatId::Two,
                Position {
                    x: 11_663,
                    y: 2_560,
                },
                Direction::West,
                crate::game::SpeedLevel::Base,
            ),
        ],
        SeatId::Two,
        CellId::new(7, 1),
        4,
        false,
        Tick(3_751),
    );

    let observed = observe(&state, SeatId::Two);
    let decision = decide(
        &observed,
        &stopped_history(&observed),
        Tick(3_721),
        &mut WorkBudget::new(65_536),
    );
    assert!(decision.continuation.is_some());

    run_closed_loop(&mut state, SeatId::Two, SeatId::One, Tick(3_785));
    assert!(state.actors()[SeatId::Two.index()].alive());
}

pub(super) fn run_closed_loop(state: &mut State, own: SeatId, rival: SeatId, end: Tick) {
    let observed = observe(state, own);
    let mut history = stopped_history(&observed);
    run_closed_loop_with_history(state, own, rival, end, &mut history);
}

pub(super) fn run_closed_loop_with_history(
    state: &mut State,
    own: SeatId,
    rival: SeatId,
    end: Tick,
    history: &mut History,
) {
    let mut observed = observe(state, own);
    while state.tick() < end && state.actors()[own.index()].alive() {
        let execution_tick = Tick(state.tick().0 + 1);
        let decision = decide(
            &observed,
            history,
            execution_tick,
            &mut WorkBudget::new(65_536),
        );
        history.remember_decision(&decision);
        let proposal = decision.proposal.ok();
        let movement = proposal.map_or(MovementIntent::Stop, |proposal| proposal.intent.movement);
        let plant = proposal
            .is_some_and(|proposal| proposal.intent.manual == Some(crate::cpu::ManualIntent::Bomb));
        history
            .admitted(OwnAdmission {
                key: history.key(),
                execution_tick,
                movement: Some(movement),
                bomb_accepted: plant,
            })
            .unwrap();
        apply_three(state, own, rival, movement, plant);
        if plant {
            let owner = state.actors()[own.index()].id();
            assert!(
                state
                    .world()
                    .bombs()
                    .values()
                    .any(|bomb| { bomb.owner() == owner && bomb.placed_at() == execution_tick }),
                "the modeled plant must physically appear"
            );
        }
        observed = observe(state, own);
        history
            .observe(&observed, &mut WorkBudget::new(1_000))
            .unwrap();
    }
}

pub(super) fn apply_three(
    state: &mut State,
    own: SeatId,
    rival: SeatId,
    movement: MovementIntent,
    plant: bool,
) {
    for offset in 0..3 {
        let mut inputs = vec![SeatInput {
            seat: rival,
            action: InputAction::Clear,
        }];
        if offset == 0 {
            inputs.push(SeatInput {
                seat: own,
                action: match movement {
                    MovementIntent::Direction(direction) => InputAction::Press(direction),
                    MovementIntent::Stop => InputAction::Clear,
                },
            });
            // CPU movement replaces held keys. Press first, then release the others:
            // Clear would also reset motion, unlike InputMailbox::movement.
            if let MovementIntent::Direction(direction) = movement {
                for previous in [
                    Direction::North,
                    Direction::East,
                    Direction::South,
                    Direction::West,
                ] {
                    if previous != direction {
                        inputs.push(SeatInput {
                            seat: own,
                            action: InputAction::Release(previous),
                        });
                    }
                }
            }
            if plant {
                inputs.push(SeatInput {
                    seat: own,
                    action: InputAction::PlaceBomb,
                });
            }
        }
        state.step(&inputs).unwrap();
    }
}

pub(super) fn stopped_history(observed: &crate::cpu::Observation) -> History {
    let key = MemoryKey {
        world: observed.parts().world,
        cpu_seat: observed.parts().recipient,
    };
    let mut history = History::new(key);
    history
        .admitted(OwnAdmission {
            key,
            execution_tick: Tick(observed.parts().tick.0 - 1),
            movement: Some(MovementIntent::Stop),
            bomb_accepted: false,
        })
        .unwrap();
    history
        .observe(observed, &mut WorkBudget::new(1_000))
        .unwrap();
    history
}

pub(super) fn fixture(
    tick: Tick,
    actors: [ActorInit; 2],
    recipient: SeatId,
    bomb_cell: CellId,
    bomb_range: u16,
    pillars: bool,
    detonates_at: Tick,
) -> State {
    let template = observation(tick.0);
    let mut terrain: [Terrain; crate::game::arena::ARENA_CELL_COUNT] =
        template.parts().arena.terrain.clone().try_into().unwrap();
    if pillars {
        for row in (2..crate::game::arena::ARENA_HEIGHT - 1).step_by(2) {
            for column in (2..crate::game::arena::ARENA_WIDTH - 1).step_by(2) {
                terrain[usize::from(row) * usize::from(crate::game::arena::ARENA_WIDTH)
                    + usize::from(column)] = Terrain::Wall;
            }
        }
    }
    let blocks = if recipient == SeatId::One {
        [CellId::new(6, 7), CellId::new(7, 7), CellId::new(8, 7)]
            .into_iter()
            .collect()
    } else {
        [CellId::new(10, 3), CellId::new(12, 3)]
            .into_iter()
            .collect()
    };
    let arena = Arena::new(terrain, blocks, [CellId::new(1, 1), CellId::new(13, 11)]).unwrap();
    let mut state = State::new_at_tick(
        super::model_differential_tests::rules(&template),
        World::new(arena),
        actors,
        tick,
    )
    .unwrap();
    let owner = state
        .actors()
        .iter()
        .find(|actor| actor.seat() != recipient)
        .unwrap()
        .id();
    state
        .insert_test_bomb(
            EntityId(99),
            bomb_cell,
            owner,
            bomb_range,
            Tick(detonates_at.0 - 180),
            BombTrigger::Timed { detonates_at },
        )
        .unwrap();
    state
}

pub(super) fn actor(
    id: u32,
    seat: SeatId,
    position: Position,
    heading: Direction,
    speed: crate::game::SpeedLevel,
) -> ActorInit {
    ActorInit {
        id: EntityId(id),
        seat,
        position,
        heading,
        speed,
    }
}

pub(super) fn observe(state: &State, recipient: SeatId) -> crate::cpu::Observation {
    let view = state.public_view();
    let mut parts = observation(view.tick.0).into_parts();
    parts.recipient = recipient;
    parts.tick = view.tick;
    parts.rules.running_updates = u16::try_from(view.running_updates).unwrap();
    parts.rules.remaining_ticks = u16::try_from(view.remaining_ticks).unwrap();
    parts.arena.blocks = view.arena.blocks;
    parts.arena.terrain = view.arena.terrain;
    let prototypes = parts.actors.clone();
    parts.actors = view
        .actors
        .iter()
        .map(|current| {
            let ObservedActor::Visible(mut actor) = prototypes
                .iter()
                .find(|actor| actor.seat() == current.seat)
                .cloned()
                .unwrap()
            else {
                unreachable!()
            };
            actor.id = current.id;
            actor.position = current.position;
            actor.heading = current.heading;
            actor.speed = current.speed;
            actor.alive = current.alive;
            actor.bomb_capacity = current.bomb_capacity;
            actor.bomb_range = current.bomb_range;
            actor.live_bomb_count = u16::try_from(current.live_bomb_count).unwrap();
            ObservedActor::Visible(actor)
        })
        .collect();
    parts.bombs = BombKnowledge::Visible(
        view.bombs
            .iter()
            .map(|bomb| ObservedBomb {
                id: bomb.id,
                placed_at: bomb.placed_at,
                cell: bomb.cell,
                owner: bomb.owner,
                range: bomb.range,
                trigger: match bomb.trigger {
                    BombTrigger::Timed { detonates_at } => ObservedBombTrigger::Timed {
                        remaining_ticks: u16::try_from(detonates_at.0 - view.tick.0).unwrap(),
                        paused: false,
                    },
                    BombTrigger::Remote => ObservedBombTrigger::Remote,
                    BombTrigger::Contact => ObservedBombTrigger::Contact,
                },
                blast: BlastKind::Standard,
                unknown: crate::cpu::UnknownBombFacts::ALL,
            })
            .collect(),
    );
    parts.flames = view
        .flames
        .iter()
        .map(|flame| ObservedFlame {
            cell: flame.cell,
            remaining_ticks: u16::try_from(flame.expires_at.0.saturating_sub(view.tick.0)).unwrap(),
        })
        .collect();
    parts.pickups = view
        .pickups
        .iter()
        .map(|pickup| crate::cpu::ObservedPickup {
            cell: pickup.cell,
            kind: pickup.kind,
        })
        .collect();
    rebuild(parts)
}
