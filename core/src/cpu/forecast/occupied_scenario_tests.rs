use crate::cpu::forecast::scenario::forecast_scenario;
use crate::cpu::forecast::{
    ForecastFailure, ForecastLimits, HypotheticalPlacement, ObservedHazardMemory, TickWindow,
};
use crate::cpu::{BombKnowledge, ObservedActor, ObservedBombTrigger, ObservedFlame, WorkBudget};
use crate::game::{
    ActorInit, BlastKind, Bomb, BombTrigger, CellId, EntityId, Position, RulesConfig, State, Tick,
    World,
};
use crate::room::RoomSettings;

use super::scenario_input::prepare;
use super::tests::{key, observation, open_arena, timed};

const LIMITS: ForecastLimits = ForecastLimits {
    horizon_ticks: 222,
    max_intervals_per_cell: 32,
};

fn placement(cell: CellId) -> HypotheticalPlacement {
    HypotheticalPlacement {
        placed_at: Tick(13),
        owner: EntityId(20),
        cell,
        range: 3,
        blast: BlastKind::Standard,
        detonates_at: Tick(193),
    }
}

fn with_foreign_bombs(bombs: Vec<crate::cpu::ObservedBomb>) -> crate::cpu::Observation {
    let mut parts = observation(12, BombKnowledge::Visible(bombs)).into_parts();
    let ObservedActor::Visible(owner) = &mut parts.actors[0] else {
        unreachable!()
    };
    owner.live_bomb_count = match &parts.bombs {
        BombKnowledge::Visible(bombs) => bombs.len() as u16,
        BombKnowledge::Unavailable => unreachable!(),
    };
    crate::cpu::Observation::new(parts).unwrap()
}

fn forecast(
    observed: &crate::cpu::Observation,
    placements: &[HypotheticalPlacement],
) -> Result<crate::cpu::forecast::scenario::ScenarioForecast, ForecastFailure> {
    forecast_scenario(
        observed,
        &ObservedHazardMemory::new(key()),
        placements,
        LIMITS,
        &mut WorkBudget::new(65_536),
    )
}

#[test]
fn existing_bomb_chains_a_new_bomb_in_the_same_simulation() {
    let old = timed(1, CellId::new(5, 5), 10, BlastKind::Standard);
    let result = forecast(
        &with_foreign_bombs(vec![old]),
        &[placement(CellId::new(7, 5))],
    )
    .unwrap();

    assert!(
        result
            .flames()
            .iter()
            .any(|flame| { flame.cell == CellId::new(8, 5) && flame.birth == Tick(22) })
    );
    assert_eq!(
        result
            .placement_detonation(
                EntityId(20),
                CellId::new(7, 5),
                &mut WorkBudget::new(65_536),
            )
            .unwrap(),
        Some(Tick(22))
    );
    let mut measured = WorkBudget::new(65_536);
    assert_eq!(
        result
            .observed_detonation(EntityId(1), &mut measured)
            .unwrap(),
        Some(Tick(22))
    );
    let exact = measured.spent();
    let mut below = WorkBudget::new(exact - 1);
    assert_eq!(
        result.observed_detonation(EntityId(1), &mut below),
        Err(ForecastFailure::WorkExhausted)
    );
    assert_eq!(below.spent(), 0);

    let mut world = World::new(open_arena());
    for (id, cell, deadline) in [
        (1, CellId::new(5, 5), Tick(22)),
        (2, CellId::new(7, 5), Tick(193)),
    ] {
        world.bombs.insert(
            EntityId(id),
            Bomb::new(
                EntityId(id),
                cell,
                EntityId(if id == 1 { 10 } else { 20 }),
                3,
                Tick(if id == 1 { 0 } else { 13 }),
                BombTrigger::Timed {
                    detonates_at: deadline,
                },
            )
            .unwrap(),
        );
    }
    let actors: Vec<_> = with_foreign_bombs(vec![old])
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
            ObservedActor::Hidden { .. } => None,
        })
        .collect();
    let mut state = State::new_at_tick(
        RulesConfig::expanded_v5(RoomSettings::DEFAULT),
        world,
        actors,
        Tick(13),
    )
    .unwrap();
    while state.tick() < Tick(22) {
        state.step(&[]).unwrap();
    }
    assert!(
        state
            .public_view()
            .flames
            .iter()
            .any(|flame| flame.cell == CellId::new(8, 5))
    );
}

#[test]
fn new_bomb_chains_an_existing_bomb_before_its_old_deadline() {
    let old = timed(1, CellId::new(7, 5), 200, BlastKind::Standard);
    let result = forecast(
        &with_foreign_bombs(vec![old]),
        &[placement(CellId::new(5, 5))],
    )
    .unwrap();

    assert!(
        result
            .flames()
            .iter()
            .any(|flame| { flame.cell == CellId::new(8, 5) && flame.birth == Tick(193) })
    );
    assert!(!result.flames().iter().any(|flame| flame.birth == Tick(212)));
}

#[test]
fn observed_and_new_same_phase_bombs_share_immutable_block_shielding() {
    let old = timed(1, CellId::new(5, 5), 181, BlastKind::Standard);
    let mut parts = with_foreign_bombs(vec![old]).into_parts();
    parts.arena.blocks.push(CellId::new(6, 5));
    let observed = crate::cpu::Observation::new(parts).unwrap();
    let result = forecast(&observed, &[placement(CellId::new(6, 4))]).unwrap();

    assert!(!result.flames().iter().any(|flame| {
        flame.birth == Tick(193)
            && matches!(
                flame.cell,
                CellId { column: 7, row: 5 } | CellId { column: 6, row: 6 }
            )
    }));
}

#[test]
fn existing_bomb_rejects_any_visible_actor_footprint_overlap() {
    let old = timed(1, CellId::new(5, 5), 10, BlastKind::Standard);
    let mut parts = with_foreign_bombs(vec![old]).into_parts();
    let ObservedActor::Visible(actor) = &mut parts.actors[1] else {
        unreachable!()
    };
    actor.position = Position::center(CellId::new(5, 5));
    let observed = crate::cpu::Observation::new(parts).unwrap();

    assert_eq!(
        forecast(&observed, &[]),
        Err(ForecastFailure::InvalidObservedHazards)
    );
}

#[test]
fn existing_flame_is_in_hazards_and_timeline_only_until_observed_expiry() {
    let mut parts = observation(12, BombKnowledge::Visible(Vec::new())).into_parts();
    parts.flames.push(ObservedFlame {
        cell: CellId::new(4, 4),
        remaining_ticks: 3,
    });
    let observed = crate::cpu::Observation::new(parts).unwrap();
    let result = forecast(&observed, &[]).unwrap();

    assert_eq!(
        result.hazards().cell(CellId::new(4, 4)).unwrap().lethal,
        vec![TickWindow {
            start: Tick(12),
            end: Tick(15)
        }]
    );
    assert!(result.timeline().could_be_active(Tick(14)));
    assert!(!result.timeline().could_be_active(Tick(15)));
}

#[test]
fn empty_compatibility_and_scope_and_work_limits_remain_bounded() {
    assert!(forecast(&observation(12, BombKnowledge::Visible(Vec::new())), &[]).is_ok());

    let mut own = timed(1, CellId::new(5, 5), 10, BlastKind::Standard);
    own.owner = EntityId(20);
    assert_eq!(
        forecast(&with_foreign_bombs(vec![own]), &[]),
        Err(ForecastFailure::InvalidObservedHazards)
    );

    let mut paused = timed(1, CellId::new(5, 5), 10, BlastKind::Standard);
    paused.trigger = ObservedBombTrigger::Timed {
        remaining_ticks: 10,
        paused: true,
    };
    assert_eq!(
        forecast(&with_foreign_bombs(vec![paused]), &[]),
        Err(ForecastFailure::InvalidObservedHazards)
    );

    let observed = with_foreign_bombs(vec![timed(1, CellId::new(5, 5), 10, BlastKind::Standard)]);
    assert_eq!(
        forecast_scenario(
            &observed,
            &ObservedHazardMemory::new(key()),
            &[],
            LIMITS,
            &mut WorkBudget::new(0),
        ),
        Err(ForecastFailure::WorkExhausted)
    );
}

#[test]
fn scenario_queries_report_marginal_blocks_and_detonations_and_charge_work() {
    let mut parts = observation(12, BombKnowledge::Visible(Vec::new())).into_parts();
    parts.arena.blocks.push(CellId::new(6, 5));
    let observed = crate::cpu::Observation::new(parts).unwrap();
    let baseline = forecast(&observed, &[]).unwrap();
    let placed = forecast(&observed, &[placement(CellId::new(5, 5))]).unwrap();

    assert_eq!(
        placed
            .marginal_visible_blocks(&baseline, &observed, &mut WorkBudget::new(65_536),)
            .unwrap(),
        1
    );
    assert_eq!(
        placed
            .placement_detonation(
                EntityId(20),
                CellId::new(5, 5),
                &mut WorkBudget::new(65_536),
            )
            .unwrap(),
        Some(Tick(193))
    );
    assert_eq!(
        placed.marginal_visible_blocks(&baseline, &observed, &mut WorkBudget::new(0)),
        Err(ForecastFailure::WorkExhausted)
    );
}

#[test]
fn existing_cell_is_reserved_but_historical_range_need_not_match_current_owner_range() {
    let old = timed(1, CellId::new(5, 5), 10, BlastKind::Standard);
    let mut parts = with_foreign_bombs(vec![old]).into_parts();
    let ObservedActor::Visible(owner) = &mut parts.actors[0] else {
        unreachable!()
    };
    owner.bomb_range = 1;
    let observed = crate::cpu::Observation::new(parts).unwrap();
    assert!(forecast(&observed, &[]).is_ok());
    assert_eq!(
        forecast(&observed, &[placement(CellId::new(5, 5))]),
        Err(ForecastFailure::InvalidHypothetical)
    );
}

#[test]
fn two_existing_and_two_hypothetical_bombs_fit_the_bounded_combined_scenario() {
    let mut parts = with_foreign_bombs(vec![
        timed(1, CellId::new(5, 5), 80, BlastKind::Standard),
        timed(2, CellId::new(9, 7), 120, BlastKind::Standard),
    ])
    .into_parts();
    let ObservedActor::Visible(rival) = &mut parts.actors[0] else {
        unreachable!()
    };
    rival.bomb_capacity = 3;
    let observed = crate::cpu::Observation::new(parts).unwrap();
    let mut rival_placement = placement(CellId::new(9, 5));
    rival_placement.owner = EntityId(10);

    assert!(forecast(&observed, &[placement(CellId::new(5, 7)), rival_placement],).is_ok());
}

#[test]
fn colliding_high_ids_charge_the_full_allocation_scan_before_preparation() {
    let mut first = timed(u32::MAX, CellId::new(5, 5), 80, BlastKind::Standard);
    first.id = EntityId(u32::MAX);
    let mut second = timed(u32::MAX - 1, CellId::new(9, 7), 120, BlastKind::Standard);
    second.id = EntityId(u32::MAX - 1);
    let mut parts = with_foreign_bombs(vec![first, second]).into_parts();
    let ObservedActor::Visible(rival) = &mut parts.actors[0] else {
        unreachable!()
    };
    rival.bomb_capacity = 3;
    let observed = crate::cpu::Observation::new(parts).unwrap();
    let mut rival_placement = placement(CellId::new(9, 5));
    rival_placement.owner = EntityId(10);
    let placements = [placement(CellId::new(5, 7)), rival_placement];
    let memory = ObservedHazardMemory::new(key());

    let mut insufficient = WorkBudget::new(39);
    assert!(matches!(
        prepare(
            &observed,
            &memory,
            &placements,
            None,
            LIMITS,
            &mut insufficient,
        ),
        Err(ForecastFailure::WorkExhausted)
    ));
    assert_eq!(insufficient.spent(), 0);

    let mut exact = WorkBudget::new(40);
    let prepared = prepare(&observed, &memory, &placements, None, LIMITS, &mut exact).unwrap();
    assert_eq!(exact.remaining(), 0);
    assert_eq!(
        prepared
            .hypothetical_owners
            .iter()
            .map(|(id, _, _)| *id)
            .collect::<Vec<_>>(),
        vec![EntityId(u32::MAX - 2), EntityId(u32::MAX - 3)]
    );
}
