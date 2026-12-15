use std::collections::VecDeque;

use crate::game::types::{HALF_FOOTPRINT, UNITS_PER_CELL};
use crate::game::{CellId, Direction, Position};

use super::mob_graph_geometry::GraphWaypoint;

pub(super) const DIRECTIONS: [Direction; 4] = [
    Direction::North,
    Direction::East,
    Direction::South,
    Direction::West,
];
pub(super) const THREAT_REACH: i32 = 2 * UNITS_PER_CELL + HALF_FOOTPRINT;
pub(super) const PUBLIC_GRAPH_CELL_WORK: usize = 32;

pub(super) fn two_core(width: u16, height: u16, open: &[bool]) -> Vec<bool> {
    let index =
        |cell: CellId| usize::from(cell.row) * usize::from(width) + usize::from(cell.column);
    let contains = |cell: CellId| cell.column < width && cell.row < height;
    let mut core = open.to_vec();
    let mut degree = vec![0_u8; open.len()];
    let mut queue = VecDeque::new();
    for row in 0..height {
        for column in 0..width {
            let cell = CellId::new(column, row);
            let at = index(cell);
            if !core[at] {
                continue;
            }
            degree[at] = DIRECTIONS
                .into_iter()
                .filter_map(|direction| adjacent(cell, direction))
                .filter(|next| contains(*next) && core[index(*next)])
                .count() as u8;
            if degree[at] < 2 {
                queue.push_back(cell);
            }
        }
    }
    while let Some(cell) = queue.pop_front() {
        let at = index(cell);
        if !core[at] || degree[at] >= 2 {
            continue;
        }
        core[at] = false;
        for next in DIRECTIONS
            .into_iter()
            .filter_map(|direction| adjacent(cell, direction))
        {
            if contains(next) && core[index(next)] {
                let next_index = index(next);
                degree[next_index] = degree[next_index].saturating_sub(1);
                if degree[next_index] < 2 {
                    queue.push_back(next);
                }
            }
        }
    }
    core
}

pub(super) fn approaching(actor: Position, mob: Position, heading: Direction) -> bool {
    approaching_distance(actor, mob, heading).is_some()
}

pub(super) fn approaching_distance(
    actor: Position,
    mob: Position,
    heading: Direction,
) -> Option<i32> {
    let (lateral, longitudinal) = match heading {
        Direction::North => ((mob.x - actor.x).abs(), mob.y - actor.y),
        Direction::East => ((mob.y - actor.y).abs(), actor.x - mob.x),
        Direction::South => ((mob.x - actor.x).abs(), actor.y - mob.y),
        Direction::West => ((mob.y - actor.y).abs(), mob.x - actor.x),
    };
    (lateral < 2 * HALF_FOOTPRINT && (1..=THREAT_REACH).contains(&longitudinal))
        .then_some(longitudinal)
}

pub(super) fn straight_distance(from: CellId, waypoint: GraphWaypoint) -> Option<u16> {
    match waypoint.direction {
        Direction::North
            if from.column == waypoint.cell.column && waypoint.cell.row <= from.row =>
        {
            Some(from.row - waypoint.cell.row)
        }
        Direction::East if from.row == waypoint.cell.row && waypoint.cell.column >= from.column => {
            Some(waypoint.cell.column - from.column)
        }
        Direction::South
            if from.column == waypoint.cell.column && waypoint.cell.row >= from.row =>
        {
            Some(waypoint.cell.row - from.row)
        }
        Direction::West if from.row == waypoint.cell.row && waypoint.cell.column <= from.column => {
            Some(from.column - waypoint.cell.column)
        }
        _ => None,
    }
}

pub(super) const fn opposite(direction: Direction) -> Direction {
    match direction {
        Direction::North => Direction::South,
        Direction::East => Direction::West,
        Direction::South => Direction::North,
        Direction::West => Direction::East,
    }
}

pub(super) fn adjacent(cell: CellId, direction: Direction) -> Option<CellId> {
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

pub(super) const fn direction_rank(direction: Direction) -> u8 {
    match direction {
        Direction::North => 0,
        Direction::East => 1,
        Direction::South => 2,
        Direction::West => 3,
    }
}

pub(super) const fn cell_distance(left: CellId, right: CellId) -> u16 {
    left.column.abs_diff(right.column) + left.row.abs_diff(right.row)
}
