use std::collections::BTreeSet;

use crate::cpu::forecast::scenario::{ScenarioForecast, forecast_scenario};
use crate::cpu::forecast::{
    ForecastFailure, ForecastLimits, HypotheticalPlacement, ObservedHazardMemory, TickWindow,
};
use crate::cpu::{MemoryKey, WorkBudget};
use crate::game::{
    ActorInit, Arena, BlastKind, Bomb, BombTrigger, CellId, EntityId, State, StepEventKind, Tick,
    World,
};

use super::model_differential_tests::rules;
use super::tests::{observation, rebuild};

fn joint(with_shield: bool) -> ScenarioForecast {
    let mut parts = observation(12).into_parts();
    if with_shield {
        parts.arena.blocks.push(CellId::new(6, 5));
    }
    let observed = rebuild(parts);
    let key = MemoryKey {
        world: observed.parts().world,
        cpu_seat: observed.parts().recipient,
    };
    forecast_scenario(
        &observed,
        &ObservedHazardMemory::new(key),
        &[
            placement(2, CellId::new(5, 5)),
            placement(1, CellId::new(6, 4)),
        ],
        limits(),
        &mut WorkBudget::new(65_536),
    )
    .unwrap()
}

fn placement(owner: u32, cell: CellId) -> HypotheticalPlacement {
    HypotheticalPlacement {
        placed_at: Tick(13),
        owner: EntityId(owner),
        cell,
        range: 2,
        blast: BlastKind::Standard,
        detonates_at: Tick(193),
    }
}

const fn limits() -> ForecastLimits {
    ForecastLimits {
        horizon_ticks: 222,
        max_intervals_per_cell: 32,
    }
}

#[test]
fn simultaneous_births_close_one_phase_and_share_immutable_block_shielding() {
    let unshielded = joint(false);
    let shielded = joint(true);
    for behind in [CellId::new(7, 5), CellId::new(6, 6)] {
        assert!(
            unshielded
                .flames()
                .iter()
                .any(|flame| flame.cell == behind && flame.birth == Tick(193))
        );
        assert!(!shielded.flames().iter().any(|flame| flame.cell == behind));
    }
    assert!(
        shielded
            .flames()
            .iter()
            .all(|flame| flame.birth == Tick(193))
    );
}

#[test]
fn placements_are_nonblocking_on_birth_update_and_block_from_the_next_update() {
    let result = joint(true);
    let blocking = &result.hazards().cell(CellId::new(5, 5)).unwrap().blocking;
    assert!(blocking.contains(&TickWindow {
        start: Tick(14),
        end: Tick(194),
    }));
    assert!(!blocking.iter().any(|window| window.contains(Tick(13))));
    assert!(blocking.iter().any(|window| window.contains(Tick(14))));
}

#[test]
fn noncanonical_hypothetical_deadline_is_rejected() {
    let observed = observation(12);
    let key = MemoryKey {
        world: observed.parts().world,
        cpu_seat: observed.parts().recipient,
    };
    assert_eq!(
        forecast_scenario(
            &observed,
            &ObservedHazardMemory::new(key),
            &[HypotheticalPlacement {
                detonates_at: Tick(20),
                ..placement(2, CellId::new(5, 5))
            }],
            limits(),
            &mut WorkBudget::new(65_536),
        ),
        Err(ForecastFailure::InvalidHypothetical)
    );
}

#[test]
fn empty_scenario_is_supported_and_owner_range_mismatch_is_rejected() {
    let observed = observation(12);
    let key = MemoryKey {
        world: observed.parts().world,
        cpu_seat: observed.parts().recipient,
    };
    let empty = forecast_scenario(
        &observed,
        &ObservedHazardMemory::new(key),
        &[],
        limits(),
        &mut WorkBudget::new(65_536),
    )
    .unwrap();
    assert!(empty.flames().is_empty());
    assert_eq!(
        forecast_scenario(
            &observed,
            &ObservedHazardMemory::new(key),
            &[HypotheticalPlacement {
                range: 1,
                ..placement(2, CellId::new(5, 5))
            }],
            limits(),
            &mut WorkBudget::new(65_536),
        ),
        Err(ForecastFailure::InvalidHypothetical)
    );
}

#[test]
fn joint_same_phase_shared_shield_geometry_matches_the_real_engine() {
    for shielded in [false, true] {
        let forecast = joint(shielded);
        let predicted = [CellId::new(7, 5), CellId::new(6, 6)].map(|cell| {
            forecast
                .flames()
                .iter()
                .any(|flame| flame.cell == cell && flame.birth == Tick(193))
        });
        assert_eq!(predicted, real_behind_shield_flames(shielded));
    }
}

fn real_behind_shield_flames(shielded: bool) -> [bool; 2] {
    let mut parts = observation(12).into_parts();
    if shielded {
        parts.arena.blocks.push(CellId::new(6, 5));
    }
    let observed = rebuild(parts);
    let terrain: [crate::game::Terrain; crate::game::arena::ARENA_CELL_COUNT] =
        observed.parts().arena.terrain.clone().try_into().unwrap();
    let arena = Arena::new(
        terrain,
        observed
            .parts()
            .arena
            .blocks
            .iter()
            .copied()
            .collect::<BTreeSet<_>>(),
        [CellId::new(1, 1), CellId::new(13, 11)],
    )
    .unwrap();
    let mut world = World::new(arena);
    for (id, owner, cell) in [(100, 2, CellId::new(5, 5)), (101, 1, CellId::new(6, 4))] {
        world.bombs.insert(
            EntityId(id),
            Bomb::new(
                EntityId(id),
                cell,
                EntityId(owner),
                2,
                Tick(13),
                BombTrigger::Timed {
                    detonates_at: Tick(193),
                },
            )
            .unwrap(),
        );
    }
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
    let mut state = State::new_at_tick(rules(&observed), world, actors, Tick(13)).unwrap();
    while state.tick() < Tick(193) {
        let report = state.step(&[]).unwrap();
        if report.tick == Tick(193) {
            assert_eq!(
                report
                    .events
                    .iter()
                    .filter(|event| matches!(event.kind, StepEventKind::BombDetonated(_)))
                    .count(),
                2
            );
        }
    }
    let view = state.public_view();
    [CellId::new(7, 5), CellId::new(6, 6)]
        .map(|cell| view.flames.iter().any(|flame| flame.cell == cell))
}
