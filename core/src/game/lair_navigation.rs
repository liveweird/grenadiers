use std::collections::{BTreeSet, VecDeque};

use super::Mob;
use crate::game::MobNavigationPolicy;
use crate::game::geometry::{MovementSegment, MovementTrace};
use crate::game::input::Direction;
use crate::game::mob_hazards::{TimedMobHazards, WorkBudget};
use crate::game::movement_collision::{ObstacleAccess, allowed_distance};
use crate::game::simulation::Actor;
use crate::game::types::{CellId, Position, TICKS_PER_SECOND, Tick};
use crate::game::world::World;

type Distances = Vec<Option<u16>>;

#[derive(Clone, Copy)]
pub(super) struct NavigationHazards<'a> {
    danger: &'a BTreeSet<CellId>,
    spike_pits: Option<&'a BTreeSet<CellId>>,
    timed: Option<&'a TimedMobHazards>,
}

impl<'a> NavigationHazards<'a> {
    pub(super) const fn new(
        danger: &'a BTreeSet<CellId>,
        spike_pits: Option<&'a BTreeSet<CellId>>,
    ) -> Self {
        Self {
            danger,
            spike_pits,
            timed: None,
        }
    }

    pub(super) const fn with_timed(mut self, timed: Option<&'a TimedMobHazards>) -> Self {
        self.timed = timed;
        self
    }
}

#[derive(Clone, Copy)]
pub(super) struct NavigationParameters<'a> {
    pub(super) tick: Tick,
    pub(super) policy: MobNavigationPolicy,
    pub(super) sight_targets: &'a [super::sight_navigation::SightTarget],
}

pub(super) fn target_searches(
    world: &World,
    actors: &[Actor],
    target_order: &[usize],
    tick: Tick,
    danger: &BTreeSet<CellId>,
    spike_pits: Option<&BTreeSet<CellId>>,
) -> Vec<(usize, Distances)> {
    target_order
        .iter()
        .enumerate()
        .filter_map(|(rank, &index)| {
            let actor = &actors[index];
            (actor.alive() && !actor.effects().hidden_from_opponents(tick)).then_some((rank, actor))
        })
        .filter_map(|(rank, actor)| {
            actor.position().cell().and_then(|cell| {
                super::spike_navigation::traversable(cell, world, danger, spike_pits, tick)
                    .then(|| (rank, bfs(world, cell, danger, spike_pits, tick)))
            })
        })
        .collect()
}

fn bfs(
    world: &World,
    start: CellId,
    danger: &BTreeSet<CellId>,
    spike_pits: Option<&BTreeSet<CellId>>,
    tick: Tick,
) -> Distances {
    let mut distances = vec![None; world.arena.cell_count()];
    let mut pending = VecDeque::from([start]);
    distances[cell_index(world, start)] = Some(0);
    while let Some(cell) = pending.pop_front() {
        let distance = distances[cell_index(world, cell)].expect("queued cells are visited");
        for direction in 0..4 {
            let next = super::adjacent(cell, direction);
            let index = cell_index(world, next);
            if distances[index].is_none()
                && super::spike_navigation::traversable(next, world, danger, spike_pits, tick)
            {
                distances[index] = Some(distance + 1);
                pending.push_back(next);
            }
        }
    }
    distances
}

fn cell_index(world: &World, cell: CellId) -> usize {
    usize::from(cell.row) * usize::from(world.arena.width()) + usize::from(cell.column)
}

pub(super) fn advance_mob(
    mob: &mut Mob,
    world: &World,
    hazards: NavigationHazards<'_>,
    searches: &[(usize, Distances)],
    frozen: bool,
    parameters: NavigationParameters<'_>,
    budget: &mut WorkBudget,
) -> MovementTrace {
    let mut trace = MovementTrace::new(mob.position);
    if frozen {
        mob.residual = 0;
        return trace;
    }
    let Some(cell) = mob.position.cell() else {
        return trace;
    };
    let center = Position::center(cell);
    if mob.retreat_anchor == Some(mob.position) {
        mob.retreat_anchor = None;
        mob.leg_origin = mob.position;
        mob.hazard_escape_leg = false;
    } else if mob.retreat_anchor.is_none() && mob.position == center {
        mob.leg_origin = center;
        mob.hazard_escape_leg = false;
    }
    let direction = choose_direction(mob, world, hazards, searches, cell, parameters, budget);
    let Some(direction) = direction else {
        mob.residual = 0;
        return trace;
    };
    let direction = directions()[usize::from(direction)];
    let numerator = mob.residual + super::MOB_UNITS_PER_SECOND;
    let mut distance = i32::from(numerator / TICKS_PER_SECOND);
    mob.residual = numerator % TICKS_PER_SECOND;
    if let Some(anchor) = mob.retreat_anchor {
        distance = distance.min(distance_to_target(mob.position, anchor, direction));
    }
    distance = allowed_distance(
        world,
        mob.position,
        direction,
        distance,
        &BTreeSet::new(),
        ObstacleAccess {
            can_pass: false,
            soft_grace: &BTreeSet::new(),
            oil_grace: &BTreeSet::new(),
        },
    );
    distance = super::spike_navigation::allowed_distance(
        mob.position,
        direction,
        distance,
        hazards.spike_pits,
    );
    let start = mob.position;
    match direction {
        Direction::North => mob.position.y -= distance,
        Direction::East => mob.position.x += distance,
        Direction::South => mob.position.y += distance,
        Direction::West => mob.position.x -= distance,
    }
    mob.heading = direction;
    if mob.position != start {
        trace.push(MovementSegment::new(start, mob.position));
    }
    trace
}

fn choose_direction(
    mob: &mut Mob,
    world: &World,
    hazards: NavigationHazards<'_>,
    searches: &[(usize, Distances)],
    cell: CellId,
    parameters: NavigationParameters<'_>,
    budget: &mut WorkBudget,
) -> Option<u8> {
    let NavigationParameters {
        tick,
        policy,
        sight_targets,
    } = parameters;
    if policy.has_escape_navigation()
        && let Some(pits) = hazards.spike_pits
        && let Some(direction) =
            super::spike_navigation::escape_direction(mob, world, hazards.danger, pits, tick)
    {
        return direction;
    }
    if policy.has_timed_escape_navigation()
        && let Some(timed) = hazards.timed
        && let Some(direction) = crate::game::mob_escape::escape_direction(
            crate::game::mob_escape::EscapeEnvironment {
                world,
                spike_pits: hazards.spike_pits,
                hazards: timed,
                tick,
            },
            budget,
            mob.position,
            mob.residual,
        )
    {
        if policy == MobNavigationPolicy::SightEscapeV6 {
            mob.hazard_escape_leg = true;
        }
        return Some(direction);
    }
    if policy == MobNavigationPolicy::SightEscapeV6
        && hazards.timed.is_none()
        && let Some(direction) = crate::game::mob_escape::potential_escape_direction(
            crate::game::mob_escape::PotentialEscapeEnvironment {
                world,
                spike_pits: hazards.spike_pits,
                danger: hazards.danger,
                tick,
            },
            budget,
            mob.position,
        )
    {
        mob.hazard_escape_leg = true;
        return Some(direction);
    }
    if let Some(anchor) = mob.retreat_anchor {
        if !policy.has_escape_navigation()
            || anchor.cell().is_some_and(|cell| {
                !hazards.danger.contains(&cell)
                    && !hazards
                        .spike_pits
                        .is_some_and(|pits| super::spike_navigation::overlaps(anchor, pits))
            })
        {
            return Some(direction_index(mob.heading));
        }
        let center = Position::center(cell);
        let (heading, anchor) = if super::spike_navigation::traversable(
            cell,
            world,
            hazards.danger,
            hazards.spike_pits,
            tick,
        ) && mob.position != center
        {
            (super::direction_toward(mob.position, center), center)
        } else {
            let heading = opposite(mob.heading);
            let direction = direction_index(heading);
            let next = super::adjacent(cell, direction);
            if !super::spike_navigation::traversable(
                next,
                world,
                hazards.danger,
                hazards.spike_pits,
                tick,
            ) {
                return None;
            }
            (heading, Position::center(next))
        };
        mob.heading = heading;
        mob.retreat_anchor = Some(anchor);
        mob.hazard_escape_leg = false;
        return Some(direction_index(heading));
    }
    if mob.position != mob.leg_origin
        && hazards.danger.contains(&cell)
        && (policy == MobNavigationPolicy::LegacyV1
            || mob
                .leg_origin
                .cell()
                .is_some_and(|origin| !hazards.danger.contains(&origin)))
    {
        mob.retreat_anchor = Some(mob.leg_origin);
        mob.hazard_escape_leg = false;
        return Some(direction_index(opposite(mob.heading)));
    }
    if policy == MobNavigationPolicy::SightPatrolV5
        && mob.position != Position::center(cell)
        && let Some(origin) = mob.leg_origin.cell()
    {
        let destination = super::adjacent(origin, direction_index(mob.heading));
        if !super::spike_navigation::traversable(
            destination,
            world,
            hazards.danger,
            hazards.spike_pits,
            tick,
        ) {
            mob.heading = opposite(mob.heading);
            mob.retreat_anchor = Some(mob.leg_origin);
            return Some(direction_index(mob.heading));
        }
    }
    if policy == MobNavigationPolicy::SightEscapeV6
        && mob.position != Position::center(cell)
        && let Some(origin) = mob.leg_origin.cell()
    {
        let destination = super::adjacent(origin, direction_index(mob.heading));
        let blocked = if mob.hazard_escape_leg {
            !crate::game::mob_escape::traversable(destination, world, hazards.spike_pits, tick)
        } else {
            !super::spike_navigation::traversable(
                destination,
                world,
                hazards.danger,
                hazards.spike_pits,
                tick,
            )
        };
        if blocked {
            mob.heading = opposite(mob.heading);
            mob.retreat_anchor = Some(mob.leg_origin);
            mob.hazard_escape_leg = false;
            return Some(direction_index(mob.heading));
        }
    }
    if mob.position != Position::center(cell) {
        return Some(direction_index(mob.heading));
    }
    if hazards.danger.contains(&cell) {
        return (0..4).find(|&dir| {
            super::spike_navigation::traversable(
                super::adjacent(cell, dir),
                world,
                hazards.danger,
                hazards.spike_pits,
                tick,
            )
        });
    }
    if policy.has_sight_navigation() {
        return super::sight_navigation::choose_direction(
            cell,
            mob.heading,
            world,
            hazards.danger,
            hazards.spike_pits,
            sight_targets,
            tick,
        );
    }
    searches
        .iter()
        .filter_map(|(actor, distances)| {
            distances[cell_index(world, cell)].map(|distance| (distance, *actor, distances))
        })
        .min_by_key(|(distance, actor, _)| (*distance, *actor))
        .and_then(|(_, _, distances)| {
            let current = distances[cell_index(world, cell)]?;
            if policy == MobNavigationPolicy::ReachedTargetV4 && current == 0 {
                return None;
            }
            (0..4).find(|&dir| {
                let next = super::adjacent(cell, dir);
                distances[cell_index(world, next)] == current.checked_sub(1)
            })
        })
}

const fn directions() -> [Direction; 4] {
    [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West,
    ]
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

fn distance_to_target(position: Position, target: Position, direction: Direction) -> i32 {
    match direction {
        Direction::North => position.y.saturating_sub(target.y),
        Direction::East => target.x.saturating_sub(position.x),
        Direction::South => target.y.saturating_sub(position.y),
        Direction::West => position.x.saturating_sub(target.x),
    }
    .max(0)
}

pub(crate) fn traces_contact_actor(traces: &[MovementTrace], actor: Position) -> bool {
    traces.iter().any(|trace| {
        trace
            .segments()
            .any(|segment| crate::game::stationary_contact_entry(segment, actor))
    })
}

pub(crate) fn actor_trace_contacts_mobs(trace: &MovementTrace, mobs: &[Mob]) -> bool {
    mobs.iter().any(|mob| {
        trace
            .segments()
            .any(|segment| crate::game::stationary_contact_entry(segment, mob.position))
    })
}

pub(crate) fn actor_segment_contacts_mobs(segment: MovementSegment, mobs: &[Mob]) -> bool {
    mobs.iter()
        .any(|mob| crate::game::stationary_sweep_contact(segment, mob.position))
}

pub(crate) fn actor_position_contacts_mobs(position: Position, mobs: &[Mob]) -> bool {
    mobs.iter().any(|mob| {
        (i64::from(position.x) - i64::from(mob.position.x)).abs()
            < i64::from(crate::game::types::HALF_FOOTPRINT) * 2
            && (i64::from(position.y) - i64::from(mob.position.y)).abs()
                < i64::from(crate::game::types::HALF_FOOTPRINT) * 2
    })
}

#[cfg(test)]
#[path = "lair_navigation_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "lair_navigation_policy_tests.rs"]
mod policy_tests;

#[cfg(test)]
#[path = "lair_reached_target_tests.rs"]
mod reached_target_tests;
