use std::collections::BTreeSet;

use crate::cpu::{ManualIntent, MovementIntent, WorkBudget};
use crate::game::{
    ActorInit, Arena, BombTrigger, CellId, Direction, EntityId, InputAction, PickupKind, Position,
    SeatId, SeatInput, State, Tick, World,
};

use super::foreign_escape_tests::observe;
use super::program::retreat_direction;
use super::tests::{confirmed_history, observation};
use super::{OwnAdmission, decide};

const OWN: SeatId = SeatId::Two;
const RIVAL: SeatId = SeatId::One;

#[test]
fn three_bomb_publication_renews_the_validated_owned_escape_and_survives() {
    let mut controller = fixture(true);
    let mut observed = observe(&controller, OWN);
    let mut history = confirmed_history(&observed);
    let mut plant = None;

    while controller.tick() < Tick(30) {
        let execution_tick = Tick(controller.tick().0 + 1);
        let decision = decide(
            &observed,
            &history,
            execution_tick,
            &mut WorkBudget::new(65_536),
        );
        let proposal = decision.proposal.expect("recovery remains executable");
        history.remember_decision(&decision);
        history
            .admitted(OwnAdmission {
                key: history.key(),
                execution_tick,
                movement: Some(proposal.intent.movement),
                bomb_accepted: proposal.intent.manual == Some(ManualIntent::Bomb),
            })
            .unwrap();
        if proposal.intent.manual == Some(ManualIntent::Bomb) {
            let continuation = decision.continuation.expect("completed replacement plant");
            let mut work = WorkBudget::new(1_000);
            let scene = super::TacticalScene::new(&observed, &history, &mut work).unwrap();
            let retreat = retreat_direction(
                &observed,
                scene.own.position,
                scene.rival.position,
                &mut work,
            )
            .unwrap();
            plant = Some((
                execution_tick,
                proposal.intent.movement,
                continuation,
                retreat,
                controller.clone(),
            ));
        }
        let rival = plant
            .as_ref()
            .map(|(tick, _, _, retreat, _)| (*tick, *retreat));
        apply_three(
            &mut controller,
            proposal.intent.movement,
            proposal.intent.manual == Some(ManualIntent::Bomb),
            rival,
        );
        observed = observe(&controller, OWN);
        history
            .observe(&observed, &mut WorkBudget::new(1_000))
            .unwrap();
        if plant.is_some() {
            break;
        }
    }

    let (plant_tick, plant_movement, continuation, retreat, mut committed) =
        plant.expect("historical owned recovery yields a completed canonical plant");
    assert!(plant_tick > Tick(13));
    apply_three(
        &mut committed,
        plant_movement,
        true,
        Some((plant_tick, retreat)),
    );
    assert_eq!(controller.world().bombs().len(), 3);
    assert_eq!(committed.world().bombs().len(), 3);
    for owner in [EntityId(1), EntityId(2)] {
        assert!(
            controller
                .world()
                .bombs()
                .values()
                .any(|bomb| { bomb.owner() == owner && bomb.placed_at() == plant_tick })
        );
    }

    let renewal_tick = Tick(controller.tick().0 + 1);
    let renewal = decide(
        &observed,
        &history,
        renewal_tick,
        &mut WorkBudget::new(65_536),
    );
    let renewed = renewal
        .proposal
        .expect("three observed bombs renew the validated commitment");
    assert_eq!(renewal.continuation, Some(continuation));
    history.remember_decision(&renewal);
    assert_eq!(history.continuation(), Some(continuation));
    history
        .admitted(OwnAdmission {
            key: history.key(),
            execution_tick: renewal_tick,
            movement: Some(renewed.intent.movement),
            bomb_accepted: false,
        })
        .unwrap();
    apply_three(
        &mut controller,
        renewed.intent.movement,
        false,
        Some((plant_tick, retreat)),
    );
    observed = observe(&controller, OWN);
    history
        .observe(&observed, &mut WorkBudget::new(1_000))
        .unwrap();

    while controller.result().is_none() && controller.tick() < Tick(230) {
        let execution_tick = Tick(controller.tick().0 + 1);
        let decision = decide(
            &observed,
            &history,
            execution_tick,
            &mut WorkBudget::new(65_536),
        );
        history.remember_decision(&decision);
        let movement = decision
            .proposal
            .expect("retained commitment stays executable")
            .intent
            .movement;
        history
            .admitted(OwnAdmission {
                key: history.key(),
                execution_tick,
                movement: Some(movement),
                bomb_accepted: false,
            })
            .unwrap();
        apply_three(
            &mut controller,
            movement,
            false,
            Some((plant_tick, retreat)),
        );
        if controller.result().is_some() {
            break;
        }
        observed = observe(&controller, OWN);
        history
            .observe(&observed, &mut WorkBudget::new(1_000))
            .unwrap();
    }

    while committed.result().is_none() && committed.tick() < Tick(230) {
        let execution_tick = Tick(committed.tick().0 + 1);
        apply_three(
            &mut committed,
            continuation.movement_at(execution_tick),
            false,
            Some((plant_tick, retreat)),
        );
    }
    assert!(controller.actors()[OWN.index()].alive());
    assert!(committed.actors()[OWN.index()].alive());
    let retired_at = Tick(plant_tick.0 + 180 + 30);
    assert!(controller.tick() >= retired_at);
    assert!(committed.tick() >= retired_at);
    assert!(controller.world().bombs().is_empty());
    let retired = observe(&controller, OWN);
    assert!(retired.parts().flames.is_empty());
}

#[test]
fn first_plant_publication_can_mint_the_counter_grace_without_prior_recovery() {
    let mut state = fixture(false);
    let observed = observe(&state, OWN);
    let mut history = confirmed_history(&observed);
    let first = decide(&observed, &history, Tick(13), &mut WorkBudget::new(65_536));
    let proposal = first.proposal.unwrap();
    assert_eq!(proposal.intent.manual, Some(ManualIntent::Bomb));
    let mut work = WorkBudget::new(1_000);
    let scene = super::TacticalScene::new(&observed, &history, &mut work).unwrap();
    let retreat = retreat_direction(
        &observed,
        scene.own.position,
        scene.rival.position,
        &mut work,
    )
    .unwrap();
    history.remember_decision(&first);
    history
        .admitted(OwnAdmission {
            key: history.key(),
            execution_tick: Tick(13),
            movement: Some(proposal.intent.movement),
            bomb_accepted: true,
        })
        .unwrap();
    apply_three(
        &mut state,
        proposal.intent.movement,
        true,
        Some((Tick(13), retreat)),
    );
    let published = observe(&state, OWN);
    history
        .observe(&published, &mut WorkBudget::new(1_000))
        .unwrap();
    assert!(history.rival_origin_grace(Tick(15)).is_some());
}

fn fixture(old_owned_bomb: bool) -> State {
    let template = observation(11);
    let terrain = template.parts().arena.terrain.clone().try_into().unwrap();
    let arena = Arena::new(
        terrain,
        BTreeSet::from([CellId::new(8, 7)]),
        [CellId::new(1, 1), CellId::new(13, 11)],
    )
    .unwrap();
    let mut state = State::new_at_tick(
        super::model_differential_tests::rules(&template),
        World::new(arena),
        [
            actor(1, RIVAL, CellId::new(1, 1), Direction::East),
            actor(2, OWN, CellId::new(7, 7), Direction::West),
        ],
        Tick(11),
    )
    .unwrap();
    state.insert_test_pickup(CellId::new(7, 7), PickupKind::BombCapacity);
    state.step(&[]).unwrap();
    state.set_test_actor_pose(OWN, Position::center(CellId::new(7, 7)), Direction::West);
    state.set_test_actor_pose(RIVAL, Position::center(CellId::new(1, 1)), Direction::East);
    if old_owned_bomb {
        state
            .insert_test_bomb(
                EntityId(40),
                CellId::new(2, 2),
                EntityId(2),
                2,
                Tick(1),
                BombTrigger::Timed {
                    detonates_at: Tick(181),
                },
            )
            .unwrap();
    }
    state
}

fn actor(id: u32, seat: SeatId, cell: CellId, heading: Direction) -> ActorInit {
    ActorInit {
        id: EntityId(id),
        seat,
        position: Position::center(cell),
        heading,
        speed: crate::game::SpeedLevel::Base,
    }
}

fn apply_three(
    state: &mut State,
    own_movement: MovementIntent,
    own_bomb: bool,
    rival: Option<(Tick, Direction)>,
) {
    for offset in 0..3 {
        if state.result().is_some() {
            return;
        }
        let next = Tick(state.tick().0 + 1);
        let mut inputs = Vec::new();
        if offset == 0 {
            inputs.push(SeatInput {
                seat: OWN,
                action: match own_movement {
                    MovementIntent::Direction(direction) => InputAction::Press(direction),
                    MovementIntent::Stop => InputAction::Clear,
                },
            });
            if own_bomb {
                inputs.push(SeatInput {
                    seat: OWN,
                    action: InputAction::PlaceBomb,
                });
            }
        }
        if let Some((plant, retreat)) = rival {
            if next == plant {
                inputs.push(SeatInput {
                    seat: RIVAL,
                    action: InputAction::Press(Direction::East),
                });
                inputs.push(SeatInput {
                    seat: RIVAL,
                    action: InputAction::PlaceBomb,
                });
            } else if next == Tick(plant.0 + 1) {
                inputs.push(SeatInput {
                    seat: RIVAL,
                    action: InputAction::Clear,
                });
                inputs.push(SeatInput {
                    seat: RIVAL,
                    action: InputAction::Press(retreat),
                });
            } else if next == Tick(plant.0 + 61) {
                inputs.push(SeatInput {
                    seat: RIVAL,
                    action: InputAction::Clear,
                });
            }
        }
        state.step(&inputs).unwrap();
    }
}
