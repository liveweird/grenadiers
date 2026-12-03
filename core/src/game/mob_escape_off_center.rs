use std::collections::BTreeSet;

use super::geometry::MovementSegment;
use super::input::Direction;
use super::lairs::MOB_UNITS_PER_SECOND;
use super::mob_escape::{
    EscapeForecast, SearchEnvironment, clears_cell_before_deadline, max_search_work,
    search_direction, traversable,
};
use super::mob_hazards::{TimedMobHazards, WorkBudget};
use super::types::{CellId, Position, TICKS_PER_SECOND, Tick};
use super::world::World;

#[derive(Clone, Copy)]
pub(crate) struct OffCenterEscapeEnvironment<'a> {
    pub(crate) world: &'a World,
    pub(crate) spike_pits: Option<&'a BTreeSet<CellId>>,
    pub(crate) timed: Option<&'a TimedMobHazards>,
    pub(crate) danger: &'a BTreeSet<CellId>,
    pub(crate) tick: Tick,
}

#[derive(Clone, Copy)]
pub(crate) struct EscapeCenterCandidate {
    pub(crate) direction: Direction,
    pub(crate) cell: CellId,
}

pub(crate) const fn max_off_center_search_work(cell_count: usize) -> usize {
    max_search_work(cell_count)
        .saturating_add(cell_count)
        .saturating_mul(2)
}

pub(crate) fn off_center_escape_direction(
    environment: OffCenterEscapeEnvironment<'_>,
    budget: &mut WorkBudget,
    position: Position,
    residual: u16,
    candidates: [EscapeCenterCandidate; 2],
) -> Option<EscapeCenterCandidate> {
    let search_environment = SearchEnvironment {
        world: environment.world,
        spike_pits: environment.spike_pits,
        tick: environment.tick,
    };
    let forecast = environment.timed.map_or(
        EscapeForecast::Potential(environment.danger),
        EscapeForecast::Timed,
    );
    candidates.into_iter().find(|candidate| {
        candidate_is_viable(
            search_environment,
            forecast,
            budget,
            position,
            residual,
            *candidate,
        )
    })
}

fn candidate_is_viable(
    environment: SearchEnvironment<'_>,
    forecast: EscapeForecast<'_>,
    budget: &mut WorkBudget,
    position: Position,
    residual: u16,
    candidate: EscapeCenterCandidate,
) -> bool {
    if !traversable(
        candidate.cell,
        environment.world,
        environment.spike_pits,
        environment.tick,
    ) {
        return false;
    }
    let center = Position::center(candidate.cell);
    let Some((arrival_tick, arrival_residual)) = center_arrival(
        position,
        center,
        candidate.direction,
        residual,
        environment.tick,
    ) else {
        return false;
    };
    if let EscapeForecast::Timed(hazards) = forecast {
        let transit = MovementSegment::new(position, center);
        for cell in hazards.cells() {
            if budget.charge().is_none() {
                return false;
            }
            if transit.overlaps_cell(cell)
                && !hazards.deadline(cell).is_some_and(|deadline| {
                    clears_cell_before_deadline(
                        position,
                        candidate.direction,
                        cell,
                        residual,
                        environment.tick,
                        deadline,
                    ) == Some(true)
                })
            {
                return false;
            }
        }
    }
    if !forecast.contains(candidate.cell) {
        return true;
    }
    search_direction(
        SearchEnvironment {
            tick: arrival_tick,
            ..environment
        },
        forecast,
        budget,
        center,
        arrival_residual,
    )
    .is_some()
}

fn center_arrival(
    position: Position,
    center: Position,
    direction: Direction,
    residual: u16,
    tick: Tick,
) -> Option<(Tick, u16)> {
    let distance = match direction {
        Direction::North if position.x == center.x && position.y >= center.y => {
            position.y - center.y
        }
        Direction::East if position.y == center.y && position.x <= center.x => {
            center.x - position.x
        }
        Direction::South if position.x == center.x && position.y <= center.y => {
            center.y - position.y
        }
        Direction::West if position.y == center.y && position.x >= center.x => {
            position.x - center.x
        }
        _ => return None,
    };
    let numerator = i64::from(distance)
        .checked_mul(i64::from(TICKS_PER_SECOND))?
        .checked_sub(i64::from(residual))?
        .max(0);
    let speed = i64::from(MOB_UNITS_PER_SECOND);
    let updates = numerator.checked_add(speed - 1)?.checked_div(speed)?;
    let updates = u64::try_from(updates).ok()?;
    let arrival_tick = Tick(tick.0.checked_add(updates)?);
    let arrival_residual = (u64::from(residual)
        + updates.checked_mul(u64::from(MOB_UNITS_PER_SECOND))?)
        % u64::from(TICKS_PER_SECOND);
    Some((arrival_tick, u16::try_from(arrival_residual).ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_candidate_transit_scans_and_searches_fit_the_shared_budget() {
        let per_mob = max_off_center_search_work(195);
        assert_eq!(per_mob, 2_348);
        assert!(
            super::super::lairs::MAX_LAIRS * per_mob
                <= super::super::mob_hazards::MOB_NAVIGATION_WORK
        );
    }
}
