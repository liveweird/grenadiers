use crate::cpu::forecast::{HazardForecast, TickWindow};
use crate::cpu::{WorkBudget, WorkError};
use crate::game::types::UNITS_PER_CELL;
use crate::game::{CellId, MovementSegment, MovementTrace, Position, Tick};

use super::motion::MotionError;

pub(super) fn lethal(
    forecast: &HazardForecast,
    trace: &MovementTrace,
    position: Position,
    tick: Tick,
    work: &mut WorkBudget,
) -> Result<bool, MotionError> {
    if trace.is_empty() {
        return lethal_segment(
            forecast,
            MovementSegment::new(position, position),
            tick,
            work,
        );
    }
    for segment in trace.segments() {
        if lethal_segment(forecast, segment, tick, work)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn lethal_segment(
    forecast: &HazardForecast,
    segment: MovementSegment,
    tick: Tick,
    work: &mut WorkBudget,
) -> Result<bool, MotionError> {
    let (width, height) = forecast.dimensions();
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
            take(work, 1)?;
            let cell = CellId::new(column as u16, row as u16);
            if segment.overlaps_cell(cell)
                && let Some(cell_forecast) = forecast.cell(cell)
                && windows_intersect_charged(
                    &cell_forecast.lethal,
                    TickWindow {
                        start: tick,
                        end: Tick(tick.0.saturating_add(1)),
                    },
                    work,
                )?
            {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

#[cfg(test)]
pub(super) fn windows_contain_charged(
    windows: &[TickWindow],
    tick: Tick,
    work: &mut WorkBudget,
) -> Result<bool, MotionError> {
    windows_intersect_charged(
        windows,
        TickWindow {
            start: tick,
            end: Tick(tick.0.saturating_add(1)),
        },
        work,
    )
}

pub(super) fn windows_intersect_charged(
    windows: &[TickWindow],
    query: TickWindow,
    work: &mut WorkBudget,
) -> Result<bool, MotionError> {
    for window in windows {
        take(work, 1)?;
        if intersects(*window, query) {
            return Ok(true);
        }
    }
    Ok(false)
}

const fn intersects(left: TickWindow, right: TickWindow) -> bool {
    left.start.0 < right.end.0 && right.start.0 < left.end.0
}

fn take(work: &mut WorkBudget, units: u32) -> Result<(), MotionError> {
    work.try_take(units)
        .map_err(|WorkError::Exhausted| MotionError::WorkExhausted)
}
