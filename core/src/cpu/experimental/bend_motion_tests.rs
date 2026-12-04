use std::collections::BTreeSet;
use std::num::NonZeroU32;

use crate::cpu::{MovementIntent, WorkBudget};
use crate::game::{
    ActorInit, Arena, CellId, Direction, EntityId, InputAction, Position, RoundAssignment, SeatId,
    SeatInput, State, Tick, World,
};

use super::TacticalScene;
use super::grace::BombGrace;
use super::model_differential_tests::{base_forecast, rules};
use super::motion::Motion;
use super::pair::{MovementOrder, advance_pair};
use super::tests::{confirmed_history, observation, rebuild};

#[test]
fn perpendicular_turn_matches_real_partial_correction_near_the_rival() {
    let mut parts = observation(12).into_parts();
    let crate::cpu::ObservedActor::Visible(rival) = &mut parts.actors[0] else {
        unreachable!()
    };
    rival.position = Position { x: 4_127, y: 1_536 };
    rival.heading = Direction::West;
    let crate::cpu::ObservedActor::Visible(own) = &mut parts.actors[1] else {
        unreachable!()
    };
    own.position = Position { x: 3_431, y: 1_536 };
    own.heading = Direction::West;
    let observed = rebuild(parts);
    let scene = TacticalScene::new(
        &observed,
        &confirmed_history(&observed),
        &mut WorkBudget::new(1_000),
    )
    .unwrap();
    let forecast = base_forecast(&observed);

    for (round, order) in [(1, MovementOrder::RivalFirst), (2, MovementOrder::OwnFirst)] {
        let mut modeled_own = Motion::own(&scene, scene.own.heading);
        let mut modeled_rival = Motion::rival(&scene, scene.rival.heading, 0);
        let terrain = observed.parts().arena.terrain.clone().try_into().unwrap();
        let arena = Arena::new(
            terrain,
            BTreeSet::new(),
            [CellId::new(1, 1), CellId::new(13, 11)],
        )
        .unwrap();
        let mut real = State::new_at_tick_with_assignment(
            rules(&observed),
            World::new(arena),
            [
                ActorInit {
                    id: EntityId(1),
                    seat: SeatId::One,
                    position: scene.rival.position,
                    heading: scene.rival.heading,
                    speed: scene.rival.speed,
                },
                ActorInit {
                    id: EntityId(2),
                    seat: SeatId::Two,
                    position: scene.own.position,
                    heading: scene.own.heading,
                    speed: scene.own.speed,
                },
            ],
            Tick(12),
            RoundAssignment::new(NonZeroU32::new(round).unwrap()),
        )
        .unwrap();
        real.step(&[SeatInput {
            seat: SeatId::Two,
            action: InputAction::Press(Direction::South),
        }])
        .unwrap();
        for tick in 13..=15 {
            advance_pair(
                &observed,
                &forecast,
                &mut modeled_own,
                &mut modeled_rival,
                MovementIntent::Direction(Direction::South),
                MovementIntent::Stop,
                scene.own.speed,
                scene.rival.speed,
                SeatId::Two,
                SeatId::One,
                Tick(tick),
                BombGrace::default(),
                BombGrace::default(),
                order,
                &mut WorkBudget::new(1_000),
            )
            .unwrap();
            if tick == 13 {
                assert_eq!(modeled_own.position, Position { x: 3_482, y: 1_536 });
            } else {
                real.step(&[]).unwrap();
            }
        }
        assert_eq!(
            modeled_own.position,
            real.actors()[SeatId::Two.index()].position()
        );

        let mut replanned_scene = scene.clone();
        replanned_scene.tick = Tick(15);
        replanned_scene.own.position = modeled_own.position;
        replanned_scene.own.heading = real.actors()[SeatId::Two.index()].heading();
        replanned_scene.rival.position = modeled_rival.position;
        replanned_scene.residual = modeled_own.residual;
        let mut replanned_own = Motion::own(&replanned_scene, replanned_scene.own.heading);
        let mut replanned_rival = Motion::rival(&replanned_scene, replanned_scene.rival.heading, 0);
        advance_pair(
            &observed,
            &forecast,
            &mut replanned_own,
            &mut replanned_rival,
            MovementIntent::Direction(Direction::South),
            MovementIntent::Stop,
            replanned_scene.own.speed,
            replanned_scene.rival.speed,
            SeatId::Two,
            SeatId::One,
            Tick(16),
            BombGrace::default(),
            BombGrace::default(),
            order,
            &mut WorkBudget::new(1_000),
        )
        .unwrap();
        real.step(&[]).unwrap();
        assert_eq!(
            replanned_own.position,
            real.actors()[SeatId::Two.index()].position()
        );
    }
}
