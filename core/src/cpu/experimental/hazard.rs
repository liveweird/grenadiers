use crate::cpu::forecast::TickWindow;
use crate::cpu::{WorkBudget, WorkError};
#[cfg(test)]
use crate::game::Tick;

use super::motion::MotionError;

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
