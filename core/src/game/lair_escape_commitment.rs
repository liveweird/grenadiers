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
pub(super) struct LegEnvironment<'a> {
    pub(super) world: &'a World,
    pub(super) danger: &'a BTreeSet<CellId>,
    pub(super) spike_pits: Option<&'a BTreeSet<CellId>>,
    pub(super) timed: Option<&'a TimedMobHazards>,
    pub(super) tick: Tick,
}

pub(super) fn build_hazards(
    policy: MobNavigationPolicy,
    frozen: bool,
    world: &World,
    tick: Tick,
    budget: &mut WorkBudget,
) -> Option<TimedMobHazards> {
    let movement_work = match policy {
        MobNavigationPolicy::SightEscapeV6 => {
            crate::game::mob_escape::max_search_work(world.arena.cell_count())
        }
        MobNavigationPolicy::SightEscapeV7 => {
            crate::game::mob_escape::max_off_center_search_work(world.arena.cell_count())
        }
        _ => 0,
    };
    let reserved =
        (!frozen && movement_work > 0).then(|| budget.reserve(super::MAX_LAIRS * movement_work));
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
        MobNavigationPolicy::SightEscapeV6 | MobNavigationPolicy::SightEscapeV7 => {
            mob.hazard_escape.map_or_else(
                || {
                    !super::spike_navigation::traversable(
                        destination,
                        world,
                        danger,
                        spike_pits,
                        tick,
                    )
                },
                |commitment| {
                    !current_leg_is_valid(
                        commitment,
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
            )
        }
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

pub(super) fn v7_retreat_direction(
    mob: &mut Mob,
    environment: LegEnvironment<'_>,
    budget: &mut WorkBudget,
) -> Option<u8> {
    let anchor = mob.retreat_anchor?.cell()?;
    let origin = mob.leg_origin.cell()?;
    let anchor_direction = direction_toward(mob.position, Position::center(anchor))?;
    let other = if anchor == origin {
        super::adjacent(origin, direction_index(opposite(anchor_direction)))
    } else {
        origin
    };
    let other_direction = direction_toward(mob.position, Position::center(other))?;
    let candidate = crate::game::mob_escape::off_center_escape_direction(
        crate::game::mob_escape::OffCenterEscapeEnvironment {
            world: environment.world,
            spike_pits: environment.spike_pits,
            timed: environment.timed,
            danger: environment.danger,
            tick: environment.tick,
        },
        budget,
        mob.position,
        mob.residual,
        [
            crate::game::mob_escape::EscapeCenterCandidate {
                direction: anchor_direction,
                cell: anchor,
            },
            crate::game::mob_escape::EscapeCenterCandidate {
                direction: other_direction,
                cell: other,
            },
        ],
    )?;
    mob.heading = candidate.direction;
    mob.retreat_anchor = Some(Position::center(candidate.cell));
    mob.hazard_escape = None;
    Some(direction_index(candidate.direction))
}

fn local_forecast_worsened(
    planned: LocalForecast,
    destination: CellId,
    danger: &BTreeSet<CellId>,
    timed: Option<&TimedMobHazards>,
) -> bool {
    let current_destination = timed.and_then(|hazards| hazards.deadline(destination));
    match planned {
        LocalForecast::Timed(planned_destination) if timed.is_some() => {
            deadline_advanced(planned_destination, current_destination)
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

fn direction_toward(position: Position, target: Position) -> Option<Direction> {
    if position.x < target.x && position.y == target.y {
        Some(Direction::East)
    } else if position.x > target.x && position.y == target.y {
        Some(Direction::West)
    } else if position.y < target.y && position.x == target.x {
        Some(Direction::South)
    } else if position.y > target.y && position.x == target.x {
        Some(Direction::North)
    } else {
        None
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
