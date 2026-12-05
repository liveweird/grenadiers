use crate::cpu::{
    BombKnowledge, Intent, ManualIntent, MemoryKey, MovementIntent, ObservedActor, ObservedBomb,
    ObservedBombTrigger, ObservedFlame, UnknownBombFacts, WorkBudget,
};
use crate::game::{BlastKind, CellId, Direction, EntityId, SpeedLevel, Tick};

use super::pair::MovementOrder;
use super::program::RivalProgram;
use super::recovery::{rollout_observed, search_continuation};
use super::scenario_build::build_scenario;
use super::scene::TacticalScene;
use super::tests::{confirmed_history, observation, rebuild};
use super::{
    Decision, Diagnostics, EscapeContinuation, History, NoPlan, OwnAdmission, Proposal, decide,
};

#[test]
fn visible_flames_without_bombing_value_preserve_observed_recovery() {
    let mut parts = observation(20).into_parts();
    parts.flames.push(ObservedFlame {
        cell: CellId::new(3, 3),
        remaining_ticks: 20,
    });
    let observed = rebuild(parts);
    let decision = decide(
        &observed,
        &confirmed_history(&observed),
        Tick(21),
        &mut WorkBudget::new(65_536),
    );
    let proposal = decision
        .proposal
        .expect("distant visible fire has a safe route");
    assert_ne!(proposal.intent.manual, Some(ManualIntent::Bomb));
    assert!(
        decision.continuation.is_none(),
        "do not invent a bomb anchor for a flame"
    );
}

fn two_stage_hazard() -> crate::cpu::Observation {
    let mut parts = observation(12).into_parts();
    let ObservedActor::Visible(rival) = &mut parts.actors[0] else {
        unreachable!()
    };
    rival.bomb_capacity = 2;
    rival.live_bomb_count = 2;
    parts.bombs = BombKnowledge::Visible(vec![
        ObservedBomb {
            id: EntityId(40),
            placed_at: Tick(1),
            cell: CellId::new(3, 1),
            owner: rival.id,
            range: 2,
            trigger: ObservedBombTrigger::Timed {
                remaining_ticks: 5,
                paused: false,
            },
            blast: BlastKind::Standard,
            unknown: UnknownBombFacts::ALL,
        },
        ObservedBomb {
            id: EntityId(41),
            placed_at: Tick(1),
            cell: CellId::new(7, 5),
            owner: rival.id,
            range: 2,
            trigger: ObservedBombTrigger::Timed {
                remaining_ticks: 20,
                paused: false,
            },
            blast: BlastKind::Standard,
            unknown: UnknownBombFacts::ALL,
        },
    ]);
    rebuild(parts)
}

fn continuation(root: Direction, end_at: Tick) -> EscapeContinuation {
    EscapeContinuation {
        owner: EntityId(1),
        bomb_cell: CellId::new(7, 5),
        bomb_range: 2,
        placed_at: Tick(1),
        started_at: Tick(13),
        root,
        turn: root,
        switch_at: end_at,
        end_at,
        retire_at: Tick(62),
        expected_detonation: None,
        observed_bomb: None,
        speed: SpeedLevel::Base,
        initial_residual: 0,
    }
}

#[test]
fn predicted_rival_death_cannot_hide_a_later_recovery_death() {
    let observed = two_stage_hazard();
    let scene = TacticalScene::new(
        &observed,
        &confirmed_history(&observed),
        &mut WorkBudget::new(1_000),
    )
    .unwrap();
    let mut work = WorkBudget::new(65_536);
    let scenario = build_scenario(&observed, &[], &mut work).unwrap();
    let stopped = continuation(Direction::North, Tick(13));

    assert_eq!(
        rollout_observed(
            &observed,
            &scene,
            &scenario,
            Tick(13),
            stopped,
            RivalProgram::Continue,
            MovementOrder::OwnFirst,
            &mut work,
            &mut Diagnostics::default(),
        )
        .unwrap(),
        None
    );
    assert_eq!(
        search_continuation(
            &observed,
            &scene,
            stopped,
            Tick(13),
            &mut WorkBudget::new(65_536),
            &mut Diagnostics::default(),
        ),
        Err(NoPlan::NoCompletedCandidate)
    );
}

#[test]
fn safe_recovery_retains_the_early_nominal_win_after_full_safety() {
    let observed = two_stage_hazard();
    let scene = TacticalScene::new(
        &observed,
        &confirmed_history(&observed),
        &mut WorkBudget::new(1_000),
    )
    .unwrap();
    let mut work = WorkBudget::new(65_536);
    let scenario = build_scenario(&observed, &[], &mut work).unwrap();
    let result = rollout_observed(
        &observed,
        &scene,
        &scenario,
        Tick(13),
        continuation(Direction::East, Tick(62)),
        RivalProgram::Continue,
        MovementOrder::OwnFirst,
        &mut work,
        &mut Diagnostics::default(),
    )
    .unwrap()
    .unwrap();

    assert!(result.win);
    assert!(work.spent() <= 65_536);
}

#[test]
fn recovery_anchor_charges_all_hazards_and_uses_the_latest_retirement() {
    let observed = two_stage_hazard();
    let scene = TacticalScene::new(
        &observed,
        &confirmed_history(&observed),
        &mut WorkBudget::new(1_000),
    )
    .unwrap();
    assert!(matches!(
        super::foreign_recovery::hazard_anchor(
            &observed,
            &scene,
            Tick(13),
            &mut WorkBudget::new(1),
        ),
        Err(NoPlan::WorkExhausted)
    ));
    let mut exact = WorkBudget::new(2);
    let anchor =
        super::foreign_recovery::hazard_anchor(&observed, &scene, Tick(13), &mut exact).unwrap();
    assert_eq!(exact.spent(), 2);
    assert_eq!(anchor.cell, CellId::new(3, 1));
    assert_eq!(anchor.retire_at, Tick(62));
}

#[test]
fn recovery_retirement_accepts_only_the_inclusive_forecast_horizon() {
    for (remaining_ticks, supported) in [(194, true), (195, false)] {
        let mut parts = two_stage_hazard().into_parts();
        let BombKnowledge::Visible(bombs) = &mut parts.bombs else {
            unreachable!()
        };
        bombs.truncate(1);
        bombs[0].trigger = ObservedBombTrigger::Timed {
            remaining_ticks,
            paused: false,
        };
        let observed = rebuild(parts);
        let scene = TacticalScene::new(
            &observed,
            &confirmed_history(&observed),
            &mut WorkBudget::new(1_000),
        )
        .unwrap();
        let result = super::foreign_recovery::hazard_anchor(
            &observed,
            &scene,
            Tick(13),
            &mut WorkBudget::new(10),
        );
        assert_eq!(result.is_ok(), supported);
    }
}

#[test]
fn earlier_anchor_expiry_keeps_the_route_for_a_later_admitted_hazard() {
    let continuation = EscapeContinuation {
        owner: EntityId(1),
        bomb_cell: CellId::new(3, 1),
        bomb_range: 2,
        placed_at: Tick(1),
        started_at: Tick(13),
        root: Direction::East,
        turn: Direction::East,
        switch_at: Tick(63),
        end_at: Tick(63),
        retire_at: Tick(62),
        expected_detonation: None,
        observed_bomb: None,
        speed: SpeedLevel::Base,
        initial_residual: 0,
    };
    for (remaining_ticks, retained) in [(17, true), (18, false)] {
        let mut parts = observation(15).into_parts();
        let ObservedActor::Visible(rival) = &mut parts.actors[0] else {
            unreachable!()
        };
        parts.bombs = BombKnowledge::Visible(vec![ObservedBomb {
            id: EntityId(41),
            placed_at: Tick(1),
            cell: CellId::new(7, 5),
            owner: rival.id,
            range: 2,
            trigger: ObservedBombTrigger::Timed {
                remaining_ticks,
                paused: false,
            },
            blast: BlastKind::Standard,
            unknown: UnknownBombFacts::ALL,
        }]);
        let observed = rebuild(parts);
        let key = MemoryKey {
            world: observed.parts().world,
            cpu_seat: observed.parts().recipient,
        };
        let mut history = History::new(key);
        history.remember_decision(&Decision {
            proposal: Ok(Proposal {
                intent: Intent::moving(Direction::East),
                hold_ticks: 3,
                execution_tick: Tick(13),
            }),
            continuation: Some(continuation),
            diagnostics: Diagnostics::default(),
        });
        history
            .admitted(OwnAdmission {
                key,
                execution_tick: Tick(13),
                movement: Some(MovementIntent::Direction(Direction::East)),
                bomb_accepted: false,
            })
            .unwrap();
        history
            .observe(&observed, &mut WorkBudget::new(1_000))
            .unwrap();
        assert_eq!(history.continuation().is_some(), retained);
        if retained {
            let renewed = decide(&observed, &history, Tick(16), &mut WorkBudget::new(65_536));
            assert_eq!(renewed.continuation, Some(continuation));
            assert!(renewed.proposal.is_ok());
        }
    }
}
