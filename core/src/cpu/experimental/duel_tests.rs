use crate::cpu::forecast::scenario::{PhaseTimeline, ScenarioFlame};
use std::collections::{BTreeMap, BTreeSet};

use crate::cpu::{MovementIntent, ObservedActor, ObservedPickup, WorkBudget};
use crate::game::{
    ActorInit, Arena, CellId, Direction, InputAction, PickupKind, Position, RoundAssignment,
    SeatId, SeatInput, SpeedLevel, State, Tick, World,
};

use super::TacticalScene;
use super::duel::DuelMotion;
use super::model_differential_tests::base_forecast;
use super::pair::MovementOrder;
use super::tests::{confirmed_history, observation, rebuild};

#[test]
fn death_update_keeps_reservation_but_dead_actor_is_absent_next_update() {
    let mut parts = observation(12).into_parts();
    for actor in &mut parts.actors {
        let ObservedActor::Visible(actor) = actor else {
            unreachable!()
        };
        actor.speed = SpeedLevel::Four;
        actor.position = if actor.seat == parts.recipient {
            Position { x: 6_464, y: 5_632 }
        } else {
            Position { x: 5_824, y: 5_632 }
        };
    }
    let observed = rebuild(parts);
    let history = confirmed_history(&observed);
    let scene = TacticalScene::new(&observed, &history, &mut WorkBudget::new(100)).unwrap();
    let hazards = base_forecast(&observed);
    let timeline = PhaseTimeline::for_test(&[ScenarioFlame {
        cell: CellId::new(6, 5),
        birth: Tick(12),
        expiry: Some(Tick(20)),
    }]);
    let mut duel = DuelMotion::new(&scene, 0);
    let rival_before = duel.rival.position;
    duel.step(
        &observed,
        &hazards,
        &timeline,
        &scene,
        MovementIntent::Direction(Direction::West),
        MovementIntent::Direction(Direction::East),
        MovementOrder::OwnFirst,
        Tick(13),
        &mut WorkBudget::new(1_000),
    )
    .unwrap();
    assert!(!duel.own_alive);
    assert!(duel.rival_alive);
    assert_eq!(duel.rival.position, rival_before);

    duel.step(
        &observed,
        &hazards,
        &timeline,
        &scene,
        MovementIntent::Stop,
        MovementIntent::Direction(Direction::East),
        MovementOrder::OwnFirst,
        Tick(14),
        &mut WorkBudget::new(1_000),
    )
    .unwrap();
    assert!(duel.rival.position.x > rival_before.x);
}

#[test]
fn both_public_speed_collectors_match_real_next_update_motion() {
    let mut parts = observation(12).into_parts();
    let cells = [CellId::new(1, 1), CellId::new(7, 7)];
    parts.pickups = cells
        .map(|cell| ObservedPickup {
            cell,
            kind: PickupKind::MovementSpeed,
        })
        .to_vec();
    let observed = rebuild(parts);
    let history = confirmed_history(&observed);
    let scene = TacticalScene::new(&observed, &history, &mut WorkBudget::new(100)).unwrap();
    let forecast = base_forecast(&observed);
    let timeline = PhaseTimeline::for_test(&[]);
    let mut duel = DuelMotion::new(&scene, 0);
    duel.step(
        &observed,
        &forecast,
        &timeline,
        &scene,
        MovementIntent::Stop,
        MovementIntent::Stop,
        MovementOrder::OwnFirst,
        Tick(13),
        &mut WorkBudget::new(2_000),
    )
    .unwrap();
    duel.step(
        &observed,
        &forecast,
        &timeline,
        &scene,
        MovementIntent::Direction(Direction::East),
        MovementIntent::Direction(Direction::East),
        MovementOrder::OwnFirst,
        Tick(14),
        &mut WorkBudget::new(2_000),
    )
    .unwrap();

    let terrain: [crate::game::Terrain; crate::game::arena::ARENA_CELL_COUNT] =
        observed.parts().arena.terrain.clone().try_into().unwrap();
    let arena = Arena::new(terrain, BTreeSet::new(), [cells[0], CellId::new(13, 11)]).unwrap();
    let pickups = cells
        .into_iter()
        .map(|cell| (cell, PickupKind::MovementSpeed))
        .collect();
    let world = World::with_pickups(arena, BTreeMap::new(), BTreeMap::new(), pickups).unwrap();
    let actors = observed
        .parts()
        .actors
        .iter()
        .filter_map(|actor| match actor {
            ObservedActor::Visible(actor) => Some(ActorInit {
                id: actor.id,
                seat: actor.seat,
                position: actor.position,
                heading: actor.heading,
                speed: actor.speed,
            }),
            _ => None,
        })
        .collect::<Vec<_>>();
    let mut real = State::new_at_tick(
        super::model_differential_tests::rules(&observed),
        world,
        actors,
        Tick(12),
    )
    .unwrap();
    real.step(&[]).unwrap();
    real.step(&[
        SeatInput {
            seat: SeatId::One,
            action: InputAction::Press(Direction::East),
        },
        SeatInput {
            seat: SeatId::Two,
            action: InputAction::Press(Direction::East),
        },
    ])
    .unwrap();
    assert_eq!(duel.rival.position, real.actors()[0].position());
    assert_eq!(duel.own.position, real.actors()[1].position());
}

#[test]
fn newly_born_flame_removes_a_visible_pickup_before_collection() {
    let mut parts = observation(12).into_parts();
    parts.pickups.push(ObservedPickup {
        cell: CellId::new(6, 6),
        kind: PickupKind::BlastRange,
    });
    let observed = rebuild(parts);
    let history = confirmed_history(&observed);
    let scene = TacticalScene::new(&observed, &history, &mut WorkBudget::new(100)).unwrap();
    let forecast = base_forecast(&observed);
    let timeline = PhaseTimeline::for_test(&[ScenarioFlame {
        cell: CellId::new(6, 6),
        birth: Tick(13),
        expiry: Some(Tick(43)),
    }]);
    let mut duel = DuelMotion::new(&scene, 0);
    duel.step(
        &observed,
        &forecast,
        &timeline,
        &scene,
        MovementIntent::Stop,
        MovementIntent::Stop,
        MovementOrder::OwnFirst,
        Tick(13),
        &mut WorkBudget::new(2_000),
    )
    .unwrap();
    assert_eq!(duel.remaining_pickups(), 0);
}

#[test]
fn closest_and_tied_pickup_claims_match_both_real_priority_orders() {
    let cell = CellId::new(5, 5);
    let center = Position::center(cell);
    for (round, order) in [(1, MovementOrder::RivalFirst), (2, MovementOrder::OwnFirst)] {
        for (rival_dx, own_dx, expected_own) in [
            (-200, 50, true),
            (-100, 100, order == MovementOrder::OwnFirst),
        ] {
            let mut parts = observation(12).into_parts();
            let ObservedActor::Visible(rival) = &mut parts.actors[0] else {
                unreachable!()
            };
            rival.position = Position {
                x: center.x + rival_dx,
                y: center.y,
            };
            let ObservedActor::Visible(own) = &mut parts.actors[1] else {
                unreachable!()
            };
            own.position = Position {
                x: center.x + own_dx,
                y: center.y,
            };
            parts.pickups.push(ObservedPickup {
                cell,
                kind: PickupKind::BlastRange,
            });
            let observed = rebuild(parts);
            let history = confirmed_history(&observed);
            let scene = TacticalScene::new(&observed, &history, &mut WorkBudget::new(100)).unwrap();
            let forecast = base_forecast(&observed);
            let mut duel = DuelMotion::new(&scene, 0);
            duel.step(
                &observed,
                &forecast,
                &PhaseTimeline::for_test(&[]),
                &scene,
                MovementIntent::Stop,
                MovementIntent::Stop,
                order,
                Tick(13),
                &mut WorkBudget::new(2_000),
            )
            .unwrap();

            let terrain: [crate::game::Terrain; crate::game::arena::ARENA_CELL_COUNT] =
                observed.parts().arena.terrain.clone().try_into().unwrap();
            let arena = Arena::new(
                terrain,
                BTreeSet::new(),
                [CellId::new(1, 1), CellId::new(13, 11)],
            )
            .unwrap();
            let world = World::with_pickups(
                arena,
                BTreeMap::new(),
                BTreeMap::new(),
                [(cell, PickupKind::BlastRange)].into_iter().collect(),
            )
            .unwrap();
            let actors = observed
                .parts()
                .actors
                .iter()
                .filter_map(|actor| match actor {
                    ObservedActor::Visible(actor) => Some(ActorInit {
                        id: actor.id,
                        seat: actor.seat,
                        position: actor.position,
                        heading: actor.heading,
                        speed: actor.speed,
                    }),
                    _ => None,
                })
                .collect::<Vec<_>>();
            let mut real = State::new_at_tick_with_assignment(
                crate::game::RulesConfig::classic_v2(),
                world,
                actors,
                Tick(12),
                RoundAssignment::new(std::num::NonZeroU32::new(round).unwrap()),
            )
            .unwrap();
            real.step(&[]).unwrap();
            assert_eq!(duel.rival_range, real.actors()[0].bomb_range());
            assert_eq!(duel.own_range, real.actors()[1].bomb_range());
            assert_eq!(duel.own_range, 2 + u16::from(expected_own));
            assert_eq!(duel.rival_range, 2 + u16::from(!expected_own));
        }
    }
}
