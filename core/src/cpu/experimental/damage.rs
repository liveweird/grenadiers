use crate::cpu::forecast::scenario::PhaseTimeline;
use crate::cpu::{WorkBudget, WorkError};
use crate::game::types::UNITS_PER_CELL;
use crate::game::{CellId, MovementSegment, MovementTrace, Position, Tick};

use super::NoPlan;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct DuelDeaths {
    pub(super) own: bool,
    pub(super) rival: bool,
}

#[allow(clippy::too_many_arguments)]
#[cfg(test)]
pub(super) fn resolve_update_damage(
    timeline: &PhaseTimeline,
    tick: Tick,
    own_trace: &MovementTrace,
    own_endpoint: Position,
    rival_trace: &MovementTrace,
    rival_endpoint: Position,
    work: &mut WorkBudget,
) -> Result<DuelDeaths, NoPlan> {
    let existing = resolve_existing_flame_damage(timeline, tick, own_trace, rival_trace, work)?;
    if existing.own && existing.rival {
        return Ok(existing);
    }
    let newborn = resolve_newborn_flame_damage(timeline, tick, own_endpoint, rival_endpoint, work)?;
    Ok(DuelDeaths {
        own: existing.own || newborn.own,
        rival: existing.rival || newborn.rival,
    })
}

pub(super) fn resolve_existing_flame_damage(
    timeline: &PhaseTimeline,
    tick: Tick,
    own_trace: &MovementTrace,
    rival_trace: &MovementTrace,
    work: &mut WorkBudget,
) -> Result<DuelDeaths, NoPlan> {
    take(work)?;
    if !timeline.could_be_active(tick) {
        return Ok(DuelDeaths::default());
    }
    Ok(DuelDeaths {
        own: trace_hits(timeline, tick, own_trace, work)?,
        rival: trace_hits(timeline, tick, rival_trace, work)?,
    })
}

pub(super) fn resolve_newborn_flame_damage(
    timeline: &PhaseTimeline,
    tick: Tick,
    own_endpoint: Position,
    rival_endpoint: Position,
    work: &mut WorkBudget,
) -> Result<DuelDeaths, NoPlan> {
    if !timeline.could_be_active(tick) {
        return Ok(DuelDeaths::default());
    }
    Ok(DuelDeaths {
        own: endpoint_hits_newborn(timeline, tick, own_endpoint, work)?,
        rival: endpoint_hits_newborn(timeline, tick, rival_endpoint, work)?,
    })
}

fn trace_hits(
    timeline: &PhaseTimeline,
    tick: Tick,
    trace: &MovementTrace,
    work: &mut WorkBudget,
) -> Result<bool, NoPlan> {
    if trace.is_empty() {
        if hits(
            timeline,
            MovementSegment::new(trace.start(), trace.start()),
            tick,
            false,
            work,
        )? {
            return Ok(true);
        }
    } else {
        for segment in trace.segments() {
            if hits(timeline, segment, tick, false, work)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn endpoint_hits_newborn(
    timeline: &PhaseTimeline,
    tick: Tick,
    endpoint: Position,
    work: &mut WorkBudget,
) -> Result<bool, NoPlan> {
    hits_newborn(
        timeline,
        MovementSegment::new(endpoint, endpoint),
        tick,
        work,
    )
}

fn hits(
    timeline: &PhaseTimeline,
    segment: MovementSegment,
    tick: Tick,
    include_birth: bool,
    work: &mut WorkBudget,
) -> Result<bool, NoPlan> {
    let (width, height) = timeline.dimensions();
    let left = segment
        .start()
        .x
        .min(segment.end().x)
        .div_euclid(UNITS_PER_CELL)
        - 1;
    let right = segment
        .start()
        .x
        .max(segment.end().x)
        .div_euclid(UNITS_PER_CELL)
        + 1;
    let top = segment
        .start()
        .y
        .min(segment.end().y)
        .div_euclid(UNITS_PER_CELL)
        - 1;
    let bottom = segment
        .start()
        .y
        .max(segment.end().y)
        .div_euclid(UNITS_PER_CELL)
        + 1;
    for row in top.max(0)..=bottom.min(i32::from(height) - 1) {
        for column in left.max(0)..=right.min(i32::from(width) - 1) {
            take(work)?;
            let cell = CellId::new(column as u16, row as u16);
            if !segment.overlaps_cell(cell) {
                continue;
            }
            for flame in timeline.cell(cell) {
                take(work)?;
                let born = flame.birth < tick || (include_birth && flame.birth == tick);
                if born && flame.expiry.is_none_or(|expiry| tick < expiry) {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

fn hits_newborn(
    timeline: &PhaseTimeline,
    segment: MovementSegment,
    tick: Tick,
    work: &mut WorkBudget,
) -> Result<bool, NoPlan> {
    let (width, height) = timeline.dimensions();
    let left = segment.start().x.div_euclid(UNITS_PER_CELL) - 1;
    let right = segment.end().x.div_euclid(UNITS_PER_CELL) + 1;
    let top = segment.start().y.div_euclid(UNITS_PER_CELL) - 1;
    let bottom = segment.end().y.div_euclid(UNITS_PER_CELL) + 1;
    for row in top.max(0)..=bottom.min(i32::from(height) - 1) {
        for column in left.max(0)..=right.min(i32::from(width) - 1) {
            take(work)?;
            let cell = CellId::new(column as u16, row as u16);
            if !segment.overlaps_cell(cell) {
                continue;
            }
            for flame in timeline.cell(cell) {
                take(work)?;
                if flame.birth == tick && flame.expiry.is_none_or(|expiry| tick < expiry) {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

fn take(work: &mut WorkBudget) -> Result<(), NoPlan> {
    work.try_take(1)
        .map_err(|WorkError::Exhausted| NoPlan::WorkExhausted)
}
