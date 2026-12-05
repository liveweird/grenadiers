use std::{cmp::Reverse, collections::BinaryHeap};

use grenadiers_core::{
    cpu::{
        WorkBudget,
        forecast::{HazardForecast, TickWindow, UncertaintyReason},
    },
    game::{
        CellId, Direction, EffectiveSpeed, Tick,
        types::{TICKS_PER_SECOND, UNITS_PER_CELL},
    },
};

use super::{ControllerRefusal, reactive_alignment, reactive_scene::Scene};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Route {
    pub(super) first: Option<Direction>,
    pub(super) goal: CellId,
}

pub(super) fn refuge(
    observation: &grenadiers_core::cpu::Observation,
    scene: &Scene,
    hazards: &HazardForecast,
    start: Tick,
    work: &mut WorkBudget,
) -> Result<Option<Route>, ControllerRefusal> {
    Ok(traverse(observation, scene, hazards, start, None, true, work)?.0)
}

pub(super) fn refuge_or_progress(
    observation: &grenadiers_core::cpu::Observation,
    scene: &Scene,
    hazards: &HazardForecast,
    start: Tick,
    work: &mut WorkBudget,
) -> Result<(Option<Route>, Option<Route>), ControllerRefusal> {
    traverse(observation, scene, hazards, start, None, true, work)
}

pub(super) fn refuge_preferring(
    observation: &grenadiers_core::cpu::Observation,
    scene: &Scene,
    hazards: &HazardForecast,
    start: Tick,
    preferred: CellId,
    work: &mut WorkBudget,
) -> Result<Option<Route>, ControllerRefusal> {
    Ok(traverse(
        observation,
        scene,
        hazards,
        start,
        Some(preferred),
        true,
        work,
    )?
    .0)
}

pub(super) fn toward(
    observation: &grenadiers_core::cpu::Observation,
    scene: &Scene,
    hazards: &HazardForecast,
    start: Tick,
    goal: CellId,
    work: &mut WorkBudget,
) -> Result<Option<Route>, ControllerRefusal> {
    Ok(traverse(observation, scene, hazards, start, Some(goal), false, work)?.0)
}

pub(super) fn threatened(
    hazards: &HazardForecast,
    cell: CellId,
    start: Tick,
    work: &mut WorkBudget,
) -> Result<bool, ControllerRefusal> {
    let forecast = hazards
        .cell(cell)
        .ok_or(ControllerRefusal::UnsupportedScene)?;
    take(work, forecast.lethal.len() + forecast.uncertainty.len())?;
    let soon = Tick(start.0.saturating_add(24));
    Ok(forecast
        .lethal
        .iter()
        .any(|window| window.start < soon && window.end > start)
        || forecast
            .uncertainty
            .iter()
            .any(|uncertain| unresolved(hazards, uncertain.reason)))
}

pub(super) fn center_progress(
    scene: &Scene,
    hazards: &HazardForecast,
    start: Tick,
    tolerance: u32,
    work: &mut WorkBudget,
) -> Result<Option<Route>, ControllerRefusal> {
    let center = grenadiers_core::game::Position::center(scene.origin);
    let x = scene.own.position.x.abs_diff(center.x);
    let y = scene.own.position.y.abs_diff(center.y);
    let (distance, direction) = if x >= y {
        (
            x,
            if scene.own.position.x > center.x {
                Direction::West
            } else {
                Direction::East
            },
        )
    } else {
        (
            y,
            if scene.own.position.y > center.y {
                Direction::North
            } else {
                Direction::South
            },
        )
    };
    if distance <= tolerance {
        return Ok(None);
    }
    let speed = EffectiveSpeed::from_modifiers(scene.own.speed, 0, false);
    let ticks = (u64::from(distance - tolerance) * u64::from(TICKS_PER_SECOND))
        .div_ceil(u64::from(speed.units_per_second()));
    let end = start
        .0
        .checked_add(ticks)
        .and_then(|tick| tick.checked_add(3))
        .map(Tick)
        .ok_or(ControllerRefusal::UnsupportedScene)?;
    if !footprint_clear_until(scene, hazards, start, end, work)? {
        return Ok(None);
    }
    Ok(Some(Route {
        first: Some(direction),
        goal: scene.origin,
    }))
}

pub(super) fn footprint_safe_through(
    scene: &Scene,
    hazards: &HazardForecast,
    start: Tick,
    work: &mut WorkBudget,
) -> Result<bool, ControllerRefusal> {
    footprint_clear_until(scene, hazards, start, hazards.horizon_end(), work)
}

fn footprint_clear_until(
    scene: &Scene,
    hazards: &HazardForecast,
    start: Tick,
    end: Tick,
    work: &mut WorkBudget,
) -> Result<bool, ControllerRefusal> {
    take(work, 9)?;
    let columns = scene.origin.column.saturating_sub(1)
        ..=scene
            .origin
            .column
            .saturating_add(1)
            .min(scene.width.saturating_sub(1));
    let rows = scene.origin.row.saturating_sub(1)
        ..=scene
            .origin
            .row
            .saturating_add(1)
            .min(scene.height.saturating_sub(1));
    for row in rows {
        for column in columns.clone() {
            let cell = CellId::new(column, row);
            if grenadiers_core::game::geometry::position_overlaps_cell(scene.own.position, cell)
                && !clear_during(hazards, cell, start, end, work)?
            {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

fn traverse(
    observation: &grenadiers_core::cpu::Observation,
    scene: &Scene,
    hazards: &HazardForecast,
    start: Tick,
    target: Option<CellId>,
    refuge: bool,
    work: &mut WorkBudget,
) -> Result<(Option<Route>, Option<Route>), ControllerRefusal> {
    let count = usize::from(scene.width)
        .checked_mul(usize::from(scene.height))
        .ok_or(ControllerRefusal::WorkExhausted)?;
    take(work, count)?;
    let travel = travel_ticks(scene.own.speed);
    let mut arrivals = vec![None; count];
    let mut first = vec![None; count];
    let mut queue = BinaryHeap::new();
    let origin_index = index(scene, scene.origin).ok_or(ControllerRefusal::UnsupportedScene)?;
    arrivals[origin_index] = Some(start);
    queue.push(Reverse((start, scene.origin.row, scene.origin.column)));
    let mut fallback = None;
    let mut progress = None;
    while let Some(Reverse((queued_at, row, column))) = queue.pop() {
        take(work, 1)?;
        let cell = CellId::new(column, row);
        let at = arrivals[index(scene, cell).expect("queued cell is in bounds")]
            .expect("queued cell has an arrival");
        if queued_at != at {
            continue;
        }
        let route = Route {
            first: first[index(scene, cell).expect("reached cell is in bounds")],
            goal: cell,
        };
        if route.first.is_some() {
            progress.get_or_insert(route);
        }
        if refuge && safe_through(hazards, cell, at, hazards.horizon_end(), work)? {
            if target == Some(cell) || target.is_none() {
                return Ok((Some(route), progress));
            }
            fallback.get_or_insert(route);
        } else if !refuge && target == Some(cell) {
            return Ok((Some(route), progress));
        }
        for direction in [
            Direction::North,
            Direction::East,
            Direction::South,
            Direction::West,
        ] {
            take(work, 1)?;
            let Some(next) = adjacent(cell, direction) else {
                continue;
            };
            let Some(next_index) = index(scene, next) else {
                continue;
            };
            if !scene.open(observation, next) {
                continue;
            }
            let alignment = if cell == scene.origin {
                reactive_alignment::steering(
                    scene,
                    direction,
                    observation.parts().rules.settings.turn_assist_units() as u32,
                )
                .1
            } else {
                0
            };
            let Some(arrival) =
                at.0.checked_add(travel)
                    .and_then(|tick| tick.checked_add(alignment))
                    .map(Tick)
            else {
                return Err(ControllerRefusal::UnsupportedScene);
            };
            if !lethal_clear(hazards, cell, at, arrival, work)?
                || !clear_during(hazards, next, at, Tick(arrival.0.saturating_add(3)), work)?
            {
                continue;
            }
            if arrivals[next_index].is_some_and(|known| known <= arrival) {
                continue;
            }
            arrivals[next_index] = Some(arrival);
            first[next_index] =
                first[index(scene, cell).expect("cell is in bounds")].or(Some(direction));
            take(work, 1)?;
            queue.push(Reverse((arrival, next.row, next.column)));
        }
    }
    Ok((fallback, progress))
}

fn lethal_clear(
    hazards: &HazardForecast,
    cell: CellId,
    start: Tick,
    end: Tick,
    work: &mut WorkBudget,
) -> Result<bool, ControllerRefusal> {
    let forecast = hazards
        .cell(cell)
        .ok_or(ControllerRefusal::UnsupportedScene)?;
    take(work, forecast.lethal.len() + forecast.uncertainty.len())?;
    let interval = TickWindow { start, end };
    Ok(!forecast
        .uncertainty
        .iter()
        .any(|uncertain| unresolved(hazards, uncertain.reason))
        && !forecast
            .lethal
            .iter()
            .any(|window| intersects(*window, interval)))
}

fn safe_through(
    hazards: &HazardForecast,
    cell: CellId,
    start: Tick,
    end: Tick,
    work: &mut WorkBudget,
) -> Result<bool, ControllerRefusal> {
    clear_during(hazards, cell, start, end, work)
}

fn clear_during(
    hazards: &HazardForecast,
    cell: CellId,
    start: Tick,
    end: Tick,
    work: &mut WorkBudget,
) -> Result<bool, ControllerRefusal> {
    let forecast = hazards
        .cell(cell)
        .ok_or(ControllerRefusal::UnsupportedScene)?;
    take(
        work,
        forecast.lethal.len() + forecast.blocking.len() + forecast.uncertainty.len(),
    )?;
    let interval = TickWindow { start, end };
    Ok(!forecast
        .uncertainty
        .iter()
        .any(|uncertain| unresolved(hazards, uncertain.reason))
        && !forecast
            .lethal
            .iter()
            .chain(&forecast.blocking)
            .any(|window| intersects(*window, interval)))
}

fn unresolved(hazards: &HazardForecast, reason: UncertaintyReason) -> bool {
    match reason {
        UncertaintyReason::BombMotion(id) => !hazards.stationary_assumptions().contains(&id),
        UncertaintyReason::Trigger(_) | UncertaintyReason::Pause(_) => true,
    }
}

fn travel_ticks(speed: grenadiers_core::game::SpeedLevel) -> u64 {
    let effective = EffectiveSpeed::from_modifiers(speed, 0, false);
    let numerator = u64::try_from(UNITS_PER_CELL).unwrap() * u64::from(TICKS_PER_SECOND);
    numerator.div_ceil(u64::from(effective.units_per_second()))
}

fn index(scene: &Scene, cell: CellId) -> Option<usize> {
    (cell.column < scene.width && cell.row < scene.height)
        .then(|| usize::from(cell.row) * usize::from(scene.width) + usize::from(cell.column))
}

fn adjacent(cell: CellId, direction: Direction) -> Option<CellId> {
    match direction {
        Direction::North => cell
            .row
            .checked_sub(1)
            .map(|row| CellId::new(cell.column, row)),
        Direction::East => cell
            .column
            .checked_add(1)
            .map(|column| CellId::new(column, cell.row)),
        Direction::South => cell
            .row
            .checked_add(1)
            .map(|row| CellId::new(cell.column, row)),
        Direction::West => cell
            .column
            .checked_sub(1)
            .map(|column| CellId::new(column, cell.row)),
    }
}

const fn intersects(left: TickWindow, right: TickWindow) -> bool {
    left.start.0 < right.end.0 && right.start.0 < left.end.0
}

fn take(work: &mut WorkBudget, units: usize) -> Result<(), ControllerRefusal> {
    work.try_take(u32::try_from(units).map_err(|_| ControllerRefusal::WorkExhausted)?)
        .map_err(|_| ControllerRefusal::WorkExhausted)
}
