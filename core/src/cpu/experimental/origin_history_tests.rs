use crate::cpu::{
    MovementIntent, ObservedActor, ObservedBomb, ObservedBombTrigger, UnknownBombFacts, WorkBudget,
};
use crate::game::{BlastKind, CellId, Direction, EntityId, Position, Tick};

use super::tests::{confirmed_history, observation, rebuild};
use super::*;

fn accepted_bomb(observed: &crate::cpu::Observation, tick: u64) -> OwnAdmission {
    OwnAdmission {
        key: crate::cpu::MemoryKey {
            world: observed.parts().world,
            cpu_seat: observed.parts().recipient,
        },
        execution_tick: Tick(tick),
        movement: Some(MovementIntent::Direction(Direction::North)),
        bomb_accepted: true,
    }
}

#[test]
fn accepted_but_absent_bomb_never_creates_origin_grace() {
    let basis = observation(12);
    let mut history = confirmed_history(&basis);
    history.admitted(accepted_bomb(&basis, 13)).unwrap();
    history
        .observe(&observation(14), &mut WorkBudget::new(100))
        .unwrap();
    assert_eq!(history.origin_grace(), None);
}

#[test]
fn public_bomb_match_creates_grace_and_footprint_exit_ends_it_permanently() {
    let basis = observation(12);
    let mut history = confirmed_history(&basis);
    history.admitted(accepted_bomb(&basis, 13)).unwrap();
    let origin = CellId::new(7, 7);
    let mut placed_parts = observation(14).into_parts();
    let own_id = placed_parts.actors[1].id();
    placed_parts.bombs = crate::cpu::BombKnowledge::Visible(vec![ObservedBomb {
        id: EntityId(9),
        placed_at: Tick(13),
        cell: origin,
        owner: own_id,
        range: 2,
        trigger: ObservedBombTrigger::Timed {
            remaining_ticks: 179,
            paused: false,
        },
        blast: BlastKind::Standard,
        unknown: UnknownBombFacts::ALL,
    }]);
    let placed = rebuild(placed_parts);
    history.observe(&placed, &mut WorkBudget::new(100)).unwrap();
    assert_eq!(history.origin_grace(), Some((EntityId(9), origin)));

    let mut exited_parts = placed.into_parts();
    exited_parts.tick = Tick(15);
    exited_parts.rules.running_updates += 1;
    exited_parts.rules.remaining_ticks -= 1;
    let ObservedActor::Visible(own) = &mut exited_parts.actors[1] else {
        unreachable!()
    };
    own.position = Position::center(CellId::new(7, 6));
    let exited = rebuild(exited_parts);
    history.observe(&exited, &mut WorkBudget::new(100)).unwrap();
    assert_eq!(history.origin_grace(), None);

    history.observe(&exited, &mut WorkBudget::new(100)).unwrap();
    assert_eq!(history.origin_grace(), None);
}

#[test]
fn first_publication_after_footprint_exit_never_creates_origin_grace() {
    let basis = observation(12);
    let mut history = confirmed_history(&basis);
    history.admitted(accepted_bomb(&basis, 13)).unwrap();
    let origin = CellId::new(7, 7);
    let mut parts = observation(14).into_parts();
    let own_id = parts.actors[1].id();
    let ObservedActor::Visible(own) = &mut parts.actors[1] else {
        unreachable!()
    };
    own.position = Position::center(CellId::new(7, 6));
    parts.bombs = crate::cpu::BombKnowledge::Visible(vec![ObservedBomb {
        id: EntityId(10),
        placed_at: Tick(13),
        cell: origin,
        owner: own_id,
        range: 2,
        trigger: ObservedBombTrigger::Timed {
            remaining_ticks: 179,
            paused: false,
        },
        blast: BlastKind::Standard,
        unknown: UnknownBombFacts::ALL,
    }]);
    history
        .observe(&rebuild(parts), &mut WorkBudget::new(100))
        .unwrap();
    assert_eq!(history.origin_grace(), None);
}
