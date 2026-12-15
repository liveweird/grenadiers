use crate::cpu::routing::CERTIFIED_MOVE_UPDATES;
use crate::cpu::{Observation, VisibleActor, WorkBudget};
use crate::game::types::TICKS_PER_SECOND;
use crate::game::{CellId, Direction, EntityId, Position, SpeedLevel};

use super::mob_graph_geometry::{GraphPursuit, GraphWaypoint, PublicGraph};
use super::mob_graph_geometry_primitives::*;

/// Finds the first core junction ahead of a stopped actor when a visible mob
/// approaches through one clear perpendicular intersection behind it.
pub(super) fn stopped_corridor_graph_egress(
    observation: &Observation,
    actor: &VisibleActor,
    work: &mut WorkBudget,
) -> Option<GraphPursuit> {
    let origin = actor.position.cell()?;
    let mobs = observation.respawn_lairs()?.mobs();
    work.try_take(u32::try_from(mobs.len()).ok()?).ok()?;
    if !mobs.iter().any(|mob| {
        !mob.frozen
            && one_turn_approach(actor.position, actor.heading, mob.position, mob.heading).is_some()
    }) {
        return None;
    }
    let graph = PublicGraph::new(observation, work)?;
    if !graph.is_open(origin) {
        return None;
    }
    let (mob, direction) = one_turn_approaching_mob(&graph, actor, observation)?;
    let waypoint = first_qualifying_forward_junction(&graph, origin, direction)?;
    junction_within_hold(
        actor.position,
        actor.speed,
        waypoint,
        observation
            .parts()
            .rules
            .settings
            .turn_assist_units()
            .cast_unsigned(),
    )
    .then_some(GraphPursuit { waypoint, mob })
}

/// Selects only a perpendicular continuation from a stopped-corridor entry.
pub(super) fn perpendicular_graph_egress(
    observation: &Observation,
    actor_cell: CellId,
    arrival: Direction,
    work: &mut WorkBudget,
) -> Option<GraphWaypoint> {
    let graph = PublicGraph::new(observation, work)?;
    if !graph.is_junction(actor_cell) {
        return None;
    }
    select_perpendicular(&graph, actor_cell, arrival)
}

fn one_turn_approaching_mob(
    graph: &PublicGraph,
    actor: &VisibleActor,
    observation: &Observation,
) -> Option<(EntityId, Direction)> {
    observation
        .respawn_lairs()
        .into_iter()
        .flat_map(|lairs| lairs.mobs())
        .filter(|mob| !mob.frozen)
        .filter_map(|mob| {
            let (intersection, away, distance) =
                one_turn_approach(actor.position, actor.heading, mob.position, mob.heading)?;
            (graph.ray_clear(mob.position, intersection, mob.heading)
                && graph.ray_clear(intersection, actor.position, away))
            .then_some((distance, mob.id, away))
        })
        .min()
        .map(|(_, id, away)| (id, away))
}

fn one_turn_approach(
    actor: Position,
    actor_heading: Direction,
    mob: Position,
    heading: Direction,
) -> Option<(Position, Direction, i32)> {
    let (intersection, away, first, second) = match heading {
        Direction::North => turn_geometry(actor, mob, mob.y.checked_sub(actor.y)?, true),
        Direction::East => turn_geometry(actor, mob, actor.x.checked_sub(mob.x)?, false),
        Direction::South => turn_geometry(actor, mob, actor.y.checked_sub(mob.y)?, true),
        Direction::West => turn_geometry(actor, mob, mob.x.checked_sub(actor.x)?, false),
    };
    let total = first.checked_add(second)?;
    (first > 0
        && second > 0
        && total <= THREAT_REACH
        && actor_heading == away
        && heading != away
        && heading != opposite(away))
    .then_some((intersection, away, total))
}

fn turn_geometry(
    actor: Position,
    mob: Position,
    first: i32,
    vertical_first: bool,
) -> (Position, Direction, i32, i32) {
    if vertical_first {
        let away = if actor.x > mob.x {
            Direction::East
        } else {
            Direction::West
        };
        (
            Position {
                x: mob.x,
                y: actor.y,
            },
            away,
            first,
            i32::try_from(actor.x.abs_diff(mob.x)).unwrap_or(i32::MAX),
        )
    } else {
        let away = if actor.y > mob.y {
            Direction::South
        } else {
            Direction::North
        };
        (
            Position {
                x: actor.x,
                y: mob.y,
            },
            away,
            first,
            i32::try_from(actor.y.abs_diff(mob.y)).unwrap_or(i32::MAX),
        )
    }
}

fn first_qualifying_forward_junction(
    graph: &PublicGraph,
    origin: CellId,
    direction: Direction,
) -> Option<GraphWaypoint> {
    let mut cell = adjacent(origin, direction)?;
    while graph.is_open(cell) {
        if graph.is_junction(cell) && select_perpendicular(graph, cell, direction).is_some() {
            return Some(GraphWaypoint { direction, cell });
        }
        cell = adjacent(cell, direction)?;
    }
    None
}

fn select_perpendicular(
    graph: &PublicGraph,
    actor_cell: CellId,
    arrival: Direction,
) -> Option<GraphWaypoint> {
    DIRECTIONS
        .into_iter()
        .filter(|direction| *direction != arrival && *direction != opposite(arrival))
        .filter_map(|direction| {
            let waypoint = graph.first_straight_junction(actor_cell, direction)?;
            let first = adjacent(actor_cell, direction)?;
            Some((graph.component_size(first, actor_cell), waypoint))
        })
        .max_by_key(|(size, waypoint)| {
            (
                *size,
                std::cmp::Reverse(cell_distance(actor_cell, waypoint.cell)),
                std::cmp::Reverse(direction_rank(waypoint.direction)),
            )
        })
        .map(|(_, waypoint)| waypoint)
}

fn junction_within_hold(
    actor: Position,
    speed: SpeedLevel,
    waypoint: GraphWaypoint,
    tolerance: u32,
) -> bool {
    let target = Position::center(waypoint.cell);
    let along = match waypoint.direction {
        Direction::North | Direction::South => actor.y.abs_diff(target.y),
        Direction::East | Direction::West => actor.x.abs_diff(target.x),
    };
    let maximum_step = u32::from(speed.units_per_second()).div_ceil(u32::from(TICKS_PER_SECOND));
    maximum_step
        .checked_mul(u32::from(CERTIFIED_MOVE_UPDATES))
        .and_then(|distance| distance.checked_add(tolerance))
        .is_some_and(|distance| along <= distance)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::types::UNITS_PER_CELL;

    fn graph(width: u16, height: u16, cells: &[CellId]) -> PublicGraph {
        let mut open = vec![false; usize::from(width) * usize::from(height)];
        for cell in cells {
            open[usize::from(cell.row) * usize::from(width) + usize::from(cell.column)] = true;
        }
        PublicGraph {
            width,
            height,
            core: two_core(width, height, &open),
            exposed: vec![false; open.len()],
            open,
        }
    }

    #[test]
    fn one_turn_approach_requires_heading_toward_the_intersection_and_away_actor_heading() {
        let actor = Position::center(CellId::new(5, 5));
        let mob = Position::center(CellId::new(4, 4));
        assert_eq!(
            one_turn_approach(actor, Direction::South, mob, Direction::East),
            Some((
                Position {
                    x: actor.x,
                    y: mob.y
                },
                Direction::South,
                2 * UNITS_PER_CELL,
            ))
        );
        assert!(one_turn_approach(actor, Direction::South, mob, Direction::West).is_none());
        assert!(one_turn_approach(actor, Direction::North, mob, Direction::East).is_none());
    }

    #[test]
    fn blocked_intersection_refuses_one_of_the_required_public_rays() {
        let actor_cell = CellId::new(5, 5);
        let actor = Position::center(actor_cell);
        let mob_cell = CellId::new(4, 4);
        let mob = Position::center(mob_cell);
        let (intersection, away, _) =
            one_turn_approach(actor, Direction::South, mob, Direction::East).unwrap();
        let blocked = graph(8, 8, &[mob_cell, actor_cell]);
        assert!(!blocked.ray_clear(mob, intersection, Direction::East));
        assert!(!blocked.ray_clear(intersection, actor, away));
    }

    #[test]
    fn far_junction_is_outside_one_certified_hold_plus_tolerance() {
        let actor = Position::center(CellId::new(5, 5));
        assert!(!junction_within_hold(
            actor,
            SpeedLevel::Base,
            GraphWaypoint {
                direction: Direction::South,
                cell: CellId::new(5, 7),
            },
            256,
        ));
    }
}
