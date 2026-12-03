use std::collections::BTreeSet;

use super::Mob;
use crate::game::MobNavigationPolicy;
use crate::game::input::Direction;
use crate::game::mob_hazards::{TimedMobHazards, WorkBudget};
use crate::game::types::{CellId, Position, Tick};
use crate::game::world::World;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LocalForecast {
    Timed(Option<Tick>),
    Potential(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct EscapeCommitment {
    destination: CellId,
    forecast: LocalForecast,
}

#[derive(Clone, Copy)]
struct LegEnvironment<'a> {
    world: &'a World,
    danger: &'a BTreeSet<CellId>,
    spike_pits: Option<&'a BTreeSet<CellId>>,
    timed: Option<&'a TimedMobHazards>,
    tick: Tick,
}

pub(super) fn build_hazards(
    policy: MobNavigationPolicy,
    frozen: bool,
    world: &World,
    tick: Tick,
    budget: &mut WorkBudget,
) -> Option<TimedMobHazards> {
    let reserved = (policy == MobNavigationPolicy::SightEscapeV6 && !frozen).then(|| {
        budget.reserve(
            super::MAX_LAIRS * crate::game::mob_escape::max_search_work(world.arena.cell_count()),
        )
    });
    let timed = (policy.has_timed_escape_navigation() && !frozen)
        .then(|| TimedMobHazards::build(world, tick, budget))
        .flatten();
    if let Some(reserved) = reserved {
        budget.reclaim(reserved);
    }
    timed
}

pub(super) fn plan_direction(
    mob: &mut Mob,
    world: &World,
    danger: &BTreeSet<CellId>,
    spike_pits: Option<&BTreeSet<CellId>>,
    timed: Option<&TimedMobHazards>,
    tick: Tick,
    budget: &mut WorkBudget,
) -> Option<u8> {
    let origin = mob.position.cell()?;
    let (direction, forecast) = if let Some(hazards) = timed {
        let direction = crate::game::mob_escape::escape_direction(
            crate::game::mob_escape::EscapeEnvironment {
                world,
                spike_pits,
                hazards,
                tick,
            },
            budget,
            mob.position,
            mob.residual,
        )?;
        let destination = super::adjacent(origin, direction);
        (
            direction,
            LocalForecast::Timed(hazards.deadline(destination)),
        )
    } else {
        let direction = crate::game::mob_escape::potential_escape_direction(
            crate::game::mob_escape::PotentialEscapeEnvironment {
                world,
                spike_pits,
                danger,
                tick,
            },
            budget,
            mob.position,
        )?;
        let destination = super::adjacent(origin, direction);
        (
            direction,
            LocalForecast::Potential(danger.contains(&destination)),
        )
    };
    mob.hazard_escape = Some(EscapeCommitment {
        destination: super::adjacent(origin, direction),
        forecast,
    });
    Some(direction)
}

fn current_leg_is_valid(
    commitment: EscapeCommitment,
    origin: CellId,
    destination: CellId,
    environment: LegEnvironment<'_>,
) -> bool {
    commitment.destination == destination
        && crate::game::mob_escape::traversable(
            destination,
            environment.world,
            environment.spike_pits,
            environment.tick,
        )
        && !local_forecast_worsened(
            commitment.forecast,
            origin,
            destination,
            environment.danger,
            environment.timed,
        )
}

pub(super) fn blocked_leg_retreat_direction(
    mob: &mut Mob,
    policy: MobNavigationPolicy,
    world: &World,
    danger: &BTreeSet<CellId>,
    spike_pits: Option<&BTreeSet<CellId>>,
    timed: Option<&TimedMobHazards>,
    tick: Tick,
) -> Option<u8> {
    let cell = mob.position.cell()?;
    if !policy.has_sight_navigation() || mob.position == Position::center(cell) {
        return None;
    }
    let origin = mob.leg_origin.cell()?;
    let destination = super::adjacent(origin, direction_index(mob.heading));
    let blocked = match policy {
        MobNavigationPolicy::SightPatrolV5 => {
            !super::spike_navigation::traversable(destination, world, danger, spike_pits, tick)
        }
        MobNavigationPolicy::SightEscapeV6 => mob.hazard_escape.map_or_else(
            || !super::spike_navigation::traversable(destination, world, danger, spike_pits, tick),
            |commitment| {
                !current_leg_is_valid(
                    commitment,
                    origin,
                    destination,
                    LegEnvironment {
                        world,
                        danger,
                        spike_pits,
                        timed,
                        tick,
                    },
                )
            },
        ),
        _ => false,
    };
    if !blocked {
        return None;
    }
    mob.heading = opposite(mob.heading);
    mob.retreat_anchor = Some(mob.leg_origin);
    mob.hazard_escape = None;
    Some(direction_index(mob.heading))
}

fn local_forecast_worsened(
    planned: LocalForecast,
    origin: CellId,
    destination: CellId,
    danger: &BTreeSet<CellId>,
    timed: Option<&TimedMobHazards>,
) -> bool {
    let current_origin = timed.and_then(|hazards| hazards.deadline(origin));
    let current_destination = timed.and_then(|hazards| hazards.deadline(destination));
    match planned {
        LocalForecast::Timed(planned_destination) if timed.is_some() => {
            deadline_advanced(planned_destination, current_destination)
                && !origin_is_strictly_more_urgent(current_origin, current_destination)
        }
        LocalForecast::Timed(planned_destination) => {
            planned_destination.is_none() && danger.contains(&destination)
        }
        LocalForecast::Potential(planned_destination) => {
            !planned_destination && danger.contains(&destination)
        }
    }
}

const fn deadline_advanced(planned: Option<Tick>, current: Option<Tick>) -> bool {
    match (planned, current) {
        (None, Some(_)) => true,
        (Some(planned), Some(current)) => current.0 < planned.0,
        _ => false,
    }
}

const fn origin_is_strictly_more_urgent(origin: Option<Tick>, destination: Option<Tick>) -> bool {
    match (origin, destination) {
        (Some(origin), Some(destination)) => origin.0 < destination.0,
        _ => false,
    }
}

const fn direction_index(direction: Direction) -> u8 {
    match direction {
        Direction::North => 0,
        Direction::East => 1,
        Direction::South => 2,
        Direction::West => 3,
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

#[cfg(test)]
impl EscapeCommitment {
    pub(super) const fn for_test(destination: CellId) -> Self {
        Self {
            destination,
            forecast: LocalForecast::Potential(true),
        }
    }
}
