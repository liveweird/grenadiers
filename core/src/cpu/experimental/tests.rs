use crate::cpu::{
    BombKnowledge, MemoryKey, MovementIntent, Observation, ObservationParts, ObservedActor,
    ObservedArena, ObservedEnvironment, ObservedRules, UnknownActorFacts, VisibleActor, WorkBudget,
    WorldId,
};
use crate::game::arena::{ARENA_CELL_COUNT, ARENA_HEIGHT, ARENA_WIDTH};
use crate::game::{
    Direction, EnabledItems, EntityId, Position, PunchActivationPolicy, SeatId, SpeedLevel,
    StormCloudConfig, Terrain, Tick,
};
use crate::room::RoomSettings;

use super::*;

fn key() -> MemoryKey {
    MemoryKey {
        world: WorldId {
            room_instance: 17,
            physical_round: 4,
        },
        cpu_seat: SeatId::Two,
    }
}

pub(super) fn observation(tick: u64) -> Observation {
    let mut terrain = vec![Terrain::Floor; ARENA_CELL_COUNT];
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
    let actor = |id, seat, cell, heading| {
        ObservedActor::Visible(VisibleActor {
            id: EntityId(id),
            seat,
            position: Position::center(cell),
            heading,
            speed: SpeedLevel::Base,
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
    };
    let parts = ObservationParts {
        world: key().world,
        tick: Tick(tick),
        recipient: SeatId::Two,
        rules: ObservedRules {
            version: 10,
            punch_activation_policy: PunchActivationPolicy::ContactV2,
            tick_rate: 60,
            running_updates: u16::try_from(tick).unwrap(),
            remaining_ticks: 1_000,
            settings: RoomSettings::DEFAULT.with_enabled_items(EnabledItems::EMPTY),
        },
        arena: ObservedArena {
            width: ARENA_WIDTH,
            height: ARENA_HEIGHT,
            terrain,
            blocks: Vec::new(),
        },
        actors: vec![
            actor(
                1,
                SeatId::One,
                crate::game::CellId::new(1, 1),
                Direction::East,
            ),
            actor(
                2,
                SeatId::Two,
                crate::game::CellId::new(7, 7),
                Direction::West,
            ),
        ],
        bombs: BombKnowledge::Visible(Vec::new()),
        flames: Vec::new(),
        oil: Vec::new(),
        pickups: Vec::new(),
    };
    Observation::new_rules_v10(
        parts,
        ObservedEnvironment::new(StormCloudConfig::Disabled, None, vec![Some(0), Some(0)]),
        None,
        None,
    )
    .unwrap()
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

pub(super) fn confirmed_history(observed: &Observation) -> History {
    let mut history = History::new(key());
    stop(&mut history, observed.parts().tick.0 - 1);
    history
        .observe(observed, &mut WorkBudget::new(100))
        .unwrap();
    history
}

fn stop(history: &mut History, tick: u64) {
    history
        .admitted(OwnAdmission {
            key: key(),
            execution_tick: Tick(tick),
            movement: Some(MovementIntent::Stop),
            bomb_accepted: false,
        })
        .unwrap();
}

#[test]
fn stop_admission_needs_a_resulting_observation_before_scene_is_exact() {
    let mut history = History::new(key());
    history
        .observe(&observation(10), &mut WorkBudget::new(100))
        .unwrap();
    stop(&mut history, 11);
    assert_eq!(
        decide(
            &observation(11),
            &history,
            Tick(12),
            &mut WorkBudget::new(100)
        )
        .proposal,
        Err(NoPlan::UnconfirmedStop)
    );

    let observed = observation(12);
    history
        .observe(&observed, &mut WorkBudget::new(100))
        .unwrap();
    assert!(TacticalScene::new(&observed, &history, &mut WorkBudget::new(100)).is_ok());
}

#[test]
fn later_direction_prevents_a_stop_from_being_falsely_confirmed() {
    let mut history = History::new(key());
    stop(&mut history, 10);
    history
        .admitted(OwnAdmission {
            key: key(),
            execution_tick: Tick(11),
            movement: Some(MovementIntent::Direction(Direction::North)),
            bomb_accepted: false,
        })
        .unwrap();
    history
        .observe(&observation(12), &mut WorkBudget::new(100))
        .unwrap();
    assert_eq!(
        decide(
            &observation(12),
            &history,
            Tick(13),
            &mut WorkBudget::new(100)
        )
        .proposal,
        Err(NoPlan::UnconfirmedStop)
    );
}

#[test]
fn history_rejects_wrong_identity_regression_and_exhausted_ingestion() {
    let mut history = History::new(key());
    history
        .observe(&observation(20), &mut WorkBudget::new(100))
        .unwrap();
    assert_eq!(
        history.observe(&observation(19), &mut WorkBudget::new(100)),
        Err(HistoryError::RegressingTick)
    );
    let mut wrong = key();
    wrong.world.physical_round += 1;
    assert_eq!(
        history.admitted(OwnAdmission {
            key: wrong,
            execution_tick: Tick(21),
            movement: Some(MovementIntent::Stop),
            bomb_accepted: false,
        }),
        Err(HistoryError::WrongKey)
    );
    assert_eq!(
        History::new(key()).observe(&observation(1), &mut WorkBudget::new(0)),
        Err(HistoryError::WorkExhausted)
    );
}

#[test]
fn optional_items_and_hidden_rivals_are_explicitly_unsupported() {
    let supported = observation(12);
    let mut history = History::new(key());
    stop(&mut history, 11);
    history
        .observe(&supported, &mut WorkBudget::new(100))
        .unwrap();

    let mut optional_parts = supported.clone().into_parts();
    optional_parts.rules.settings = optional_parts
        .rules
        .settings
        .with_enabled_items(EnabledItems::PUNCH);
    let optional = Observation::new_rules_v10(
        optional_parts,
        ObservedEnvironment::new(StormCloudConfig::Disabled, None, vec![Some(0), Some(0)]),
        None,
        None,
    )
    .unwrap();
    assert_eq!(
        decide(&optional, &history, Tick(13), &mut WorkBudget::new(100)).proposal,
        Err(NoPlan::UnsupportedScene)
    );

    let mut hidden_parts = supported.into_parts();
    hidden_parts.actors[0] = ObservedActor::Hidden {
        id: EntityId(1),
        seat: SeatId::One,
        alive: true,
    };
    let hidden = Observation::new_rules_v10(
        hidden_parts,
        ObservedEnvironment::new(StormCloudConfig::Disabled, None, vec![None, Some(0)]),
        None,
        None,
    )
    .unwrap();
    assert_eq!(
        decide(&hidden, &history, Tick(13), &mut WorkBudget::new(100)).proposal,
        Err(NoPlan::UnsupportedScene)
    );
}

#[test]
fn scene_construction_charges_work_and_fails_closed_on_exhaustion() {
    let observed = observation(12);
    let mut history = History::new(key());
    stop(&mut history, 11);
    history
        .observe(&observed, &mut WorkBudget::new(100))
        .unwrap();
    let decision = decide(&observed, &history, Tick(13), &mut WorkBudget::new(1));
    assert_eq!(decision.proposal, Err(NoPlan::WorkExhausted));
    assert_eq!(decision.diagnostics.work_spent, 1);
}
