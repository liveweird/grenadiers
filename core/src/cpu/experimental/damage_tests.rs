use crate::cpu::forecast::scenario::{
    PhaseTimeline, ScenarioFlame, ScenarioForecast, forecast_scenario,
};
use crate::cpu::forecast::{ForecastLimits, HypotheticalPlacement, ObservedHazardMemory};
use crate::cpu::{MemoryKey, WorkBudget};
use crate::game::{BlastKind, CellId, EntityId, MovementSegment, MovementTrace, Position, Tick};

use super::damage::{DuelDeaths, resolve_update_damage};
use super::tests::observation;

fn scenario() -> ScenarioForecast {
    let observed = observation(12);
    let key = MemoryKey {
        world: observed.parts().world,
        cpu_seat: observed.parts().recipient,
    };
    forecast_scenario(
        &observed,
        &ObservedHazardMemory::new(key),
        &[HypotheticalPlacement {
            placed_at: Tick(13),
            owner: EntityId(2),
            cell: CellId::new(5, 5),
            range: 2,
            blast: BlastKind::Standard,
            detonates_at: Tick(193),
        }],
        ForecastLimits {
            horizon_ticks: 222,
            max_intervals_per_cell: 32,
        },
        &mut WorkBudget::new(65_536),
    )
    .unwrap()
}

fn trace(start: CellId, end: CellId) -> MovementTrace {
    let start = Position::center(start);
    let end = Position::center(end);
    let mut trace = MovementTrace::new(start);
    trace.push(MovementSegment::new(start, end));
    trace
}

fn deaths(
    timeline: &PhaseTimeline,
    tick: u64,
    own_trace: &MovementTrace,
    own_endpoint: CellId,
    rival_endpoint: CellId,
) -> DuelDeaths {
    let rival_trace = MovementTrace::new(Position::center(rival_endpoint));
    resolve_update_damage(
        timeline,
        Tick(tick),
        own_trace,
        Position::center(own_endpoint),
        &rival_trace,
        Position::center(rival_endpoint),
        &mut WorkBudget::new(1_000),
    )
    .unwrap()
}

#[test]
fn crossing_future_fire_before_birth_is_safe_but_crossing_existing_fire_dies() {
    let forecast = scenario();
    let crossing = trace(CellId::new(2, 5), CellId::new(8, 5));
    assert_eq!(
        deaths(
            forecast.timeline(),
            193,
            &crossing,
            CellId::new(8, 5),
            CellId::new(9, 9)
        ),
        DuelDeaths::default()
    );
    assert!(
        deaths(
            forecast.timeline(),
            194,
            &crossing,
            CellId::new(8, 5),
            CellId::new(9, 9)
        )
        .own
    );
}

#[test]
fn final_fire_resolves_both_deaths_in_the_birth_update() {
    let forecast = scenario();
    let own = MovementTrace::new(Position::center(CellId::new(4, 5)));
    let result = deaths(
        forecast.timeline(),
        193,
        &own,
        CellId::new(4, 5),
        CellId::new(6, 5),
    );
    assert_eq!(
        result,
        DuelDeaths {
            own: true,
            rival: true
        }
    );
}

#[test]
fn expiry_rebirth_boundary_is_safe_for_trace_but_lethal_at_final_endpoint() {
    let flames = [
        ScenarioFlame {
            cell: CellId::new(5, 5),
            birth: Tick(20),
            expiry: Some(Tick(50)),
        },
        ScenarioFlame {
            cell: CellId::new(5, 5),
            birth: Tick(50),
            expiry: Some(Tick(80)),
        },
    ];
    let timeline = PhaseTimeline::for_test(&flames);
    let crossing = trace(CellId::new(4, 5), CellId::new(7, 5));
    assert!(
        !deaths(
            &timeline,
            50,
            &crossing,
            CellId::new(7, 5),
            CellId::new(9, 9)
        )
        .own
    );
    let stationary = MovementTrace::new(Position::center(CellId::new(5, 5)));
    assert!(
        deaths(
            &timeline,
            50,
            &stationary,
            CellId::new(5, 5),
            CellId::new(9, 9)
        )
        .own
    );
}

#[test]
fn cold_timeline_damage_checks_are_constant_work() {
    let forecast = scenario();
    let safe = MovementTrace::new(Position::center(CellId::new(9, 9)));
    let mut work = WorkBudget::new(100);
    for tick in 13..113 {
        assert_eq!(
            resolve_update_damage(
                forecast.timeline(),
                Tick(tick),
                &safe,
                safe.start(),
                &safe,
                safe.start(),
                &mut work,
            ),
            Ok(DuelDeaths::default())
        );
    }
    assert_eq!(work.spent(), 100);
}
