use std::collections::{BTreeMap, BTreeSet};

use grenadiers_core::{
    cpu::{
        BombKnowledge, ManualIntent, MovementIntent, Observation, ObservationParts, ObservedActor,
        ObservedArena, ObservedBomb, ObservedBombTrigger, ObservedEnvironment, ObservedFlame,
        ObservedPickup, ObservedRules, UnknownActorFacts, UnknownBombFacts, VisibleActor, WorldId,
    },
    game::{
        ActorInit, Arena, BombTrigger, CellId, Direction, EnabledItems, EntityId, InputAction,
        Position, RulesConfig, SeatId, SeatInput, SimulationSeed, SpeedLevel, State, StepEventKind,
        StormCloudConfig, Terrain, Tick, World,
        arena::{ARENA_CELL_COUNT, ARENA_HEIGHT, ARENA_WIDTH},
    },
    room::{RespawnLairConfig, RoomSettings, SpikePitConfig},
};

use super::super::{AcceptedHistory, ChallengerController, ControllerDecision, ControllerRefusal};
use super::ReactiveController;

const OWN: SeatId = SeatId::One;
const RIVAL: SeatId = SeatId::Two;
const WORLD_ID: WorldId = WorldId {
    room_instance: 510,
    physical_round: 1,
};

#[test]
fn off_center_upgraded_actor_plants_demolishes_and_survives_an_early_chain() {
    let settings = RoomSettings::DEFAULT.with_enabled_items(EnabledItems::EMPTY);
    let mut state = fixture(settings, Direction::West, None);
    state
        .step(&[
            SeatInput {
                seat: RIVAL,
                action: InputAction::Press(Direction::South),
            },
            SeatInput {
                seat: RIVAL,
                action: InputAction::PlaceBomb,
            },
        ])
        .unwrap();
    while state.tick() < Tick(100) {
        let inputs = (state.tick() == Tick(60)).then_some(SeatInput {
            seat: RIVAL,
            action: InputAction::Clear,
        });
        state.step(inputs.as_slice()).unwrap();
    }

    let mut controller = ReactiveController::new(OWN);
    let mut accepted = AcceptedHistory::new(OWN);
    let mut own_bomb = None;
    let mut detonated_at = None;
    while state.tick() < Tick(213) && state.result().is_none() {
        let observed = observe(&state, settings);
        let proposal = match controller.decide(&observed, &accepted) {
            ControllerDecision::Proposal(proposal) => Some(proposal),
            ControllerDecision::Refusal(ControllerRefusal::Strategic) => None,
            refusal => panic!(
                "reactive route remains bounded at {:?}: {refusal:?}",
                state.tick()
            ),
        };
        let execution = Tick(state.tick().0 + 1);
        let bomb = proposal
            .as_ref()
            .is_some_and(|proposal| proposal.intent.manual == Some(ManualIntent::Bomb));
        let mut first = proposal
            .as_ref()
            .map(|proposal| SeatInput {
                seat: OWN,
                action: match proposal.intent.movement {
                    MovementIntent::Direction(direction) => InputAction::Press(direction),
                    MovementIntent::Stop => InputAction::Clear,
                },
            })
            .into_iter()
            .collect::<Vec<_>>();
        if proposal.is_none() {
            first.push(SeatInput {
                seat: OWN,
                action: InputAction::Clear,
            });
        }
        if bomb {
            first.push(SeatInput {
                seat: OWN,
                action: InputAction::PlaceBomb,
            });
        }
        for offset in 0..3 {
            let report = state.step(if offset == 0 { &first } else { &[] }).unwrap();
            for event in report.events {
                match event.kind {
                    StepEventKind::BombPlaced(placed) if placed.owner == EntityId(1) => {
                        own_bomb = Some(placed.id);
                    }
                    StepEventKind::BombDetonated(detonated) if Some(detonated.id) == own_bomb => {
                        detonated_at = Some(report.tick);
                    }
                    _ => {}
                }
            }
            if state.result().is_some() {
                break;
            }
        }
        if let Some(proposal) = proposal {
            accepted.record_admission(execution, Some(proposal.intent.movement), bomb);
        } else {
            accepted.record_admission(execution, Some(MovementIntent::Stop), false);
        }
    }

    assert!(
        own_bomb.is_some(),
        "pressure policy physically places its bomb"
    );
    assert_eq!(
        detonated_at,
        Some(Tick(181)),
        "foreign timer chains the newer own bomb"
    );
    assert_eq!(
        state.tick(),
        Tick(214),
        "three-update cadence crosses flame expiry"
    );
    assert!(state.actors()[OWN.index()].alive());
    assert!(state.world().hazards().is_empty());
    assert!(!state.world().arena().blocks().contains(&CellId::new(6, 5)));
    assert!(controller.work_spent() > 0);
}

#[test]
fn hidden_pending_input_twins_with_the_same_public_view_decide_identically() {
    let settings = RoomSettings::DEFAULT.with_enabled_items(EnabledItems::EMPTY);
    let boundary = Some(Position::center(CellId::new(5, 5)).x + 192);
    let mut held = fixture(settings, Direction::East, boundary);
    let mut cleared = fixture(settings, Direction::East, boundary);
    held.step(&[SeatInput {
        seat: OWN,
        action: InputAction::Press(Direction::East),
    }])
    .unwrap();
    cleared
        .step(&[SeatInput {
            seat: OWN,
            action: InputAction::Clear,
        }])
        .unwrap();

    let held_view = observe(&held, settings);
    let cleared_view = observe(&cleared, settings);
    assert_eq!(held_view.parts(), cleared_view.parts());
    let accepted = AcceptedHistory::new(OWN);
    assert_eq!(
        ReactiveController::new(OWN).decide(&held_view, &accepted),
        ReactiveController::new(OWN).decide(&cleared_view, &accepted)
    );
}

fn fixture(settings: RoomSettings, own_heading: Direction, own_x: Option<i32>) -> State {
    let mut terrain = [Terrain::Floor; ARENA_CELL_COUNT];
    for column in 0..ARENA_WIDTH {
        terrain[usize::from(column)] = Terrain::Wall;
        terrain[usize::from(ARENA_HEIGHT - 1) * usize::from(ARENA_WIDTH) + usize::from(column)] =
            Terrain::Wall;
    }
    for row in 0..ARENA_HEIGHT {
        terrain[usize::from(row) * usize::from(ARENA_WIDTH)] = Terrain::Wall;
        terrain[usize::from(row) * usize::from(ARENA_WIDTH) + usize::from(ARENA_WIDTH - 1)] =
            Terrain::Wall;
    }
    let arena = Arena::new(
        terrain,
        BTreeSet::from([CellId::new(6, 5)]),
        vec![CellId::new(1, 1), CellId::new(13, 11)],
    )
    .unwrap();
    let actors = [
        ActorInit {
            id: EntityId(1),
            seat: OWN,
            position: Position {
                x: own_x.unwrap_or_else(|| Position::center(CellId::new(5, 5)).x),
                y: Position::center(CellId::new(5, 5)).y + 180,
            },
            heading: own_heading,
            speed: SpeedLevel::One,
        },
        ActorInit {
            id: EntityId(2),
            seat: RIVAL,
            position: Position::center(CellId::new(5, 7)),
            heading: Direction::South,
            speed: SpeedLevel::Base,
        },
    ];
    State::new_at_tick_with_assignment_and_seed(
        RulesConfig::environment_v10(
            settings,
            StormCloudConfig::Disabled,
            RespawnLairConfig::Disabled,
            SpikePitConfig::Disabled,
        ),
        World::with_pickups(arena, BTreeMap::new(), BTreeMap::new(), BTreeMap::new()).unwrap(),
        actors,
        Tick(0),
        grenadiers_core::game::RoundAssignment::first(),
        SimulationSeed::new([51; 32]),
    )
    .unwrap()
}

fn observe(state: &State, settings: RoomSettings) -> Observation {
    let view = state.public_view();
    let actors = view
        .actors
        .iter()
        .map(|actor| {
            ObservedActor::Visible(VisibleActor {
                id: actor.id,
                seat: actor.seat,
                position: actor.position,
                heading: actor.heading,
                speed: actor.speed,
                alive: actor.alive,
                bomb_capacity: actor.bomb_capacity,
                bomb_range: actor.bomb_range,
                live_bomb_count: actor.live_bomb_count as u16,
                equipment: None,
                weapon: None,
                effects: Vec::new(),
                damage_grace_remaining_ticks: 0,
                voluntary_actions_frozen: false,
                last_teleport_tick: None,
                unknown: UnknownActorFacts::ALL,
            })
        })
        .collect::<Vec<_>>();
    let bombs = view
        .bombs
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
            blast: bomb.blast,
            unknown: UnknownBombFacts::ALL,
        })
        .collect();
    let parts = ObservationParts {
        world: WORLD_ID,
        tick: view.tick,
        recipient: OWN,
        rules: ObservedRules {
            version: 10,
            punch_activation_policy: grenadiers_core::game::PunchActivationPolicy::ContactV2,
            tick_rate: 60,
            running_updates: u16::try_from(view.running_updates).unwrap(),
            remaining_ticks: u16::try_from(view.remaining_ticks).unwrap(),
            settings,
        },
        arena: ObservedArena {
            width: view.arena.width,
            height: view.arena.height,
            terrain: view.arena.terrain,
            blocks: view.arena.blocks,
        },
        actors,
        bombs: BombKnowledge::Visible(bombs),
        flames: view
            .flames
            .into_iter()
            .map(|flame| ObservedFlame {
                cell: flame.cell,
                remaining_ticks: u16::try_from(flame.expires_at.0 - view.tick.0).unwrap(),
            })
            .collect(),
        oil: Vec::new(),
        pickups: view
            .pickups
            .into_iter()
            .map(|pickup| ObservedPickup {
                cell: pickup.cell,
                kind: pickup.kind,
            })
            .collect(),
    };
    Observation::new_rules_v10(
        parts,
        ObservedEnvironment::new(StormCloudConfig::Disabled, None, vec![Some(0), Some(0)]),
        None,
        None,
    )
    .unwrap()
}
