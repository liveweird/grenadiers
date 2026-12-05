use crate::cpu::forecast::scenario::{OwnedBombContext, RivalBombGrace, forecast_owned_scenario};
use crate::cpu::forecast::{
    ForecastFailure, ForecastLimits, HypotheticalPlacement, ObservedHazardMemory,
};
use crate::cpu::{BombKnowledge, ObservedActor, WorkBudget};
use crate::game::{BlastKind, CellId, EntityId, Position};

use super::tests::{key, observation, timed};

const LIMITS: ForecastLimits = ForecastLimits {
    horizon_ticks: 222,
    max_intervals_per_cell: 32,
};

fn owned(cell: CellId) -> crate::cpu::Observation {
    let mut bomb = timed(7, cell, 40, BlastKind::Standard);
    bomb.owner = EntityId(20);
    let mut parts = observation(12, BombKnowledge::Visible(vec![bomb])).into_parts();
    let ObservedActor::Visible(own) = &mut parts.actors[1] else {
        unreachable!()
    };
    own.live_bomb_count = 1;
    crate::cpu::Observation::new(parts).unwrap()
}

fn forecast(
    observed: &crate::cpu::Observation,
    grace: Option<(EntityId, CellId)>,
    placements: &[HypotheticalPlacement],
) -> Result<crate::cpu::forecast::scenario::ScenarioForecast, ForecastFailure> {
    forecast_owned_scenario(
        observed,
        &ObservedHazardMemory::new(key()),
        placements,
        OwnedBombContext::new(grace),
        LIMITS,
        &mut WorkBudget::new(65_536),
    )
}

fn renewal(
    observed: &crate::cpu::Observation,
    grace: Option<RivalBombGrace>,
) -> Result<crate::cpu::forecast::scenario::ScenarioForecast, ForecastFailure> {
    forecast_owned_scenario(
        observed,
        &ObservedHazardMemory::new(key()),
        &[],
        OwnedBombContext::renewal(None, grace),
        LIMITS,
        &mut WorkBudget::new(65_536),
    )
}

#[test]
fn owned_context_admits_nonoverlapping_bombs_but_strict_entry_still_rejects_them() {
    let observed = owned(CellId::new(5, 5));
    assert!(forecast(&observed, None, &[]).is_ok());
    assert_eq!(
        forecast_owned_scenario(
            &observed,
            &ObservedHazardMemory::new(key()),
            &[],
            OwnedBombContext::new(None),
            LIMITS,
            &mut WorkBudget::new(0),
        ),
        Err(ForecastFailure::WorkExhausted)
    );
    assert_eq!(
        super::scenario::forecast_scenario(
            &observed,
            &ObservedHazardMemory::new(key()),
            &[],
            LIMITS,
            &mut WorkBudget::new(65_536),
        ),
        Err(ForecastFailure::InvalidObservedHazards)
    );
}

#[test]
fn overlap_requires_the_exact_history_certificate() {
    let cell = CellId::new(5, 5);
    let mut parts = owned(cell).into_parts();
    let ObservedActor::Visible(own) = &mut parts.actors[1] else {
        unreachable!()
    };
    own.position = Position::center(cell);
    let overlapping = crate::cpu::Observation::new(parts).unwrap();
    assert!(forecast(&overlapping, Some((EntityId(7), cell)), &[]).is_ok());
    let extra = HypotheticalPlacement {
        placed_at: crate::game::Tick(13),
        owner: EntityId(20),
        cell: CellId::new(7, 5),
        range: 3,
        blast: BlastKind::Standard,
        detonates_at: crate::game::Tick(193),
    };
    assert_eq!(
        forecast(&overlapping, Some((EntityId(7), cell)), &[extra]),
        Err(ForecastFailure::InvalidHypothetical),
        "a new placement is rejected while old origin grace is still required"
    );
    for grace in [
        None,
        Some((EntityId(8), cell)),
        Some((EntityId(7), CellId::new(6, 5))),
    ] {
        assert_eq!(
            forecast(&overlapping, grace, &[]),
            Err(ForecastFailure::InvalidObservedHazards)
        );
    }
}

#[test]
fn mixed_owned_and_foreign_bombs_share_one_chain_timeline() {
    let mut own = timed(7, CellId::new(7, 5), 80, BlastKind::Standard);
    own.owner = EntityId(20);
    let foreign = timed(8, CellId::new(5, 5), 10, BlastKind::Standard);
    let mut parts = observation(12, BombKnowledge::Visible(vec![own, foreign])).into_parts();
    for actor in &mut parts.actors {
        let ObservedActor::Visible(actor) = actor else {
            unreachable!()
        };
        actor.live_bomb_count = 1;
    }
    let observed = crate::cpu::Observation::new(parts).unwrap();
    let scenario = forecast(&observed, None, &[]).unwrap();
    assert!(
        scenario.flames().iter().any(|flame| {
            flame.birth == crate::game::Tick(22) && flame.cell == CellId::new(8, 5)
        })
    );
}

#[test]
fn owned_capacity_is_checked_before_a_new_canonical_placement() {
    let observed = owned(CellId::new(5, 5));
    let placement = HypotheticalPlacement {
        placed_at: crate::game::Tick(13),
        owner: EntityId(20),
        cell: CellId::new(7, 5),
        range: 3,
        blast: BlastKind::Standard,
        detonates_at: crate::game::Tick(193),
    };
    assert!(forecast(&observed, None, &[placement]).is_ok());
    let mut parts = observed.into_parts();
    let ObservedActor::Visible(own) = &mut parts.actors[1] else {
        unreachable!()
    };
    own.bomb_capacity = 1;
    let full = crate::cpu::Observation::new(parts).unwrap();
    assert_eq!(
        forecast(&full, None, &[placement]),
        Err(ForecastFailure::InvalidHypothetical)
    );
}

#[test]
fn grace_never_excuses_foreign_rival_or_multiple_origin_overlaps() {
    let rival_cell = CellId::new(1, 1);
    let foreign = observation(
        12,
        BombKnowledge::Visible(vec![timed(7, rival_cell, 40, BlastKind::Standard)]),
    );
    assert_eq!(
        forecast(&foreign, Some((EntityId(7), rival_cell)), &[]),
        Err(ForecastFailure::InvalidObservedHazards)
    );

    let mut first = timed(7, CellId::new(5, 5), 40, BlastKind::Standard);
    first.owner = EntityId(20);
    let mut second = timed(8, CellId::new(6, 5), 40, BlastKind::Standard);
    second.owner = EntityId(20);
    let mut parts = observation(12, BombKnowledge::Visible(vec![first, second])).into_parts();
    let ObservedActor::Visible(own) = &mut parts.actors[1] else {
        unreachable!()
    };
    own.position = Position { x: 6_144, y: 5_632 };
    own.live_bomb_count = 2;
    let multiple = crate::cpu::Observation::new(parts).unwrap();
    assert_eq!(
        forecast(&multiple, Some((EntityId(7), CellId::new(5, 5))), &[]),
        Err(ForecastFailure::InvalidObservedHazards)
    );
}

#[test]
fn renewal_alone_admits_three_or_four_observed_bombs_but_never_five() {
    for count in 3..=5 {
        let bombs = (0..count)
            .map(|index| {
                timed(
                    30 + index,
                    CellId::new(4 + u16::try_from(index).unwrap(), 5),
                    40,
                    BlastKind::Standard,
                )
            })
            .collect::<Vec<_>>();
        let mut parts = observation(12, BombKnowledge::Visible(bombs)).into_parts();
        let ObservedActor::Visible(rival) = &mut parts.actors[0] else {
            unreachable!()
        };
        rival.bomb_capacity = 5;
        rival.live_bomb_count = u16::try_from(count).unwrap();
        let observed = crate::cpu::Observation::new(parts).unwrap();
        assert_eq!(renewal(&observed, None).is_ok(), count <= 4);
        if count == 3 {
            assert_eq!(
                forecast(&observed, None, &[]),
                Err(ForecastFailure::InvalidObservedHazards),
                "the legacy entry remains capped at two observed bombs"
            );
        }
    }
}

#[test]
fn renewal_rival_overlap_requires_the_exact_certificate() {
    let cell = CellId::new(1, 1);
    let bomb = timed(7, cell, 40, BlastKind::Standard);
    let mut parts = observation(12, BombKnowledge::Visible(vec![bomb])).into_parts();
    let ObservedActor::Visible(rival) = &mut parts.actors[0] else {
        unreachable!()
    };
    rival.position = Position::center(cell);
    rival.live_bomb_count = 1;
    let observed = crate::cpu::Observation::new(parts).unwrap();
    assert_eq!(
        renewal(&observed, None),
        Err(ForecastFailure::InvalidObservedHazards)
    );
    assert!(
        renewal(
            &observed,
            Some(RivalBombGrace {
                bomb: EntityId(7),
                cell,
                owner: EntityId(10),
                placed_at: crate::game::Tick(0),
                range: 3,
                remaining: 40,
            })
        )
        .is_ok()
    );
}
