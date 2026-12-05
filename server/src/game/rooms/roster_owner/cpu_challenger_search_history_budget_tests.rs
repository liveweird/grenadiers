use grenadiers_core::{
    cpu::{
        BombKnowledge, Intent, MovementIntent, Observation, ObservationParts, ObservedActor,
        ObservedArena, ObservedBomb, ObservedBombTrigger, ObservedEnvironment, ObservedFlame,
        ObservedPickup, ObservedRules, UnknownActorFacts, UnknownBombFacts, VisibleActor, WorldId,
    },
    game::{
        BlastKind, CellId, Direction, EntityId, PickupKind, Position, SeatId, SpeedLevel,
        StormCloudConfig, Terrain, Tick,
        arena::{ARENA_CELL_COUNT, ARENA_HEIGHT, ARENA_WIDTH},
    },
    room::RoomSettings,
};

use super::super::{AcceptedHistory, ChallengerController, ControllerDecision, ControllerProposal};
use super::{HISTORY_WORK_LIMIT, SearchController};

const STOP: ControllerDecision = ControllerDecision::Proposal(ControllerProposal {
    intent: Intent::STOP,
    hold_updates: 3,
});

fn accepted_range(first: u64, last: u64) -> AcceptedHistory {
    let mut accepted = AcceptedHistory::new(SeatId::One);
    for tick in first..=last {
        accepted.record_admission(Tick(tick), Some(MovementIntent::Stop), false);
    }
    accepted
}

fn decide_with_history_delta(
    controller: &mut SearchController,
    observation: &Observation,
    accepted: &AcceptedHistory,
) -> (ControllerDecision, u64) {
    let before = controller.diagnostics_for_test().history_work_spent;
    let decision = controller.decide(observation, accepted);
    let after = controller.diagnostics_for_test().history_work_spent;
    let delta = after
        .checked_sub(before)
        .expect("history work is cumulative");

    assert!(
        delta <= u64::from(HISTORY_WORK_LIMIT),
        "top-level history work {delta}"
    );
    (decision, delta)
}

fn world_reset(observation: Observation) -> Observation {
    observation
        .map_parts(|parts| parts.world.physical_round += 1)
        .expect("world-reset observation remains checked")
}

fn all_cells() -> impl Iterator<Item = CellId> {
    (0..ARENA_HEIGHT).flat_map(|row| (0..ARENA_WIDTH).map(move |column| CellId::new(column, row)))
}

fn observation(tick: u64) -> Observation {
    let width = ARENA_WIDTH;
    let height = ARENA_HEIGHT;
    let terrain = (0..height)
        .flat_map(|row| {
            (0..width).map(move |column| {
                if column == 0 || row == 0 || column + 1 == width || row + 1 == height {
                    Terrain::Wall
                } else {
                    Terrain::Floor
                }
            })
        })
        .collect();
    rebuild(ObservationParts {
        world: WorldId {
            room_instance: 51,
            physical_round: 1,
        },
        tick: Tick(tick),
        recipient: SeatId::One,
        rules: ObservedRules {
            version: 10,
            punch_activation_policy: grenadiers_core::game::PunchActivationPolicy::ContactV2,
            tick_rate: 60,
            running_updates: u16::try_from(tick).unwrap(),
            remaining_ticks: u16::try_from(10_800 - tick).unwrap(),
            settings: RoomSettings::DEFAULT,
        },
        arena: ObservedArena {
            width,
            height,
            terrain,
            blocks: Vec::new(),
        },
        actors: vec![
            actor(1, SeatId::One, CellId::new(5, 5), Direction::East),
            actor(2, SeatId::Two, CellId::new(9, 5), Direction::West),
        ],
        bombs: BombKnowledge::Visible(Vec::new()),
        flames: Vec::new(),
        oil: Vec::new(),
        pickups: Vec::new(),
    })
}

fn rebuild(parts: ObservationParts) -> Observation {
    let actors = parts
        .actors
        .iter()
        .map(|actor| matches!(actor, ObservedActor::Visible(_)).then_some(0))
        .collect();
    Observation::new_rules_v10(
        parts,
        ObservedEnvironment::new(StormCloudConfig::Disabled, None, actors),
        None,
        None,
    )
    .expect("history-budget fixture must pass checked observation construction")
}

fn actor(id: u32, seat: SeatId, cell: CellId, heading: Direction) -> ObservedActor {
    ObservedActor::Visible(VisibleActor {
        id: EntityId(id),
        seat,
        position: Position::center(cell),
        heading,
        speed: SpeedLevel::Base,
        alive: true,
        bomb_capacity: 2,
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

fn timed_bomb(id: u32, cell: CellId) -> ObservedBomb {
    ObservedBomb {
        id: EntityId(id),
        placed_at: Tick(40),
        cell,
        owner: EntityId(2),
        range: 2,
        trigger: ObservedBombTrigger::Timed {
            remaining_ticks: 20,
            paused: false,
        },
        blast: BlastKind::Standard,
        unknown: UnknownBombFacts::ALL,
    }
}

fn dense_observation(tick: u64) -> Observation {
    let mut parts = observation(tick).into_parts();
    parts.actors.extend([
        actor(3, SeatId::Three, CellId::new(3, 3), Direction::East),
        actor(4, SeatId::Four, CellId::new(11, 9), Direction::West),
    ]);
    parts.bombs = BombKnowledge::Visible(
        all_cells()
            .enumerate()
            .map(|(index, cell)| timed_bomb(100 + index as u32, cell))
            .collect(),
    );
    parts.flames = all_cells()
        .map(|cell| ObservedFlame {
            cell,
            remaining_ticks: 1,
        })
        .collect();
    parts.pickups = all_cells()
        .map(|cell| ObservedPickup {
            cell,
            kind: PickupKind::BombCapacity,
        })
        .collect();
    rebuild(parts)
}

#[test]
fn bootstrap_and_world_reset_each_charge_only_the_retained_admission_anchor() {
    let accepted = accepted_range(1, 32);
    let mut controller = SearchController::default();
    let bootstrap = observation(40);
    let reset = world_reset(observation(43));

    let (bootstrap_decision, bootstrap_delta) =
        decide_with_history_delta(&mut controller, &bootstrap, &accepted);
    let (reset_decision, reset_delta) =
        decide_with_history_delta(&mut controller, &reset, &accepted);

    assert_eq!((bootstrap_decision, bootstrap_delta), (STOP, 32));
    assert_eq!((reset_decision, reset_delta), (STOP, 32));
    assert_eq!(controller.diagnostics_for_test().world_resets, 1);
}

#[test]
fn stale_observation_reset_charges_only_the_retained_admission_anchor() {
    let accepted = accepted_range(1, 32);
    let mut controller = SearchController::default();
    let bootstrap = observation(40);
    let current = observation(43);

    let (_, bootstrap_delta) = decide_with_history_delta(&mut controller, &bootstrap, &accepted);
    let (_, current_delta) = decide_with_history_delta(&mut controller, &current, &accepted);
    let (stale_decision, stale_delta) =
        decide_with_history_delta(&mut controller, &current, &accepted);

    assert_eq!(bootstrap_delta, 32);
    assert_eq!(current_delta, 1_063);
    assert_eq!((stale_decision, stale_delta), (STOP, 32));
    assert_eq!(
        controller.diagnostics_for_test().stale_observation_resets,
        1
    );
}

#[test]
fn authored_nonoverlapping_admissions_recover_with_bounded_combined_history_work() {
    let mut accepted = accepted_range(1, 32);
    let mut controller = SearchController::default();
    let bootstrap = observation(40);
    let recovery = observation(67);

    let (bootstrap_decision, bootstrap_delta) =
        decide_with_history_delta(&mut controller, &bootstrap, &accepted);
    for tick in 33..=64 {
        accepted.record_admission(Tick(tick), Some(MovementIntent::Stop), false);
    }
    let (recovery_decision, recovery_delta) =
        decide_with_history_delta(&mut controller, &recovery, &accepted);
    let diagnostics = controller.diagnostics_for_test();

    assert_eq!((bootstrap_decision, bootstrap_delta), (STOP, 32));
    assert_eq!((recovery_decision, recovery_delta), (STOP, 1_088));
    assert_eq!(diagnostics.history_work_spent, 1_120);
    assert_eq!(diagnostics.combined_work_spent, 1_120);
    assert_eq!(diagnostics.max_history_work_spent, 1_056);
    assert_eq!(diagnostics.planning_decisions, 0);
    assert_eq!(diagnostics.planning_work_spent, 0);
    assert_eq!(diagnostics.bootstrap_stops, 1);
    assert_eq!(diagnostics.history_failures, 1);
    assert_eq!(diagnostics.admission_queue_resets, 1);
    assert_eq!(diagnostics.chronology_resets, 1);
    assert_eq!(diagnostics.basis_stops, 1);
    assert_eq!(diagnostics.work_exhaustions, 0);
}

#[test]
fn validated_maximum_collection_input_stays_within_top_level_history_budget() {
    let accepted = accepted_range(1, 32);
    let mut controller = SearchController::default();
    let bootstrap = observation(40);
    let basis = observation(43);
    let dense = dense_observation(46);

    let (_, bootstrap_delta) = decide_with_history_delta(&mut controller, &bootstrap, &accepted);
    let (_, basis_delta) = decide_with_history_delta(&mut controller, &basis, &accepted);
    let (_, dense_delta) = decide_with_history_delta(&mut controller, &dense, &accepted);
    let BombKnowledge::Visible(basis_bombs) = &basis.parts().bombs else {
        panic!("basis checked fixture must expose bombs");
    };
    let BombKnowledge::Visible(bombs) = &dense.parts().bombs else {
        panic!("dense checked fixture must expose bombs");
    };

    assert_eq!(bootstrap_delta, 32);
    assert_eq!(basis_delta, 1_063);
    assert_eq!(dense_delta, 3_225);
    assert!(dense_delta <= u64::from(HISTORY_WORK_LIMIT));
    assert_eq!(basis.parts().actors.len(), 2);
    assert!(basis_bombs.len() <= 4);
    assert_eq!(dense.parts().actors.len(), 4);
    assert_eq!(bombs.len(), ARENA_CELL_COUNT);
    assert_eq!(dense.parts().flames.len(), ARENA_CELL_COUNT);
    assert_eq!(dense.parts().pickups.len(), ARENA_CELL_COUNT);
    assert_eq!(controller.diagnostics_for_test().history_failures, 0);
}
