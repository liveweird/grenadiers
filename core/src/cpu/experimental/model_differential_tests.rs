use std::collections::BTreeSet;

use crate::cpu::forecast::{
    ForecastLimits, HypotheticalPlacement, ObservedHazardMemory, TickWindow, forecast,
};
use crate::cpu::{MovementIntent, ObservedBomb, ObservedBombTrigger, UnknownBombFacts, WorkBudget};
use crate::game::player_collision::PlayerObstacle;
use crate::game::{
    ActorInit, Arena, BlastKind, CellId, Direction, EntityId, InputAction, MovementSegment,
    RulesConfig, SeatId, SeatInput, State, Tick, World,
};
use crate::room::{RespawnLairConfig, SpikePitConfig};

use super::motion::Motion;
use super::pair::{MovementOrder, advance_pair};
use super::tests::{confirmed_history, observation, rebuild};
use super::*;

pub(super) fn rules(observed: &crate::cpu::Observation) -> RulesConfig {
    RulesConfig::environment_v10(
        observed.parts().rules.settings,
        crate::game::StormCloudConfig::Disabled,
        RespawnLairConfig::Disabled,
        SpikePitConfig::Disabled,
    )
    .with_punch_activation_policy(crate::game::PunchActivationPolicy::ContactV2)
}

fn state(observed: &crate::cpu::Observation) -> State {
    let terrain: [crate::game::Terrain; crate::game::arena::ARENA_CELL_COUNT] =
        observed.parts().arena.terrain.clone().try_into().unwrap();
    let arena = Arena::new(
        terrain,
        observed.parts().arena.blocks.iter().copied().collect(),
        [CellId::new(1, 1), CellId::new(13, 11)],
    )
    .unwrap();
    let actors = observed
        .parts()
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
    State::new_at_tick(
        rules(observed),
        World::new(arena),
        actors,
        observed.parts().tick,
    )
    .unwrap()
}

pub(super) fn base_forecast(
    observed: &crate::cpu::Observation,
) -> crate::cpu::forecast::HazardForecast {
    let key = crate::cpu::MemoryKey {
        world: observed.parts().world,
        cpu_seat: observed.parts().recipient,
    };
    let mut memory = ObservedHazardMemory::new(key);
    memory.observe(observed).unwrap();
    forecast(
        observed,
        &memory,
        None,
        ForecastLimits {
            horizon_ticks: 256,
            max_intervals_per_cell: 32,
        },
        &mut WorkBudget::new(65_536),
    )
    .unwrap()
}

#[test]
fn fixed_point_straight_motion_matches_one_real_rules10_update() {
    let observed = observation(12);
    let history = confirmed_history(&observed);
    let scene = TacticalScene::new(&observed, &history, &mut WorkBudget::new(100)).unwrap();
    let forecast = base_forecast(&observed);
    let mut model = Motion::own(&scene, scene.own.heading);
    let rival = MovementSegment::new(scene.rival.position, scene.rival.position);
    let obstacles = [PlayerObstacle {
        seat: SeatId::One,
        segment: rival,
    }];
    model
        .advance(
            &observed,
            &forecast,
            MovementIntent::Direction(Direction::East),
            scene.own.speed,
            SeatId::Two,
            &obstacles,
            Tick(13),
            super::grace::BombGrace::default(),
            &mut WorkBudget::new(1_000),
        )
        .unwrap();

    let mut real = state(&observed);
    real.step(&[SeatInput {
        seat: SeatId::Two,
        action: InputAction::Press(Direction::East),
    }])
    .unwrap();
    assert_eq!(model.position, real.actors()[1].position());
}

#[test]
fn hypothetical_standard_blast_matches_real_block_and_flame_deadlines() {
    let origin = CellId::new(7, 7);
    let block = CellId::new(8, 7);
    let mut parts = observation(12).into_parts();
    parts.arena.blocks.push(block);
    let observed = rebuild(parts);
    let key = crate::cpu::MemoryKey {
        world: observed.parts().world,
        cpu_seat: observed.parts().recipient,
    };
    let mut memory = ObservedHazardMemory::new(key);
    memory.observe(&observed).unwrap();
    let predicted = forecast(
        &observed,
        &memory,
        Some(HypotheticalPlacement {
            placed_at: Tick(13),
            owner: EntityId(2),
            cell: origin,
            range: 2,
            blast: BlastKind::Standard,
            detonates_at: Tick(193),
        }),
        ForecastLimits {
            horizon_ticks: 256,
            max_intervals_per_cell: 32,
        },
        &mut WorkBudget::new(65_536),
    )
    .unwrap();
    assert!(predicted.evolution().removes_block_by(block, Tick(193)));
    assert!(
        predicted
            .cell(origin)
            .unwrap()
            .lethal
            .contains(&TickWindow {
                start: Tick(193),
                end: Tick(223),
            })
    );

    let mut real = state(&observed);
    real.step(&[SeatInput {
        seat: SeatId::Two,
        action: InputAction::PlaceBomb,
    }])
    .unwrap();
    while real.tick() < Tick(193) {
        real.step(&[]).unwrap();
    }
    assert!(!real.world().arena().blocks().contains(&block));
    assert_eq!(real.world().hazards().get(&origin), Some(&Tick(223)));
}

#[test]
fn observed_chain_blast_matches_real_same_tick_immutable_occupancy() {
    let first = CellId::new(7, 7);
    let chained = CellId::new(9, 7);
    let block = CellId::new(10, 7);
    let mut parts = observation(12).into_parts();
    parts.arena.blocks.push(block);
    parts.bombs = crate::cpu::BombKnowledge::Visible(vec![
        ObservedBomb {
            id: EntityId(30),
            placed_at: Tick(1),
            cell: first,
            owner: EntityId(2),
            range: 2,
            trigger: ObservedBombTrigger::Timed {
                remaining_ticks: 88,
                paused: false,
            },
            blast: BlastKind::Standard,
            unknown: UnknownBombFacts::ALL,
        },
        ObservedBomb {
            id: EntityId(40),
            placed_at: Tick(2),
            cell: chained,
            owner: EntityId(1),
            range: 2,
            trigger: ObservedBombTrigger::Timed {
                remaining_ticks: 188,
                paused: false,
            },
            blast: BlastKind::Standard,
            unknown: UnknownBombFacts::ALL,
        },
    ]);
    let observed = rebuild(parts);
    let predicted = base_forecast(&observed);
    assert!(predicted.evolution().removes_block_by(block, Tick(100)));

    let mut real = state(&observed);
    crate::game::test_support::add_test_bomb_with_deadline(
        &mut real,
        EntityId(30),
        first,
        EntityId(2),
        2,
        Tick(1),
        Tick(100),
    )
    .unwrap();
    crate::game::test_support::add_test_bomb_with_deadline(
        &mut real,
        EntityId(40),
        chained,
        EntityId(1),
        2,
        Tick(2),
        Tick(200),
    )
    .unwrap();
    while real.tick() < Tick(100) {
        real.step(&[]).unwrap();
    }
    assert!(real.world().bombs().is_empty());
    assert!(!real.world().arena().blocks().contains(&block));
    assert_eq!(real.world().hazards().get(&block), Some(&Tick(130)));
}

#[test]
fn both_unknown_movement_orders_match_the_two_real_rotations() {
    let mut parts = observation(12).into_parts();
    let crate::cpu::ObservedActor::Visible(one) = &mut parts.actors[0] else {
        unreachable!()
    };
    one.position = crate::game::Position { x: 6_800, y: 7_680 };
    one.heading = Direction::East;
    let crate::cpu::ObservedActor::Visible(two) = &mut parts.actors[1] else {
        unreachable!()
    };
    two.position = crate::game::Position { x: 7_500, y: 7_680 };
    two.heading = Direction::West;
    let observed = rebuild(parts);
    let history = confirmed_history(&observed);
    let scene = TacticalScene::new(&observed, &history, &mut WorkBudget::new(100)).unwrap();
    let forecast = base_forecast(&observed);

    for (round, order) in [(1, MovementOrder::RivalFirst), (2, MovementOrder::OwnFirst)] {
        let mut own = Motion::own(&scene, scene.own.heading);
        let mut rival = Motion::rival(&scene, scene.rival.heading, 0);
        advance_pair(
            &observed,
            &forecast,
            &mut own,
            &mut rival,
            MovementIntent::Direction(Direction::West),
            MovementIntent::Direction(Direction::East),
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
                    heading: Direction::East,
                    speed: scene.rival.speed,
                },
                ActorInit {
                    id: EntityId(2),
                    seat: SeatId::Two,
                    position: scene.own.position,
                    heading: Direction::West,
                    speed: scene.own.speed,
                },
            ],
            Tick(12),
            crate::game::RoundAssignment::new(std::num::NonZeroU32::new(round).unwrap()),
        )
        .unwrap();
        real.step(&[
            SeatInput {
                seat: SeatId::One,
                action: InputAction::Press(Direction::East),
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

#[test]
fn assisted_first_actor_keeps_two_segments_in_both_priority_rotations() {
    let mut parts = observation(12).into_parts();
    let crate::cpu::ObservedActor::Visible(one) = &mut parts.actors[0] else {
        unreachable!()
    };
    one.position = crate::game::Position { x: 6_688, y: 7_680 };
    one.heading = Direction::East;
    one.speed = crate::game::SpeedLevel::Four;
    let crate::cpu::ObservedActor::Visible(two) = &mut parts.actors[1] else {
        unreachable!()
    };
    two.position = crate::game::Position {
        y: crate::game::Position::center(CellId::new(8, 7)).y + 32,
        ..crate::game::Position::center(CellId::new(8, 7))
    };
    two.heading = Direction::North;
    two.speed = crate::game::SpeedLevel::Four;
    let observed = rebuild(parts);
    let history = confirmed_history(&observed);
    let scene = TacticalScene::new(&observed, &history, &mut WorkBudget::new(100)).unwrap();
    let forecast = base_forecast(&observed);

    for order in [MovementOrder::RivalFirst, MovementOrder::OwnFirst] {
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
    }
}
