use crate::cpu::forecast::{
    ForecastFailure, ForecastLimits, HazardForecast, HypotheticalPlacement, ObservedHazardMemory,
    forecast,
};
use crate::cpu::{Intent, ManualIntent, MovementIntent, Observation, WorkBudget, WorkError};
use crate::game::geometry::position_overlaps_cell;
use crate::game::{BlastKind, CellId, Direction, Tick};

use super::hazard::lethal;
use super::motion::{Motion, MotionError};
use super::pair::{MovementOrder, advance_pair};
use super::scene::TacticalScene;
use super::{Diagnostics, NoPlan, Proposal};

const HORIZON_UPDATES: u64 = 210;
const MOTION_UPDATES: u64 = 12;
const HOLD_UPDATES: u8 = 3;
#[derive(Clone, Copy)]
enum RivalResponse {
    Continue,
    Evade,
}
#[derive(Clone, Copy)]
enum Program {
    Move(Direction),
    Plant(Direction),
}
#[derive(Clone, Copy)]
struct Completed {
    score: i32,
    proposal: Proposal,
}

pub(super) fn search(
    observation: &Observation,
    scene: &TacticalScene,
    execution_tick: Tick,
    work: &mut WorkBudget,
) -> (Result<Proposal, NoPlan>, Diagnostics) {
    let before = work.spent();
    let mut diagnostics = Diagnostics::default();
    let base = match build_forecast(observation, None, work) {
        Ok(forecast) => forecast,
        Err(ForecastFailure::WorkExhausted) => {
            diagnostics.work_spent = work.spent() - before;
            return (Err(NoPlan::WorkExhausted), diagnostics);
        }
        Err(_) => {
            diagnostics.unsupported_branches = 1;
            diagnostics.work_spent = work.spent() - before;
            return (Err(NoPlan::UnsupportedScene), diagnostics);
        }
    };
    let programs = [
        Program::Plant(Direction::North),
        Program::Plant(Direction::East),
        Program::Plant(Direction::South),
        Program::Plant(Direction::West),
        Program::Move(Direction::North),
        Program::Move(Direction::East),
        Program::Move(Direction::South),
        Program::Move(Direction::West),
    ];
    let mut best = None;
    let mut exhausted = false;
    for program in programs {
        match evaluate(
            observation,
            scene,
            &base,
            execution_tick,
            program,
            work,
            &mut diagnostics,
        ) {
            Ok(Some(completed)) => {
                diagnostics.completed_candidates =
                    diagnostics.completed_candidates.saturating_add(1);
                if best.is_none_or(|current: Completed| completed.score > current.score) {
                    best = Some(completed);
                }
            }
            Ok(None) => {}
            Err(NoPlan::WorkExhausted) => {
                exhausted = true;
                break;
            }
            Err(_) => {
                diagnostics.unsupported_branches =
                    diagnostics.unsupported_branches.saturating_add(1)
            }
        }
    }
    diagnostics.work_spent = work.spent() - before;
    match best {
        Some(completed) => (Ok(completed.proposal), diagnostics),
        None if exhausted => (Err(NoPlan::WorkExhausted), diagnostics),
        None => (Err(NoPlan::NoCompletedCandidate), diagnostics),
    }
}
#[allow(clippy::too_many_arguments)]
fn evaluate(
    observation: &Observation,
    scene: &TacticalScene,
    base: &HazardForecast,
    execution_tick: Tick,
    program: Program,
    work: &mut WorkBudget,
    diagnostics: &mut Diagnostics,
) -> Result<Option<Completed>, NoPlan> {
    let direction = match program {
        Program::Move(direction) | Program::Plant(direction) => direction,
    };
    let mut minimum_score = i32::MAX;
    for response in [RivalResponse::Continue, RivalResponse::Evade] {
        for order in [MovementOrder::OwnFirst, MovementOrder::RivalFirst] {
            take(work, 1)?;
            let score = rollout(
                observation,
                scene,
                base,
                execution_tick,
                program,
                response,
                order,
                work,
                diagnostics,
            )?;
            let Some(score) = score else {
                return Ok(None);
            };
            minimum_score = minimum_score.min(score);
        }
    }
    let intent = match program {
        Program::Move(_) => Intent::moving(direction),
        Program::Plant(_) => Intent::moving(direction).with_manual(ManualIntent::Bomb),
    };
    Ok(Some(Completed {
        score: minimum_score,
        proposal: Proposal {
            intent,
            hold_ticks: HOLD_UPDATES,
            execution_tick,
        },
    }))
}

#[allow(clippy::too_many_arguments)]
fn rollout(
    observation: &Observation,
    scene: &TacticalScene,
    base: &HazardForecast,
    execution_tick: Tick,
    program: Program,
    response: RivalResponse,
    order: MovementOrder,
    work: &mut WorkBudget,
    diagnostics: &mut Diagnostics,
) -> Result<Option<i32>, NoPlan> {
    let rival_seat = scene.rival.seat;
    let direction = match program {
        Program::Move(direction) | Program::Plant(direction) => direction,
    };
    let mut own = Motion::own(scene, scene.own.heading);
    let mut rival = Motion::rival(
        scene,
        scene.rival.heading,
        match response {
            RivalResponse::Continue => 0,
            RivalResponse::Evade => 59,
        },
    );
    let mut existing_grace = scene.origin_grace.map(|(_, cell)| cell);
    let (own_first, rival_first) = advance_pair(
        observation,
        base,
        &mut own,
        &mut rival,
        MovementIntent::Direction(direction),
        rival_intent(response, scene.rival.heading, None),
        scene.own.speed,
        scene.rival.speed,
        observation.parts().recipient,
        rival_seat,
        execution_tick,
        existing_grace,
        order,
        work,
    )
    .map_err(map_motion)?;
    if trace_hits_pickup(observation, &rival_first, work)?
        || trace_hits_pickup(observation, &own_first, work)?
    {
        return Ok(None);
    }
    diagnostics.model_updates = diagnostics.model_updates.saturating_add(1);
    if lethal(base, &own_first, own.position, execution_tick, work).map_err(map_motion)? {
        return Ok(None);
    }
    if existing_grace.is_some_and(|cell| !position_overlaps_cell(own.position, cell)) {
        existing_grace = None;
    }
    let (forecast, grace, end, value) = match program {
        Program::Move(_) => (
            None,
            existing_grace,
            Tick(execution_tick.0 + MOTION_UPDATES),
            0,
        ),
        Program::Plant(_) => {
            if scene.own.live_bomb_count >= scene.own.bomb_capacity {
                return Ok(None);
            }
            let Some(cell) = own.position.cell() else {
                return Ok(None);
            };
            let detonation = Tick(execution_tick.0 + 180);
            let placement = HypotheticalPlacement {
                placed_at: execution_tick,
                owner: scene.own.id,
                cell,
                range: scene.own.bomb_range,
                blast: BlastKind::Standard,
                detonates_at: detonation,
            };
            let forecast = match build_forecast(observation, Some(placement), work) {
                Ok(forecast) => forecast,
                Err(ForecastFailure::WorkExhausted) => return Err(NoPlan::WorkExhausted),
                Err(_) => return Ok(None),
            };
            take(
                work,
                u32::try_from(observation.parts().arena.blocks.len())
                    .ok()
                    .and_then(|count| {
                        count.checked_mul(crate::game::arena::ARENA_CELL_COUNT as u32)
                    })
                    .ok_or(NoPlan::WorkExhausted)?,
            )?;
            let value = observation
                .parts()
                .arena
                .blocks
                .iter()
                .filter(|cell| forecast.evolution().removes_block_by(**cell, detonation))
                .count() as i32;
            if value == 0 {
                return Ok(None);
            }
            (
                Some(forecast),
                Some(cell),
                Tick(execution_tick.0 + HORIZON_UPDATES),
                value,
            )
        }
    };
    let active_forecast = forecast.as_ref().unwrap_or(base);
    let mut grace = grace;
    let mut tick = Tick(execution_tick.0 + 1);
    while tick < end {
        let movement = own_intent(program, direction, execution_tick, tick);
        let (own_segment, rival_segment) = advance_pair(
            observation,
            active_forecast,
            &mut own,
            &mut rival,
            movement,
            rival_intent(response, scene.rival.heading, grace),
            scene.own.speed,
            scene.rival.speed,
            observation.parts().recipient,
            rival_seat,
            tick,
            grace,
            order,
            work,
        )
        .map_err(map_motion)?;
        if trace_hits_pickup(observation, &rival_segment, work)?
            || trace_hits_pickup(observation, &own_segment, work)?
        {
            return Ok(None);
        }
        if lethal(active_forecast, &own_segment, own.position, tick, work).map_err(map_motion)? {
            return Ok(None);
        }
        if grace.is_some_and(|cell| !position_overlaps_cell(own.position, cell)) {
            grace = None;
        }
        diagnostics.model_updates = diagnostics.model_updates.saturating_add(1);
        tick = Tick(tick.0 + 1);
    }
    let rival_distance = distance(own.position, rival.position);
    Ok(Some(value * 10_000 - rival_distance))
}
fn build_forecast(
    observation: &Observation,
    placement: Option<HypotheticalPlacement>,
    work: &mut WorkBudget,
) -> Result<HazardForecast, ForecastFailure> {
    let key = crate::cpu::MemoryKey {
        world: observation.parts().world,
        cpu_seat: observation.parts().recipient,
    };
    let mut memory = ObservedHazardMemory::new(key);
    take_forecast_scan(observation, work)?;
    memory
        .observe(observation)
        .map_err(|_| ForecastFailure::InvalidObservedHazards)?;
    forecast(
        observation,
        &memory,
        placement,
        ForecastLimits {
            horizon_ticks: 256,
            max_intervals_per_cell: 32,
        },
        work,
    )
}
fn take_forecast_scan(
    observation: &Observation,
    work: &mut WorkBudget,
) -> Result<(), ForecastFailure> {
    let bomb_count = match &observation.parts().bombs {
        crate::cpu::BombKnowledge::Visible(bombs) => bombs.len(),
        crate::cpu::BombKnowledge::Unavailable => 0,
    };
    work.try_take(u32::try_from(bomb_count + 1).map_err(|_| ForecastFailure::WorkExhausted)?)
        .map_err(|_| ForecastFailure::WorkExhausted)
}
fn own_intent(program: Program, direction: Direction, start: Tick, tick: Tick) -> MovementIntent {
    match program {
        Program::Move(_) => MovementIntent::Direction(direction),
        Program::Plant(_) if tick.0 < start.0 + 60 => MovementIntent::Direction(direction),
        Program::Plant(_) if tick.0 + 1 == start.0 + HORIZON_UPDATES => {
            MovementIntent::Direction(opposite(direction))
        }
        Program::Plant(_) => MovementIntent::Stop,
    }
}
fn rival_intent(
    response: RivalResponse,
    heading: Direction,
    planted: Option<CellId>,
) -> MovementIntent {
    match response {
        RivalResponse::Continue => MovementIntent::Direction(heading),
        RivalResponse::Evade if planted.is_some() => MovementIntent::Direction(opposite(heading)),
        RivalResponse::Evade => MovementIntent::Stop,
    }
}
const fn opposite(direction: Direction) -> Direction {
    match direction {
        Direction::North => Direction::South,
        Direction::East => Direction::West,
        Direction::South => Direction::North,
        Direction::West => Direction::East,
    }
}
fn distance(left: crate::game::Position, right: crate::game::Position) -> i32 {
    left.x
        .abs_diff(right.x)
        .saturating_add(left.y.abs_diff(right.y)) as i32
}

fn trace_hits_pickup(
    observation: &Observation,
    trace: &crate::game::MovementTrace,
    work: &mut WorkBudget,
) -> Result<bool, NoPlan> {
    let visits = observation
        .parts()
        .pickups
        .len()
        .checked_mul(trace.len().max(1))
        .ok_or(NoPlan::WorkExhausted)?;
    take(
        work,
        u32::try_from(visits).map_err(|_| NoPlan::WorkExhausted)?,
    )?;
    Ok(observation
        .parts()
        .pickups
        .iter()
        .any(|pickup| trace.overlaps_cell(pickup.cell)))
}

fn map_motion(error: MotionError) -> NoPlan {
    match error {
        MotionError::WorkExhausted => NoPlan::WorkExhausted,
    }
}

fn take(work: &mut WorkBudget, units: u32) -> Result<(), NoPlan> {
    work.try_take(units)
        .map_err(|WorkError::Exhausted| NoPlan::WorkExhausted)
}
