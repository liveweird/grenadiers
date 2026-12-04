use crate::cpu::{
    BombKnowledge, ManualIntent, MemoryKey, MovementIntent, ObservedBomb, ObservedBombTrigger,
    UnknownBombFacts, WorkBudget,
};
use std::collections::BTreeSet;

use crate::game::{
    ActorInit, Arena, BlastKind, CellId, Direction, EntityId, InputAction, PickupKind, Position,
    SeatId, SeatInput, State, Terrain, Tick, World,
};

use super::tests::{confirmed_history, observation};
use super::*;

#[test]
fn clear_arena_nonblock_attack_is_eligible_after_all_hypotheses_complete() {
    let observed = observation(12);
    let history = confirmed_history(&observed);
    let decision = decide(&observed, &history, Tick(13), &mut WorkBudget::new(65_536));
    let proposal = decision.proposal.expect("open arena has a completed route");
    assert!(matches!(
        proposal.intent.movement,
        MovementIntent::Direction(_)
    ));
    assert_eq!(proposal.intent.manual, Some(ManualIntent::Bomb));
    assert_eq!(proposal.hold_ticks, 3);
    assert_eq!(proposal.execution_tick, Tick(13));
    assert!(decision.diagnostics.completed_candidates > 0);
    assert_eq!(decision.diagnostics.completed_candidates, 8);
    assert!(decision.diagnostics.model_updates > 0);
    assert!(decision.diagnostics.work_spent <= 64_000);
}

#[test]
fn useful_plant_is_returned_only_after_its_full_escape_rollouts_complete() {
    let mut parts = observation(12).into_parts();
    parts.arena.blocks.push(CellId::new(8, 7));
    let observed = super::tests::rebuild(parts);
    let history = confirmed_history(&observed);
    let decision = decide(&observed, &history, Tick(13), &mut WorkBudget::new(65_536));
    let proposal = decision
        .proposal
        .expect("visible block and open retreat have a complete plant");
    assert_eq!(proposal.intent.manual, Some(ManualIntent::Bomb));
    assert!(matches!(
        proposal.intent.movement,
        MovementIntent::Direction(
            Direction::North | Direction::South | Direction::East | Direction::West
        )
    ));
    assert_eq!(proposal.hold_ticks, 3);
    assert!(decision.diagnostics.completed_candidates > 0);
    assert!(decision.diagnostics.model_updates >= 180 + 30);
}

#[test]
fn exhaustion_keeps_a_completed_fallback_but_never_a_partial_safety_claim() {
    let observed = observation(12);
    let history = confirmed_history(&observed);
    let tiny = decide(&observed, &history, Tick(13), &mut WorkBudget::new(4));
    assert_eq!(tiny.proposal, Err(NoPlan::WorkExhausted));
    assert_eq!(tiny.diagnostics.completed_candidates, 0);
}

#[test]
fn execution_must_be_exactly_the_next_update_without_overflow() {
    let observed = observation(12);
    let history = confirmed_history(&observed);
    for execution_tick in [Tick(12), Tick(14), Tick(u64::MAX)] {
        let decision = decide(
            &observed,
            &history,
            execution_tick,
            &mut WorkBudget::new(65_536),
        );
        assert_eq!(decision.proposal, Err(NoPlan::UnsupportedScene));
        assert_eq!(decision.diagnostics.work_spent, 0);
        assert_eq!(decision.diagnostics.model_updates, 0);
    }

    let mut overflow_parts = observation(12).into_parts();
    overflow_parts.tick = Tick(u64::MAX);
    let overflow = super::tests::rebuild(overflow_parts);
    let overflow_history = confirmed_history(&overflow);
    let decision = decide(
        &overflow,
        &overflow_history,
        Tick(u64::MAX),
        &mut WorkBudget::new(65_536),
    );
    assert_eq!(decision.proposal, Err(NoPlan::UnsupportedScene));
    assert_eq!(decision.diagnostics.work_spent, 0);
}

#[test]
fn visible_basic_pickup_collection_keeps_completed_candidates() {
    let mut parts = observation(12).into_parts();
    parts.pickups.push(crate::cpu::ObservedPickup {
        cell: CellId::new(7, 7),
        kind: PickupKind::MovementSpeed,
    });
    let observed = super::tests::rebuild(parts);
    let history = confirmed_history(&observed);
    let decision = decide(&observed, &history, Tick(13), &mut WorkBudget::new(65_536));
    assert!(decision.proposal.is_ok());
    assert!(decision.diagnostics.completed_candidates > 0);
}

#[test]
fn accepted_own_plant_reobserved_as_existing_bomb_continues_escape() {
    let (observed, history) = own_bomb_recovery_fixture();
    let decision = decide(&observed, &history, Tick(15), &mut WorkBudget::new(65_536));
    let proposal = decision
        .proposal
        .expect("a publicly observed accepted bomb must retain an escape plan");
    assert_eq!(proposal.intent.manual, None);
    assert!(matches!(
        proposal.intent.movement,
        MovementIntent::Direction(_)
    ));
}

#[test]
fn recovered_escape_survives_the_real_detonation_trajectory() {
    let (observed, history) = own_bomb_recovery_fixture();
    let proposal = decide(&observed, &history, Tick(15), &mut WorkBudget::new(65_536))
        .proposal
        .expect("the observed own bomb has a modeled escape");
    let MovementIntent::Direction(direction) = proposal.intent.movement else {
        panic!("recovery must move away from the bomb")
    };
    let parts = observed.parts();
    let terrain: [crate::game::Terrain; crate::game::arena::ARENA_CELL_COUNT] =
        parts.arena.terrain.clone().try_into().unwrap();
    let arena = Arena::new(
        terrain,
        parts.arena.blocks.iter().copied().collect::<BTreeSet<_>>(),
        [CellId::new(1, 1), CellId::new(13, 11)],
    )
    .unwrap();
    let actors = parts
        .actors
        .iter()
        .filter_map(|actor| match actor {
            crate::cpu::ObservedActor::Visible(actor) => Some(ActorInit {
                id: actor.id,
                seat: actor.seat,
                position: actor.position,
                heading: actor.heading,
                speed: actor.speed,
            }),
            crate::cpu::ObservedActor::Hidden { .. } => None,
        })
        .collect::<Vec<_>>();
    let mut real = State::new_at_tick(
        super::model_differential_tests::rules(&observed),
        World::new(arena),
        actors,
        Tick(13),
    )
    .unwrap();
    real.step(&[SeatInput {
        seat: SeatId::Two,
        action: InputAction::PlaceBomb,
    }])
    .unwrap();
    while real.tick() < Tick(224) {
        let offset = real.tick().0 - 14;
        let own = if offset < 60 && offset.is_multiple_of(10) {
            Some(SeatInput {
                seat: SeatId::Two,
                action: InputAction::Press(direction),
            })
        } else if offset == 60 {
            Some(SeatInput {
                seat: SeatId::Two,
                action: InputAction::Clear,
            })
        } else {
            None
        };
        let inputs = own.into_iter().collect::<Vec<_>>();
        real.step(&inputs).unwrap();
    }
    assert!(real.actors()[1].alive());
}

#[test]
fn observed_bomb_recovery_keeps_completed_escape_when_later_direction_exhausts() {
    let (observed, history) = own_bomb_recovery_fixture();
    let decision = decide(&observed, &history, Tick(15), &mut WorkBudget::new(16_000));
    assert!(decision.diagnostics.completed_candidates > 0);
    assert!(
        decision.proposal.is_ok(),
        "a completed escape is a valid fallback"
    );
    for limit in [13_221, 13_222] {
        let boundary = decide(&observed, &history, Tick(15), &mut WorkBudget::new(limit));
        assert!(
            boundary.diagnostics.completed_candidates == 0 || boundary.proposal.is_ok(),
            "completed fallback lost at budget {limit}: {boundary:?}"
        );
    }
}

#[test]
fn observed_bomb_recovery_keeps_best_when_later_work_exhausts() {
    let (observed, history) = own_bomb_recovery_fixture();
    let decision = decide(&observed, &history, Tick(15), &mut WorkBudget::new(17_720));
    assert!(decision.diagnostics.completed_candidates > 0);
    assert_eq!(decision.diagnostics.work_spent, 17_720);
    assert!(decision.proposal.is_ok());
}

fn own_bomb_recovery_fixture() -> (crate::cpu::Observation, History) {
    let mut parts = observation(14).into_parts();
    let crate::cpu::ObservedActor::Visible(own) = &mut parts.actors[1] else {
        unreachable!()
    };
    own.live_bomb_count = 1;
    parts.bombs = BombKnowledge::Visible(vec![ObservedBomb {
        id: EntityId(30),
        placed_at: Tick(13),
        cell: CellId::new(7, 7),
        owner: own.id,
        range: own.bomb_range,
        trigger: ObservedBombTrigger::Timed {
            remaining_ticks: 179,
            paused: false,
        },
        blast: BlastKind::Standard,
        unknown: UnknownBombFacts::ALL,
    }]);
    let observed = super::tests::rebuild(parts);
    let key = MemoryKey {
        world: observed.parts().world,
        cpu_seat: observed.parts().recipient,
    };
    let mut history = History::new(key);
    history
        .admitted(OwnAdmission {
            key,
            execution_tick: Tick(13),
            movement: Some(MovementIntent::Stop),
            bomb_accepted: true,
        })
        .unwrap();
    history
        .observe(&observed, &mut WorkBudget::new(100))
        .unwrap();
    (observed, history)
}

#[test]
fn reachable_enemy_behind_pillar_prefers_a_real_detour_over_blocked_manhattan_root() {
    let mut parts = observation(12).into_parts();
    let crate::cpu::ObservedActor::Visible(rival) = &mut parts.actors[0] else {
        unreachable!()
    };
    rival.position = crate::game::Position::center(CellId::new(9, 7));
    rival.heading = Direction::West;
    parts.arena.blocks.push(CellId::new(8, 7));
    let observed = super::tests::rebuild(parts);
    let history = confirmed_history(&observed);
    let decision = decide(&observed, &history, Tick(13), &mut WorkBudget::new(65_536));
    let proposal = decision
        .proposal
        .expect("the enemy is reachable around the pillar");
    assert!(matches!(
        proposal.intent.movement,
        MovementIntent::Direction(Direction::North | Direction::South)
    ));
}

#[test]
fn seed17_public_stall_snapshot_uses_the_productive_bent_plant_root() {
    let mut parts = observation(198).into_parts();
    for row in (2..parts.arena.height - 1).step_by(2) {
        for column in (2..parts.arena.width - 1).step_by(2) {
            let index = usize::from(row) * usize::from(parts.arena.width) + usize::from(column);
            parts.arena.terrain[index] = Terrain::Wall;
        }
    }
    parts.arena.blocks = seed17_blocks();
    let crate::cpu::ObservedActor::Visible(rival) = &mut parts.actors[0] else {
        unreachable!()
    };
    rival.position = Position {
        x: 13_210,
        y: 11_776,
    };
    let crate::cpu::ObservedActor::Visible(own) = &mut parts.actors[1] else {
        unreachable!()
    };
    own.position = Position { x: 2_150, y: 1_536 };
    own.heading = Direction::East;
    let observed = super::tests::rebuild(parts);
    let decision = decide(
        &observed,
        &confirmed_history(&observed),
        Tick(199),
        &mut WorkBudget::new(65_536),
    );
    let proposal = decision.proposal.expect("public frontier has a safe move");
    assert_eq!(
        proposal.intent.movement,
        MovementIntent::Direction(Direction::West)
    );
    assert_eq!(proposal.intent.manual, Some(ManualIntent::Bomb));
    assert!(decision.diagnostics.completed_candidates > 0);
    assert_eq!(decision.diagnostics.objective, Objective::Frontier);
    assert_eq!(
        decision.diagnostics.objective_target,
        Some(CellId::new(2, 1))
    );
    assert!(!decision.diagnostics.rival_reachable);
    assert!(decision.diagnostics.work_spent <= 65_536);
}

pub(super) fn seed17_blocks() -> Vec<CellId> {
    [
        (3, 1),
        (4, 1),
        (6, 1),
        (7, 1),
        (8, 1),
        (10, 1),
        (11, 1),
        (3, 2),
        (5, 2),
        (7, 2),
        (9, 2),
        (11, 2),
        (2, 3),
        (3, 3),
        (5, 3),
        (6, 3),
        (7, 3),
        (8, 3),
        (9, 3),
        (11, 3),
        (12, 3),
        (1, 4),
        (13, 4),
        (1, 5),
        (2, 5),
        (3, 5),
        (4, 5),
        (6, 5),
        (8, 5),
        (10, 5),
        (11, 5),
        (12, 5),
        (13, 5),
        (1, 6),
        (3, 6),
        (5, 6),
        (7, 6),
        (9, 6),
        (11, 6),
        (13, 6),
        (1, 7),
        (2, 7),
        (3, 7),
        (4, 7),
        (6, 7),
        (8, 7),
        (10, 7),
        (11, 7),
        (12, 7),
        (13, 7),
        (1, 8),
        (13, 8),
        (2, 9),
        (3, 9),
        (5, 9),
        (6, 9),
        (7, 9),
        (8, 9),
        (9, 9),
        (11, 9),
        (12, 9),
        (3, 10),
        (5, 10),
        (7, 10),
        (9, 10),
        (11, 10),
        (3, 11),
        (4, 11),
        (6, 11),
        (7, 11),
        (8, 11),
        (10, 11),
        (11, 11),
    ]
    .into_iter()
    .map(|(column, row)| CellId::new(column, row))
    .collect()
}
