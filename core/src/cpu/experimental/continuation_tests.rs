use crate::cpu::{
    BombKnowledge, Intent, ManualIntent, MemoryKey, MovementIntent, ObservedBomb,
    ObservedBombTrigger, UnknownBombFacts, WorkBudget,
};
use crate::game::{BlastKind, CellId, Direction, EntityId, Tick};

use super::decide;
use super::tests::{confirmed_history, observation, rebuild};
use super::{Decision, Diagnostics, EscapeContinuation, History, OwnAdmission, Proposal};

#[test]
fn equal_tick_lease_stop_then_root_admission_activates_only_after_public_bomb_match() {
    let observed = observed_bomb(15);
    let key = key(&observed);
    let continuation = continuation();
    let mut history = History::new(key);
    history.remember_decision(&decision(
        continuation,
        Tick(13),
        MovementIntent::Direction(Direction::West),
        true,
    ));
    history
        .admitted(admission(key, Tick(13), MovementIntent::Stop, false))
        .unwrap();
    history
        .admitted(admission(
            key,
            Tick(13),
            MovementIntent::Direction(Direction::West),
            true,
        ))
        .unwrap();
    assert_eq!(history.continuation(), None);
    history
        .observe(&observed, &mut WorkBudget::new(1_000))
        .unwrap();
    assert_eq!(history.continuation(), Some(continuation));
}

#[test]
fn absent_bomb_and_overridden_root_never_activate_a_candidate() {
    let key = key(&observation(15));
    for (observed, movement) in [
        (observation(15), MovementIntent::Direction(Direction::West)),
        (
            observed_bomb(15),
            MovementIntent::Direction(Direction::East),
        ),
    ] {
        let mut history = History::new(key);
        history.remember_decision(&decision(
            continuation(),
            Tick(13),
            MovementIntent::Direction(Direction::West),
            true,
        ));
        history
            .admitted(admission(key, Tick(13), movement, true))
            .unwrap();
        history
            .observe(&observed, &mut WorkBudget::new(1_000))
            .unwrap();
        assert_eq!(history.continuation(), None);
    }
}

#[test]
fn unpaid_continuation_scans_exhaust_and_cannot_create_authority() {
    let observed = observed_bomb(15);
    let key = key(&observed);
    let mut history = History::new(key);
    history.remember_decision(&decision(
        continuation(),
        Tick(13),
        MovementIntent::Direction(Direction::West),
        true,
    ));
    history
        .admitted(admission(
            key,
            Tick(13),
            MovementIntent::Direction(Direction::West),
            true,
        ))
        .unwrap();

    assert_eq!(
        history.observe(&observed, &mut WorkBudget::new(6)),
        Err(super::HistoryError::WorkExhausted)
    );
    assert_eq!(history.proposed_continuation, None);
    assert_eq!(history.continuation(), None);
    history
        .observe(&observed, &mut WorkBudget::new(1_000))
        .unwrap();
    assert_eq!(history.continuation(), None);
}

#[test]
fn active_continuation_uses_the_effective_equal_tick_direction() {
    let key = key(&observed_bomb(15));
    let continuation = continuation();
    let mut history = History::new(key);
    history.remember_decision(&decision(
        continuation,
        Tick(13),
        MovementIntent::Direction(Direction::West),
        true,
    ));
    history
        .admitted(admission(
            key,
            Tick(13),
            MovementIntent::Direction(Direction::West),
            true,
        ))
        .unwrap();
    history
        .observe(&observed_bomb(15), &mut WorkBudget::new(1_000))
        .unwrap();

    history.remember_decision(&decision(
        continuation,
        Tick(16),
        MovementIntent::Direction(Direction::West),
        false,
    ));
    history
        .admitted(admission(key, Tick(16), MovementIntent::Stop, false))
        .unwrap();
    history
        .admitted(admission(
            key,
            Tick(16),
            MovementIntent::Direction(Direction::West),
            false,
        ))
        .unwrap();
    history
        .observe(&observed_bomb(18), &mut WorkBudget::new(1_000))
        .unwrap();
    assert_eq!(history.continuation(), Some(continuation));
}

#[test]
fn active_continuation_revalidates_current_hazards_before_fresh_search() {
    let basis = observation(12);
    let key = key(&basis);
    let continuation = continuation();
    let mut history = confirmed_history(&basis);
    history.remember_decision(&decision(
        continuation,
        Tick(13),
        MovementIntent::Direction(Direction::West),
        true,
    ));
    history
        .admitted(admission(
            key,
            Tick(13),
            MovementIntent::Direction(Direction::West),
            true,
        ))
        .unwrap();
    let observed = observed_bomb(15);
    history
        .observe(&observed, &mut WorkBudget::new(1_000))
        .unwrap();

    let decision = decide(&observed, &history, Tick(16), &mut WorkBudget::new(65_536));
    let proposal = decision.proposal.expect("the suffix remains safe");
    assert_eq!(
        proposal.intent.movement,
        MovementIntent::Direction(Direction::West)
    );
    assert_eq!(proposal.intent.manual, None);
    assert_eq!(decision.continuation, Some(continuation));
}

#[test]
fn shortened_public_deadline_cannot_activate_the_previously_safe_suffix() {
    let basis = observation(12);
    let key = key(&basis);
    let continuation = continuation();
    let mut history = confirmed_history(&basis);
    history.remember_decision(&decision(
        continuation,
        Tick(13),
        MovementIntent::Direction(Direction::West),
        true,
    ));
    history
        .admitted(admission(
            key,
            Tick(13),
            MovementIntent::Direction(Direction::West),
            true,
        ))
        .unwrap();
    let mut parts = observed_bomb(15).into_parts();
    let BombKnowledge::Visible(bombs) = &mut parts.bombs else {
        unreachable!()
    };
    bombs[0].trigger = ObservedBombTrigger::Timed {
        remaining_ticks: 1,
        paused: false,
    };
    let observed = rebuild(parts);
    history
        .observe(&observed, &mut WorkBudget::new(1_000))
        .unwrap();
    assert_eq!(history.continuation(), None);
    let rejected = decide(&observed, &history, Tick(16), &mut WorkBudget::new(65_536));
    assert_eq!(rejected.proposal, Err(super::NoPlan::NoCompletedCandidate));
    assert_eq!(rejected.continuation, None);
}

#[test]
fn gap_missing_admission_and_bomb_mismatch_clear_active_continuations() {
    let continuation = continuation();

    let mut missing = activated_history();
    missing.remember_decision(&decision(
        continuation,
        Tick(16),
        MovementIntent::Direction(Direction::West),
        false,
    ));
    missing
        .observe(&observed_bomb(18), &mut WorkBudget::new(1_000))
        .unwrap();
    assert_eq!(missing.continuation(), None);

    let mut gap = activated_history();
    gap.remember_decision(&decision(
        continuation,
        Tick(16),
        MovementIntent::Direction(Direction::West),
        false,
    ));
    gap.admitted(admission(
        key(&observation(12)),
        Tick(16),
        MovementIntent::Direction(Direction::West),
        false,
    ))
    .unwrap();
    gap.observe(&observed_bomb(19), &mut WorkBudget::new(1_000))
        .unwrap();
    assert_eq!(gap.continuation(), None);

    let mut mismatch = activated_history();
    mismatch.remember_decision(&decision(
        continuation,
        Tick(16),
        MovementIntent::Direction(Direction::West),
        false,
    ));
    mismatch
        .admitted(admission(
            key(&observation(12)),
            Tick(16),
            MovementIntent::Direction(Direction::West),
            false,
        ))
        .unwrap();
    let mut parts = observed_bomb(18).into_parts();
    let BombKnowledge::Visible(bombs) = &mut parts.bombs else {
        unreachable!()
    };
    bombs[0].cell = CellId::new(6, 7);
    mismatch
        .observe(&rebuild(parts), &mut WorkBudget::new(1_000))
        .unwrap();
    assert_eq!(mismatch.continuation(), None);
}

fn continuation() -> EscapeContinuation {
    EscapeContinuation {
        owner: EntityId(2),
        bomb_cell: CellId::new(7, 7),
        bomb_range: 2,
        placed_at: Tick(13),
        started_at: Tick(13),
        root: Direction::West,
        turn: Direction::South,
        switch_at: Tick(34),
        end_at: Tick(73),
        retire_at: Tick(235),
        expected_detonation: None,
        observed_bomb: None,
        speed: crate::game::SpeedLevel::Base,
        initial_residual: 0,
    }
}

fn activated_history() -> History {
    let basis = observation(12);
    let key = key(&basis);
    let mut history = confirmed_history(&basis);
    history.remember_decision(&decision(
        continuation(),
        Tick(13),
        MovementIntent::Direction(Direction::West),
        true,
    ));
    history
        .admitted(admission(
            key,
            Tick(13),
            MovementIntent::Direction(Direction::West),
            true,
        ))
        .unwrap();
    history
        .observe(&observed_bomb(15), &mut WorkBudget::new(1_000))
        .unwrap();
    history
}

fn decision(
    continuation: EscapeContinuation,
    execution_tick: Tick,
    movement: MovementIntent,
    bomb: bool,
) -> Decision {
    let mut intent = Intent {
        movement,
        manual: None,
    };
    if bomb {
        intent = intent.with_manual(ManualIntent::Bomb);
    }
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

fn admission(
    key: MemoryKey,
    execution_tick: Tick,
    movement: MovementIntent,
    bomb_accepted: bool,
) -> OwnAdmission {
    OwnAdmission {
        key,
        execution_tick,
        movement: Some(movement),
        bomb_accepted,
    }
}

fn observed_bomb(tick: u64) -> crate::cpu::Observation {
    let mut parts = observation(tick).into_parts();
    let crate::cpu::ObservedActor::Visible(own) = &mut parts.actors[1] else {
        unreachable!()
    };
    own.live_bomb_count = 1;
    parts.bombs = BombKnowledge::Visible(vec![ObservedBomb {
        id: EntityId(30),
        placed_at: Tick(13),
        cell: CellId::new(7, 7),
        owner: EntityId(2),
        range: 2,
        trigger: ObservedBombTrigger::Timed {
            remaining_ticks: u16::try_from(193 - tick).unwrap(),
            paused: false,
        },
        blast: BlastKind::Standard,
        unknown: UnknownBombFacts::ALL,
    }]);
    rebuild(parts)
}

fn key(observed: &crate::cpu::Observation) -> MemoryKey {
    MemoryKey {
        world: observed.parts().world,
        cpu_seat: observed.parts().recipient,
    }
}
