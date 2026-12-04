use std::collections::BTreeSet;

use crate::cpu::{MovementIntent, WorkBudget};
use crate::game::{
    ActorInit, Arena, CellId, Direction, EntityId, InputAction, Position, RoundAssignment, SeatId,
    SeatInput, SpeedLevel, State, Tick, World,
};

use super::TacticalScene;
use super::model_differential_tests::{base_forecast, rules};
use super::motion::Motion;
use super::pair::{MovementOrder, advance_pair};
use super::tests::{confirmed_history, observation, rebuild};

#[test]
fn assisted_first_actor_trace_and_endpoints_match_both_real_priorities() {
    let mut parts = observation(12).into_parts();
    let crate::cpu::ObservedActor::Visible(one) = &mut parts.actors[0] else {
        unreachable!()
    };
    one.position = Position { x: 6_688, y: 7_680 };
    one.heading = Direction::East;
    one.speed = SpeedLevel::Four;
    let crate::cpu::ObservedActor::Visible(two) = &mut parts.actors[1] else {
        unreachable!()
    };
    two.position = Position {
        y: Position::center(CellId::new(8, 7)).y + 32,
        ..Position::center(CellId::new(8, 7))
    };
    two.heading = Direction::North;
    two.speed = SpeedLevel::Four;
    let observed = rebuild(parts);
    let history = confirmed_history(&observed);
    let scene = TacticalScene::new(&observed, &history, &mut WorkBudget::new(100)).unwrap();
    let forecast = base_forecast(&observed);

    for (round, order) in [(1, MovementOrder::RivalFirst), (2, MovementOrder::OwnFirst)] {
        let mut own = Motion::own(&scene, scene.own.heading);
        let mut rival = Motion::rival(&scene, scene.rival.heading, 0);
        let (own_trace, rival_trace) = advance_pair(
            &observed,
            &forecast,
            &mut own,
            &mut rival,
            MovementIntent::Direction(Direction::West),
            MovementIntent::Direction(Direction::North),
            scene.own.speed,
            scene.rival.speed,
            SeatId::Two,
            SeatId::One,
            Tick(13),
            super::grace::BombGrace::default(),
            super::grace::BombGrace::default(),
            order,
            &mut WorkBudget::new(1_000),
        )
        .unwrap();
        let first = match order {
            MovementOrder::RivalFirst => &rival_trace,
            MovementOrder::OwnFirst => &own_trace,
        };
        assert_eq!(first.len(), 2);

        let terrain: [crate::game::Terrain; crate::game::arena::ARENA_CELL_COUNT] =
            observed.parts().arena.terrain.clone().try_into().unwrap();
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
            RoundAssignment::new(std::num::NonZeroU32::new(round).unwrap()),
        )
        .unwrap();
        real.step(&[
            SeatInput {
                seat: SeatId::One,
                action: InputAction::Press(Direction::North),
            },
            SeatInput {
                seat: SeatId::Two,
                action: InputAction::Press(Direction::West),
            },
        ])
        .unwrap();
        assert_eq!(rival.position, real.actors()[0].position());
        assert_eq!(own.position, real.actors()[1].position());
    }
}
