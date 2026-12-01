use std::collections::BTreeSet;

use crate::game::input::Direction;
use crate::game::simulation::Actor;
use crate::game::types::{CellId, Tick};
use crate::game::world::World;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SightTarget {
    pub(super) rank: usize,
    pub(super) cell: CellId,
}

#[derive(Clone, Copy)]
enum TargetBearing {
    SameCell,
    Direction(u8),
}

pub(super) fn targets(actors: &[Actor], target_order: &[usize], tick: Tick) -> Vec<SightTarget> {
    target_order
        .iter()
        .enumerate()
        .filter_map(|(rank, &index)| {
            let actor = &actors[index];
            (actor.alive() && !actor.effects().hidden_from_opponents(tick))
                .then(|| actor.position().cell())
                .flatten()
                .map(|cell| SightTarget { rank, cell })
        })
        .collect()
}

pub(super) fn choose_direction(
    origin: CellId,
    heading: Direction,
    world: &World,
    danger: &BTreeSet<CellId>,
    spike_pits: Option<&BTreeSet<CellId>>,
    targets: &[SightTarget],
    tick: Tick,
) -> Option<u8> {
    match visible_target(origin, world, targets) {
        Some(TargetBearing::SameCell) => None,
        Some(TargetBearing::Direction(direction))
            if traversable(origin, direction, world, danger, spike_pits, tick) =>
        {
            Some(direction)
        }
        _ => patrol_direction(origin, heading, world, danger, spike_pits, tick),
    }
}

fn visible_target(origin: CellId, world: &World, targets: &[SightTarget]) -> Option<TargetBearing> {
    targets
        .iter()
        .filter_map(|target| {
            let (direction, distance) = bearing(origin, target.cell)?;
            line_is_clear(origin, direction, distance, world).then_some((
                distance,
                target.rank,
                direction,
            ))
        })
        .min_by_key(|&(distance, rank, _)| (distance, rank))
        .map(|(_, _, direction)| direction)
}

fn bearing(origin: CellId, target: CellId) -> Option<(TargetBearing, u16)> {
    if origin == target {
        return Some((TargetBearing::SameCell, 0));
    }
    if origin.column == target.column {
        if origin.row < target.row {
            Some((TargetBearing::Direction(2), target.row - origin.row))
        } else {
            Some((TargetBearing::Direction(0), origin.row - target.row))
        }
    } else if origin.row == target.row {
        if origin.column < target.column {
            Some((TargetBearing::Direction(1), target.column - origin.column))
        } else {
            Some((TargetBearing::Direction(3), origin.column - target.column))
        }
    } else {
        None
    }
}

fn line_is_clear(origin: CellId, direction: TargetBearing, distance: u16, world: &World) -> bool {
    let TargetBearing::Direction(direction) = direction else {
        return true;
    };
    (1..=distance).all(|offset| {
        let cell = step(origin, direction, offset);
        world.arena.terrain(cell) == Some(super::Terrain::Floor)
            && !world.arena.blocks().contains(&cell)
            && !world.bombs.values().any(|bomb| bomb.cell() == cell)
            && !world.oil.unlit(cell)
    })
}

fn patrol_direction(
    origin: CellId,
    heading: Direction,
    world: &World,
    danger: &BTreeSet<CellId>,
    spike_pits: Option<&BTreeSet<CellId>>,
    tick: Tick,
) -> Option<u8> {
    let forward = direction_index(heading);
    [
        forward,
        (forward + 3) % 4,
        (forward + 1) % 4,
        (forward + 2) % 4,
    ]
    .into_iter()
    .find(|&direction| traversable(origin, direction, world, danger, spike_pits, tick))
}

fn traversable(
    origin: CellId,
    direction: u8,
    world: &World,
    danger: &BTreeSet<CellId>,
    spike_pits: Option<&BTreeSet<CellId>>,
    tick: Tick,
) -> bool {
    super::spike_navigation::traversable(
        super::adjacent(origin, direction),
        world,
        danger,
        spike_pits,
        tick,
    )
}

fn step(origin: CellId, direction: u8, distance: u16) -> CellId {
    match direction {
        0 => CellId::new(origin.column, origin.row - distance),
        1 => CellId::new(origin.column + distance, origin.row),
        2 => CellId::new(origin.column, origin.row + distance),
        _ => CellId::new(origin.column - distance, origin.row),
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

#[cfg(test)]
#[path = "lair_sight_navigation_tests.rs"]
mod tests;
