use std::collections::{BTreeSet, VecDeque};

use crate::cpu::{BombKnowledge, Observation, VisibleActor, WorkBudget};
use crate::game::{CellId, Direction, EntityId, Position, Terrain};

use super::mob_graph_geometry_primitives::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct GraphWaypoint {
    pub(super) direction: Direction,
    pub(super) cell: CellId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct GraphPursuit {
    pub(super) waypoint: GraphWaypoint,
    pub(super) mob: EntityId,
}

/// Finds a straight alternate leg when the ordinary leg enters a dangling tree
/// while a visible mob is approaching on a clear cardinal ray.
pub(super) fn initial_graph_egress(
    observation: &Observation,
    actor: &VisibleActor,
    baseline: Direction,
    work: &mut WorkBudget,
) -> Option<GraphPursuit> {
    let origin = actor.position.cell()?;
    let baseline_cell = adjacent(origin, baseline)?;
    let mobs = observation.respawn_lairs()?.mobs();
    work.try_take(u32::try_from(mobs.len()).ok()?).ok()?;
    if !mobs
        .iter()
        .any(|mob| !mob.frozen && approaching(actor.position, mob.position, mob.heading))
    {
        return None;
    }
    let graph = PublicGraph::new(observation, work)?;
    if !graph.is_open(origin) || !graph.is_open(baseline_cell) || graph.in_core(baseline_cell) {
        return None;
    }
    let mob = graph.approaching_mob(actor.position, observation)?;
    let waypoint = DIRECTIONS
        .into_iter()
        .filter(|direction| *direction != baseline)
        .filter_map(|direction| graph.first_straight_junction(origin, direction))
        .min_by_key(|waypoint| {
            (
                cell_distance(origin, waypoint.cell),
                direction_rank(waypoint.direction),
            )
        })?;
    Some(GraphPursuit { waypoint, mob })
}

/// At the first waypoint, chooses the widest safe outgoing component that also
/// reaches a second junction without another turn.
pub(super) fn bend_graph_egress(
    observation: &Observation,
    actor_cell: CellId,
    arrival: Direction,
    work: &mut WorkBudget,
) -> Option<GraphWaypoint> {
    let graph = PublicGraph::new(observation, work)?;
    if !graph.is_junction(actor_cell) || graph.exposed(actor_cell) {
        return None;
    }
    select_bend(&graph, actor_cell, arrival)
}

fn select_bend(
    graph: &PublicGraph,
    actor_cell: CellId,
    arrival: Direction,
) -> Option<GraphWaypoint> {
    DIRECTIONS
        .into_iter()
        .filter(|direction| *direction != opposite(arrival))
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

/// Revalidates the retained straight leg against current public blockers.
pub(super) fn waypoint_is_walkable(
    observation: &Observation,
    from: CellId,
    waypoint: GraphWaypoint,
    work: &mut WorkBudget,
) -> bool {
    let parts = observation.parts();
    let BombKnowledge::Visible(bombs) = &parts.bombs else {
        return false;
    };
    let pits = observation.spike_pits().map_or(&[][..], |pits| pits.pits());
    let Some(distance) = straight_distance(from, waypoint) else {
        return false;
    };
    let units = parts
        .arena
        .blocks
        .len()
        .checked_add(parts.oil.len())
        .and_then(|units| units.checked_add(pits.len()))
        .and_then(|units| units.checked_add(bombs.len()))
        .and_then(|units| units.checked_add(usize::from(distance) + 1));
    let Some(units) = units.and_then(|units| u32::try_from(units).ok()) else {
        return false;
    };
    if work.try_take(units).is_err() {
        return false;
    }
    let blocked = parts
        .arena
        .blocks
        .iter()
        .copied()
        .chain(parts.oil.iter().map(|oil| oil.cell))
        .chain(pits.iter().map(|pit| pit.cell))
        .chain(bombs.iter().map(|bomb| bomb.cell))
        .collect::<BTreeSet<_>>();
    let mut cell = from;
    loop {
        let open = parts
            .arena
            .index(cell)
            .is_some_and(|index| parts.arena.terrain[index] == Terrain::Floor)
            && !blocked.contains(&cell);
        if !open {
            return false;
        }
        if cell == waypoint.cell {
            return true;
        }
        let Some(next) = adjacent(cell, waypoint.direction) else {
            return false;
        };
        cell = next;
    }
}

pub(super) struct PublicGraph {
    pub(super) width: u16,
    pub(super) height: u16,
    pub(super) open: Vec<bool>,
    pub(super) core: Vec<bool>,
    pub(super) exposed: Vec<bool>,
}

impl PublicGraph {
    pub(super) fn new(observation: &Observation, work: &mut WorkBudget) -> Option<Self> {
        let parts = observation.parts();
        let BombKnowledge::Visible(bombs) = &parts.bombs else {
            return None;
        };
        let pits = observation.spike_pits().map_or(&[][..], |pits| pits.pits());
        let cells = parts.arena.cell_count();
        let max_ray = usize::from(parts.arena.width.max(parts.arena.height));
        let mobs = observation
            .respawn_lairs()
            .map_or(&[][..], |lairs| lairs.mobs());
        let units = cells
            .checked_mul(PUBLIC_GRAPH_CELL_WORK)?
            .checked_add(parts.arena.blocks.len())?
            .checked_add(parts.oil.len())?
            .checked_add(pits.len())?
            .checked_add(bombs.len())?
            .checked_add(mobs.len().checked_mul(2 * max_ray + 2)?)?;
        work.try_take(u32::try_from(units).ok()?).ok()?;

        let blocked = parts
            .arena
            .blocks
            .iter()
            .copied()
            .chain(parts.oil.iter().map(|oil| oil.cell))
            .chain(pits.iter().map(|pit| pit.cell))
            .chain(bombs.iter().map(|bomb| bomb.cell))
            .collect::<BTreeSet<_>>();
        let mut open = vec![false; cells];
        for row in 0..parts.arena.height {
            for column in 0..parts.arena.width {
                let cell = CellId::new(column, row);
                let index = parts.arena.index(cell)?;
                open[index] =
                    parts.arena.terrain[index] == Terrain::Floor && !blocked.contains(&cell);
            }
        }
        let core = two_core(parts.arena.width, parts.arena.height, &open);
        let mut graph = Self {
            width: parts.arena.width,
            height: parts.arena.height,
            open,
            core,
            exposed: vec![false; cells],
        };
        for mob in mobs.iter().filter(|mob| !mob.frozen) {
            let Some(mut cell) = mob.position.cell() else {
                continue;
            };
            while graph.is_open(cell) {
                if let Some(index) = graph.index(cell) {
                    graph.exposed[index] = true;
                }
                let Some(next) = adjacent(cell, mob.heading) else {
                    break;
                };
                cell = next;
            }
        }
        Some(graph)
    }

    fn index(&self, cell: CellId) -> Option<usize> {
        (cell.column < self.width && cell.row < self.height)
            .then(|| usize::from(cell.row) * usize::from(self.width) + usize::from(cell.column))
    }

    pub(super) fn is_open(&self, cell: CellId) -> bool {
        self.index(cell).is_some_and(|index| self.open[index])
    }

    fn in_core(&self, cell: CellId) -> bool {
        self.index(cell).is_some_and(|index| self.core[index])
    }

    fn exposed(&self, cell: CellId) -> bool {
        self.index(cell).is_some_and(|index| self.exposed[index])
    }

    pub(super) fn is_junction(&self, cell: CellId) -> bool {
        self.in_core(cell)
            && DIRECTIONS
                .into_iter()
                .filter_map(|direction| adjacent(cell, direction))
                .filter(|next| self.in_core(*next))
                .count()
                >= 3
    }

    pub(super) fn first_straight_junction(
        &self,
        origin: CellId,
        direction: Direction,
    ) -> Option<GraphWaypoint> {
        let mut cell = adjacent(origin, direction)?;
        while self.is_open(cell) && !self.exposed(cell) {
            if self.is_junction(cell) {
                return Some(GraphWaypoint { direction, cell });
            }
            cell = adjacent(cell, direction)?;
        }
        None
    }

    pub(super) fn component_size(&self, first: CellId, removed: CellId) -> usize {
        if !self.is_open(first) || self.exposed(first) {
            return 0;
        }
        let mut seen = vec![false; self.open.len()];
        let mut queue = VecDeque::from([first]);
        seen[self.index(first).expect("open cell is indexed")] = true;
        let mut size = 0;
        while let Some(cell) = queue.pop_front() {
            size += 1;
            for direction in DIRECTIONS {
                let Some(next) = adjacent(cell, direction) else {
                    continue;
                };
                let Some(index) = self.index(next) else {
                    continue;
                };
                if next != removed && self.open[index] && !self.exposed[index] && !seen[index] {
                    seen[index] = true;
                    queue.push_back(next);
                }
            }
        }
        size
    }

    fn approaching_mob(&self, actor: Position, observation: &Observation) -> Option<EntityId> {
        observation
            .respawn_lairs()
            .into_iter()
            .flat_map(|lairs| lairs.mobs())
            .filter(|mob| !mob.frozen)
            .filter_map(|mob| {
                let distance = approaching_distance(actor, mob.position, mob.heading)?;
                self.ray_clear(mob.position, actor, mob.heading)
                    .then_some((distance, mob.id))
            })
            .min()
            .map(|(_, id)| id)
    }

    pub(super) fn ray_clear(&self, from: Position, to: Position, heading: Direction) -> bool {
        let Some(mut cell) = from.cell() else {
            return false;
        };
        let Some(target) = to.cell() else {
            return false;
        };
        loop {
            if !self.is_open(cell) {
                return false;
            }
            if cell == target {
                return true;
            }
            let Some(next) = adjacent(cell, heading) else {
                return false;
            };
            cell = next;
        }
    }
}

#[cfg(test)]
#[path = "mob_graph_geometry_tests.rs"]
mod tests;
