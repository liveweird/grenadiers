use crate::cpu::{
    BombKnowledge, Intent, ManualIntent, MemoryKey, MovementIntent, ObservedActor, ObservedBomb,
    ObservedBombTrigger, UnknownBombFacts, WorkBudget,
};
use crate::game::{BlastKind, CellId, Direction, EntityId, Tick};

use super::tests::{confirmed_history, observation, rebuild};
use super::{Decision, Diagnostics, EscapeContinuation, History, OwnAdmission, Proposal};

#[test]
fn chain_anchor_missing_or_reidentified_before_expected_detonation_invalidates() {
    for current in [observation(18), own_bomb(18, EntityId(31))] {
        let mut history = activated(chain_continuation(Tick(21)));
        renew_admission(&mut history, Tick(16));
        history
            .observe(&current, &mut WorkBudget::new(1_000))
            .unwrap();
        assert_eq!(history.continuation(), None);
    }
}

#[test]
fn expected_detonation_requires_anchor_absence_but_allows_unrelated_bombs() {
    let continuation = chain_continuation(Tick(18));
    for id in [EntityId(30), EntityId(31)] {
        let mut present = activated(continuation);
        renew_admission(&mut present, Tick(16));
        present
            .observe(&own_bomb(18, id), &mut WorkBudget::new(1_000))
            .unwrap();
        assert_eq!(present.continuation(), None);
    }

    let mut absent = activated(continuation);
    renew_admission(&mut absent, Tick(16));
    absent
        .observe(&unrelated_bomb(18), &mut WorkBudget::new(1_000))
        .unwrap();
    assert_eq!(
        absent.continuation(),
        Some(continuation_with_id(continuation))
    );
}

#[test]
fn continuation_retires_on_the_publication_at_its_flame_boundary() {
    let mut continuation = chain_continuation(Tick(18));
    continuation.retire_at = Tick(18);
    let mut history = activated(continuation);
    renew_admission(&mut history, Tick(16));

    history
        .observe(&unrelated_bomb(18), &mut WorkBudget::new(1_000))
        .unwrap();

    assert_eq!(history.continuation(), None);
}

fn activated(continuation: EscapeContinuation) -> History {
    let basis = observation(12);
    let mut history = confirmed_history(&basis);
    history.remember_decision(&decision(continuation, Tick(13), true));
    history.admitted(admission(&basis, Tick(13), true)).unwrap();
    history
        .observe(&own_bomb(15, EntityId(30)), &mut WorkBudget::new(1_000))
        .unwrap();
    history
}

fn renew_admission(history: &mut History, tick: Tick) {
    let continuation = history.continuation().unwrap();
    history.remember_decision(&decision(continuation, tick, false));
    history
        .admitted(OwnAdmission {
            key: history.key(),
            execution_tick: tick,
            movement: Some(MovementIntent::Direction(Direction::West)),
            bomb_accepted: false,
        })
        .unwrap();
}

fn chain_continuation(expected: Tick) -> EscapeContinuation {
    EscapeContinuation {
        owner: EntityId(2),
        bomb_cell: CellId::new(7, 7),
        bomb_range: 2,
        placed_at: Tick(13),
        started_at: Tick(13),
        root: Direction::West,
        turn: Direction::West,
        switch_at: Tick(18),
        end_at: Tick(18),
        retire_at: Tick(48),
        expected_detonation: Some(expected),
        observed_bomb: None,
        speed: crate::game::SpeedLevel::Base,
        initial_residual: 0,
    }
}

fn continuation_with_id(mut continuation: EscapeContinuation) -> EscapeContinuation {
    continuation.observed_bomb = Some(EntityId(30));
    continuation
}

fn decision(continuation: EscapeContinuation, execution_tick: Tick, bomb: bool) -> Decision {
    let intent = if bomb {
        Intent::moving(Direction::West).with_manual(ManualIntent::Bomb)
    } else {
        Intent::moving(Direction::West)
    };
    Decision {
        proposal: Ok(Proposal {
            intent,
            hold_ticks: 3,
            execution_tick,
        }),
        continuation: Some(continuation),
        diagnostics: Diagnostics::default(),
    }
}

fn admission(observed: &crate::cpu::Observation, tick: Tick, bomb: bool) -> OwnAdmission {
    OwnAdmission {
        key: MemoryKey {
            world: observed.parts().world,
            cpu_seat: observed.parts().recipient,
        },
        execution_tick: tick,
        movement: Some(MovementIntent::Direction(Direction::West)),
        bomb_accepted: bomb,
    }
}

fn own_bomb(tick: u64, id: EntityId) -> crate::cpu::Observation {
    let mut parts = observation(tick).into_parts();
    let ObservedActor::Visible(own) = &mut parts.actors[1] else {
        unreachable!()
    };
    own.live_bomb_count = 1;
    parts.bombs = BombKnowledge::Visible(vec![bomb(id, EntityId(2), tick)]);
    rebuild(parts)
}

fn unrelated_bomb(tick: u64) -> crate::cpu::Observation {
    let mut parts = observation(tick).into_parts();
    let ObservedActor::Visible(rival) = &mut parts.actors[0] else {
        unreachable!()
    };
    rival.live_bomb_count = 1;
    parts.bombs = BombKnowledge::Visible(vec![bomb(EntityId(40), EntityId(1), tick)]);
    rebuild(parts)
}

fn bomb(id: EntityId, owner: EntityId, tick: u64) -> ObservedBomb {
    ObservedBomb {
        id,
        placed_at: Tick(13),
        cell: if owner == EntityId(2) {
            CellId::new(7, 7)
        } else {
            CellId::new(1, 1)
        },
        owner,
        range: 2,
        trigger: ObservedBombTrigger::Timed {
            remaining_ticks: u16::try_from(193 - tick).unwrap(),
            paused: false,
        },
        blast: BlastKind::Standard,
        unknown: UnknownBombFacts::ALL,
    }
}
