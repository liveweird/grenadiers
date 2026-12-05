use crate::cpu::{
    BombKnowledge, ManualIntent, ObservedActor, ObservedBomb, ObservedBombTrigger,
    UnknownBombFacts, WorkBudget,
};
use crate::game::{BlastKind, CellId, EntityId, Tick};

use super::navigation::StrategicGoal;
use super::scene::TacticalScene;
use super::tests::{confirmed_history, observation, rebuild};
use super::{Diagnostics, OwnAdmission, RenewalDiagnostic, SelectionKind, decide};

pub(super) fn occupied() -> crate::cpu::Observation {
    let mut parts = observation(12).into_parts();
    let ObservedActor::Visible(rival) = &mut parts.actors[0] else {
        unreachable!()
    };
    rival.bomb_capacity = 2;
    rival.live_bomb_count = 1;
    parts.bombs = BombKnowledge::Visible(vec![ObservedBomb {
        id: EntityId(40),
        placed_at: Tick(1),
        cell: CellId::new(2, 2),
        owner: rival.id,
        range: 2,
        trigger: ObservedBombTrigger::Timed {
            remaining_ticks: 169,
            paused: false,
        },
        blast: BlastKind::Standard,
        unknown: UnknownBombFacts::ALL,
    }]);
    parts.arena.blocks.push(CellId::new(8, 7));
    rebuild(parts)
}

#[test]
fn a_new_foreign_hazard_preserves_a_bound_action_within_the_shared_budget() {
    let observed = occupied();
    let mut work = WorkBudget::new(65_536);
    let decision = decide(
        &observed,
        &confirmed_history(&observed),
        Tick(13),
        &mut work,
    );
    let proposal = decision.proposal.expect("supported occupied board");
    assert_eq!(proposal.execution_tick, Tick(13));
    assert!(
        decision.continuation.is_some(),
        "plant escape must remain executable"
    );
    assert!(work.spent() <= 65_536);
}

#[test]
fn a_foreign_escape_can_yield_to_a_fully_completed_plant() {
    let observed = occupied();
    let mut work = WorkBudget::new(65_536);
    let scene = TacticalScene::new(&observed, &confirmed_history(&observed), &mut work).unwrap();
    let goal = StrategicGoal::select(&observed, &scene, &mut work).unwrap();
    let recovered = super::foreign_recovery::search_observed(
        &observed,
        &scene,
        Tick(13),
        goal,
        &mut work,
        &mut Diagnostics::default(),
    )
    .unwrap();
    let continuation = recovered.continuation.expect("observed-hazard program");
    let (proposal, replacement, diagnostics) = super::search::search(
        &observed,
        &scene,
        Tick(13),
        Some(continuation),
        &mut WorkBudget::new(65_536),
    );
    assert_eq!(proposal.unwrap().intent.manual, Some(ManualIntent::Bomb));
    assert_eq!(diagnostics.renewal, RenewalDiagnostic::Accepted);
    assert_eq!(
        diagnostics.selected.unwrap().kind,
        SelectionKind::FreshTimedPlant
    );
    let replacement = replacement.expect("replacement plant program");
    assert_eq!(replacement.placed_at, replacement.started_at);
}

#[test]
fn unsupported_existing_own_bombs_keep_movement_recovery() {
    let mut parts = occupied().into_parts();
    let BombKnowledge::Visible(bombs) = &mut parts.bombs else {
        unreachable!()
    };
    bombs[0].owner = EntityId(2);
    for actor in &mut parts.actors {
        let ObservedActor::Visible(actor) = actor else {
            unreachable!()
        };
        actor.live_bomb_count = u16::from(actor.id == EntityId(2));
    }
    let observed = rebuild(parts);
    let decision = decide(
        &observed,
        &confirmed_history(&observed),
        Tick(13),
        &mut WorkBudget::new(65_536),
    );
    assert!(decision.proposal.unwrap().intent.manual.is_none());
    let selected = decision
        .diagnostics
        .selected
        .expect("selected observed recovery snapshot");
    assert_eq!(selected.kind, SelectionKind::ObservedRecovery);
    assert_eq!(
        selected.bomb.and_then(|bomb| bomb.confirmed_id),
        Some(EntityId(40))
    );
    assert_eq!(
        selected.bomb.and_then(|bomb| bomb.requested_detonation),
        None
    );
}

#[test]
fn nonoverlapping_owned_bomb_with_spare_capacity_can_complete_a_new_plant() {
    let mut parts = occupied().into_parts();
    let own_id = parts.actors[1].id();
    let BombKnowledge::Visible(bombs) = &mut parts.bombs else {
        unreachable!()
    };
    bombs[0].owner = own_id;
    let ObservedActor::Visible(rival) = &mut parts.actors[0] else {
        unreachable!()
    };
    rival.live_bomb_count = 0;
    let ObservedActor::Visible(own) = &mut parts.actors[1] else {
        unreachable!()
    };
    own.bomb_capacity = 2;
    own.live_bomb_count = 1;
    let observed = rebuild(parts);

    let decision = decide(
        &observed,
        &confirmed_history(&observed),
        Tick(13),
        &mut WorkBudget::new(65_536),
    );
    assert_eq!(decision.proposal.unwrap().intent.manual, None);
    let continuation = decision.continuation.expect("owned-hazard recovery");
    let mut setup = WorkBudget::new(1_000);
    let scene = TacticalScene::new(&observed, &confirmed_history(&observed), &mut setup).unwrap();
    let (replacement, rebound, _) = super::search::search(
        &observed,
        &scene,
        Tick(13),
        Some(continuation),
        &mut WorkBudget::new(65_536),
    );
    assert_eq!(replacement.unwrap().intent.manual, Some(ManualIntent::Bomb));
    assert_eq!(rebound.unwrap().placed_at, Tick(13));
    assert!(decision.diagnostics.work_spent <= 65_536);
}

#[test]
fn overlapping_owned_bomb_cannot_recover_by_inventing_origin_grace() {
    let mut parts = occupied().into_parts();
    let own_id = parts.actors[1].id();
    let ObservedActor::Visible(own) = &parts.actors[1] else {
        unreachable!()
    };
    let own_cell = own.position.cell().unwrap();
    let BombKnowledge::Visible(bombs) = &mut parts.bombs else {
        unreachable!()
    };
    bombs[0].owner = own_id;
    bombs[0].cell = own_cell;
    let ObservedActor::Visible(rival) = &mut parts.actors[0] else {
        unreachable!()
    };
    rival.live_bomb_count = 0;
    let ObservedActor::Visible(own) = &mut parts.actors[1] else {
        unreachable!()
    };
    own.bomb_capacity = 2;
    own.live_bomb_count = 1;
    let observed = rebuild(parts);
    let history = confirmed_history(&observed);
    let mut measured = WorkBudget::new(1_000);
    let scene = TacticalScene::new(&observed, &history, &mut measured).unwrap();
    assert!(scene.observed_owned_bomb);
    let exact = measured.spent();
    let mut empty_parts = observed.parts().clone();
    empty_parts.bombs = BombKnowledge::Visible(Vec::new());
    let ObservedActor::Visible(empty_own) = &mut empty_parts.actors[1] else {
        unreachable!()
    };
    empty_own.live_bomb_count = 0;
    let empty = rebuild(empty_parts);
    let empty_history = confirmed_history(&empty);
    let mut empty_work = WorkBudget::new(1_000);
    TacticalScene::new(&empty, &empty_history, &mut empty_work).unwrap();
    assert_eq!(
        exact,
        empty_work.spent() + 5,
        "three bomb scans plus both actor-overlap checks"
    );
    assert!(matches!(
        TacticalScene::new(
            &observed,
            &history,
            &mut WorkBudget::new(exact.saturating_sub(1)),
        ),
        Err(super::scene::SceneError::WorkExhausted)
    ));
    let mut boundary = WorkBudget::new(exact);
    assert!(TacticalScene::new(&observed, &history, &mut boundary).is_ok());
    assert_eq!(boundary.spent(), exact);

    assert_eq!(
        decide(&observed, &history, Tick(13), &mut WorkBudget::new(65_536),).proposal,
        Err(super::NoPlan::UnsupportedScene)
    );
}

#[test]
fn joint_search_exhaustion_preserves_an_already_validated_escape() {
    let observed = occupied();
    let mut setup = WorkBudget::new(65_536);
    let scene = TacticalScene::new(&observed, &confirmed_history(&observed), &mut setup).unwrap();
    let goal = StrategicGoal::select(&observed, &scene, &mut setup).unwrap();
    let continuation = super::foreign_recovery::search_observed(
        &observed,
        &scene,
        Tick(13),
        goal,
        &mut setup,
        &mut Diagnostics::default(),
    )
    .unwrap()
    .continuation
    .unwrap();
    let mut proof = WorkBudget::new(65_536);
    let expected = super::recovery::search_continuation(
        &observed,
        &scene,
        continuation,
        Tick(13),
        &mut proof,
        &mut Diagnostics::default(),
    )
    .unwrap();
    let allowance = proof.spent() + 1;
    let mut work = WorkBudget::new(allowance);
    let (proposal, retained, diagnostics) =
        super::search::search(&observed, &scene, Tick(13), Some(continuation), &mut work);
    assert_eq!(proposal, Ok(expected));
    assert_eq!(retained, Some(continuation));
    assert!(diagnostics.completed_candidates >= 1);
    assert_eq!(diagnostics.renewal, RenewalDiagnostic::Accepted);
    assert_eq!(
        diagnostics.selected.unwrap().kind,
        SelectionKind::RetainedEscape
    );
    assert!(work.spent() <= allowance);
}

#[test]
fn occupied_plant_redecides_through_real_detonation_and_flame_expiry() {
    use crate::cpu::MovementIntent;
    use crate::game::{
        ActorInit, Arena, BombTrigger, Direction, InputAction, Position, SeatId, SeatInput, State,
        World,
    };
    let template = occupied();
    let arena = Arena::new(
        template.parts().arena.terrain.clone().try_into().unwrap(),
        template.parts().arena.blocks.iter().copied().collect(),
        [CellId::new(1, 1), CellId::new(13, 11)],
    )
    .unwrap();
    let actor = |id, seat, cell, heading| ActorInit {
        id: EntityId(id),
        seat,
        position: Position::center(cell),
        heading,
        speed: crate::game::SpeedLevel::Base,
    };
    let mut real = State::new_at_tick(
        super::model_differential_tests::rules(&template),
        World::new(arena),
        [
            actor(1, SeatId::One, CellId::new(1, 1), Direction::East),
            actor(2, SeatId::Two, CellId::new(7, 7), Direction::West),
        ],
        Tick(12),
    )
    .unwrap();
    real.insert_test_bomb(
        EntityId(40),
        CellId::new(2, 2),
        EntityId(1),
        2,
        Tick(1),
        BombTrigger::Timed {
            detonates_at: Tick(181),
        },
    )
    .unwrap();
    let mut observed = super::foreign_escape_tests::observe(&real, SeatId::Two);
    let mut history = confirmed_history(&observed);
    let mut plants = 0;
    let mut expire_at = Tick(30);
    while real.tick() < expire_at {
        let execution_tick = Tick(real.tick().0 + 1);
        let decision = decide(
            &observed,
            &history,
            execution_tick,
            &mut WorkBudget::new(65_536),
        );
        let proposal = decision
            .proposal
            .expect("admitted occupied escape remains executable");
        history.remember_decision(&decision);
        let plant = proposal.intent.manual == Some(ManualIntent::Bomb);
        plants += usize::from(plant);
        if plant {
            assert!(
                execution_tick <= Tick(25),
                "useful planting must follow recovery promptly"
            );
            expire_at = Tick(execution_tick.0 + 210);
        }
        history
            .admitted(OwnAdmission {
                key: history.key(),
                execution_tick,
                movement: Some(proposal.intent.movement),
                bomb_accepted: plant,
            })
            .unwrap();
        for offset in 0..3 {
            let mut inputs = vec![SeatInput {
                seat: SeatId::One,
                action: InputAction::Clear,
            }];
            if offset == 0 {
                inputs.push(SeatInput {
                    seat: SeatId::Two,
                    action: match proposal.intent.movement {
                        MovementIntent::Direction(direction) => InputAction::Press(direction),
                        MovementIntent::Stop => InputAction::Clear,
                    },
                });
                if plant {
                    inputs.push(SeatInput {
                        seat: SeatId::Two,
                        action: InputAction::PlaceBomb,
                    });
                }
            }
            real.step(&inputs).unwrap();
            if offset == 0 && plant {
                assert!(
                    real.world().bombs().values().any(|bomb| {
                        bomb.owner() == EntityId(2) && bomb.placed_at() == execution_tick
                    }),
                    "the admitted request must produce the modeled owned bomb"
                );
            }
            assert!(real.actors()[SeatId::Two.index()].alive());
            if real.tick() >= expire_at {
                break;
            }
        }
        observed = super::foreign_escape_tests::observe(&real, SeatId::Two);
        history
            .observe(&observed, &mut WorkBudget::new(8_192))
            .unwrap();
    }
    assert_eq!(plants, 1);
    assert!(real.world().bombs().is_empty());
    assert!(real.public_view().flames.is_empty());
}
