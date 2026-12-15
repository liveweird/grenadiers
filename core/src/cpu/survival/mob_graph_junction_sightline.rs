use std::collections::BTreeSet;

use crate::cpu::forecast::ObservedHazardMemory;
use crate::cpu::policy::{MobGraphIntent, MobGraphPhase, STRATEGIC_COMMITMENT_TICKS};
use crate::cpu::routing::PulseLease;
use crate::cpu::{
    BombKnowledge, MobContactLease, MovementIntent, Observation, VisibleActor, WorkBudget,
};
use crate::game::types::{HALF_FOOTPRINT, UNITS_PER_CELL};
use crate::game::{CellId, Direction, Position, Terrain, Tick};

use super::mob_graph_egress_proof::certify_graph_egress;
use super::mob_graph_geometry::{GraphPursuit, GraphWaypoint};
use super::mob_graph_geometry_primitives::{
    DIRECTIONS, THREAT_REACH, adjacent, opposite, straight_distance,
};
use super::mob_graph_junction_core::waypoint_has_clipped_two_core;

const MAX_CORRIDOR_CELLS: u16 = (THREAT_REACH as u32).div_ceil(UNITS_PER_CELL as u32) as u16;

#[allow(clippy::too_many_arguments)]
pub(super) fn select_junction_sightline(
    observation: &Observation,
    actor: &VisibleActor,
    completed: Option<MobGraphIntent>,
    baseline: MovementIntent,
    history: &ObservedHazardMemory,
    settled_stop_tick: Tick,
    work: &mut WorkBudget,
) -> Option<(MobGraphIntent, PulseLease, MobContactLease)> {
    charged_trial(work, |trial| {
        let MovementIntent::Direction(baseline) = baseline else {
            return None;
        };
        let first = junction_sightline_egress(observation, actor, baseline, trial)?;
        let cell = actor.position.cell()?;
        if completed.is_some_and(|intent| {
            intent.entry_cell == cell
                && intent.mob == first.mob
                && intent.rejected_direction == baseline
        }) {
            return None;
        }
        let next = MobGraphIntent {
            phase: MobGraphPhase::LeaveBranch,
            waypoint: first.waypoint.cell,
            direction: first.waypoint.direction,
            entry_cell: cell,
            rejected_direction: baseline,
            mob: first.mob,
            expires: Tick(
                observation
                    .parts()
                    .tick
                    .0
                    .checked_add(STRATEGIC_COMMITMENT_TICKS)?,
            ),
            last_position: actor.position,
            retry_shorter_after_invalidation: false,
        };
        let (lease, contact) = certify_graph_egress(
            observation,
            history,
            actor,
            settled_stop_tick,
            next,
            false,
            trial,
        )?;
        Some((next, lease, contact))
    })
}

fn charged_trial<T>(
    work: &mut WorkBudget,
    trial: impl FnOnce(&mut WorkBudget) -> Option<T>,
) -> Option<T> {
    let mut child = WorkBudget::new(work.remaining());
    let selected = trial(&mut child);
    work.try_take(child.spent()).ok()?;
    selected
}

pub(super) fn junction_sightline_egress(
    observation: &Observation,
    actor: &VisibleActor,
    ordinary: Direction,
    work: &mut WorkBudget,
) -> Option<GraphPursuit> {
    if !perpendicular(actor.heading, ordinary) {
        return None;
    }
    let origin = actor.position.cell()?;
    let center = Position::center(origin);
    let tolerance = observation
        .parts()
        .rules
        .settings
        .turn_assist_units()
        .cast_unsigned();
    if actor.position.x.abs_diff(center.x) > tolerance
        || actor.position.y.abs_diff(center.y) > tolerance
    {
        return None;
    }
    let scene = LocalScene::new(observation, work)?;
    if !scene.is_junction(origin, work) {
        return None;
    }
    let mobs = observation.respawn_lairs()?.mobs();
    work.try_take(u32::try_from(mobs.len()).ok()?).ok()?;
    let behind = opposite(actor.heading);
    let pursuer = mobs
        .iter()
        .filter(|mob| !mob.frozen)
        .filter(|mob| cardinal_ray(actor.position, mob.position) == Some(behind))
        .filter(|mob| near(actor.position, mob.position))
        .find(|mob| scene.ray_clear(actor.position, mob.position, behind, work))?;

    let ordinary_waypoint = scene.first_junction(origin, ordinary, work)?;
    let heading_waypoint = scene.first_junction(origin, actor.heading, work)?;
    let ordinary_threat =
        scene.near_mob_on_clear_ray(Position::center(ordinary_waypoint.cell), mobs, work);
    let heading_threat =
        scene.near_mob_on_clear_ray(Position::center(heading_waypoint.cell), mobs, work);
    let selected = choose_sightline(
        origin,
        heading_waypoint,
        ordinary_waypoint,
        pursuer.id,
        ordinary_threat,
        heading_threat,
    )?;
    waypoint_has_clipped_two_core(selected.waypoint.cell, MAX_CORRIDOR_CELLS, work, |cell| {
        scene.is_public_open(cell)
    })?
    .then_some(())?;
    Some(selected)
}

fn choose_sightline(
    origin: CellId,
    heading: GraphWaypoint,
    ordinary: GraphWaypoint,
    pursuer: crate::game::EntityId,
    ordinary_threat: Option<crate::game::EntityId>,
    heading_threat: Option<crate::game::EntityId>,
) -> Option<GraphPursuit> {
    (straight_distance(origin, heading)? <= straight_distance(origin, ordinary)?
        && ordinary_threat.is_some()
        && heading_threat.is_none())
    .then_some(GraphPursuit {
        waypoint: heading,
        mob: pursuer,
    })
}

struct LocalScene<'a> {
    observation: &'a Observation,
    blocked: BTreeSet<CellId>,
}

impl<'a> LocalScene<'a> {
    fn new(observation: &'a Observation, work: &mut WorkBudget) -> Option<Self> {
        let parts = observation.parts();
        let BombKnowledge::Visible(bombs) = &parts.bombs else {
            return None;
        };
        let pits = observation.spike_pits().map_or(&[][..], |pits| pits.pits());
        let units = parts
            .arena
            .blocks
            .len()
            .checked_add(parts.oil.len())?
            .checked_add(pits.len())?
            .checked_add(bombs.len())?;
        work.try_take(u32::try_from(units).ok()?).ok()?;
        let blocked = parts
            .arena
            .blocks
            .iter()
            .copied()
            .chain(parts.oil.iter().map(|oil| oil.cell))
            .chain(pits.iter().map(|pit| pit.cell))
            .chain(bombs.iter().map(|bomb| bomb.cell))
            .collect();
        Some(Self {
            observation,
            blocked,
        })
    }

    fn inspect_open(&self, cell: CellId, work: &mut WorkBudget) -> bool {
        work.try_take(1).is_ok() && self.is_public_open(cell)
    }

    fn is_public_open(&self, cell: CellId) -> bool {
        self.observation
            .parts()
            .arena
            .index(cell)
            .is_some_and(|index| {
                self.observation.parts().arena.terrain[index] == Terrain::Floor
                    && !self.blocked.contains(&cell)
            })
    }

    fn is_junction(&self, cell: CellId, work: &mut WorkBudget) -> bool {
        self.inspect_open(cell, work)
            && DIRECTIONS
                .into_iter()
                .filter_map(|direction| adjacent(cell, direction))
                .filter(|next| self.inspect_open(*next, work))
                .count()
                >= 3
    }

    fn first_junction(
        &self,
        origin: CellId,
        direction: Direction,
        work: &mut WorkBudget,
    ) -> Option<GraphWaypoint> {
        let mut cell = origin;
        for _ in 0..MAX_CORRIDOR_CELLS {
            cell = adjacent(cell, direction)?;
            if !self.inspect_open(cell, work) {
                return None;
            }
            if self.is_junction(cell, work) {
                return Some(GraphWaypoint { direction, cell });
            }
        }
        None
    }

    fn near_mob_on_clear_ray(
        &self,
        point: Position,
        mobs: &[crate::game::MobView],
        work: &mut WorkBudget,
    ) -> Option<crate::game::EntityId> {
        if work
            .try_take(u32::try_from(mobs.len()).unwrap_or(u32::MAX))
            .is_err()
        {
            return None;
        }
        mobs.iter().filter(|mob| !mob.frozen).find_map(|mob| {
            let direction = cardinal_ray(point, mob.position)?;
            (near(point, mob.position) && self.ray_clear(point, mob.position, direction, work))
                .then_some(mob.id)
        })
    }

    fn ray_clear(
        &self,
        from: Position,
        to: Position,
        direction: Direction,
        work: &mut WorkBudget,
    ) -> bool {
        let (Some(cell), Some(target)) = (from.cell(), to.cell()) else {
            return false;
        };
        ray_cells_clear(cell, target, direction, |cell| {
            self.inspect_open(cell, work)
        })
    }
}

fn perpendicular(left: Direction, right: Direction) -> bool {
    matches!(left, Direction::North | Direction::South)
        != matches!(right, Direction::North | Direction::South)
}

fn cardinal_ray(from: Position, to: Position) -> Option<Direction> {
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    if dy.abs() < 2 * HALF_FOOTPRINT && dx != 0 {
        Some(if dx > 0 {
            Direction::East
        } else {
            Direction::West
        })
    } else if dx.abs() < 2 * HALF_FOOTPRINT && dy != 0 {
        Some(if dy > 0 {
            Direction::South
        } else {
            Direction::North
        })
    } else {
        None
    }
}

fn near(left: Position, right: Position) -> bool {
    left.x.abs_diff(right.x).max(left.y.abs_diff(right.y)) <= THREAT_REACH.cast_unsigned()
}

fn ray_cells_clear(
    mut cell: CellId,
    target: CellId,
    direction: Direction,
    mut open: impl FnMut(CellId) -> bool,
) -> bool {
    loop {
        if !open(cell) {
            return false;
        }
        if cell == target {
            return true;
        }
        let Some(next) = adjacent(cell, direction) else {
            return false;
        };
        cell = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn waypoint(direction: Direction, column: u16, row: u16) -> GraphWaypoint {
        GraphWaypoint {
            direction,
            cell: CellId::new(column, row),
        }
    }

    #[test]
    fn selection_requires_a_second_sightline_and_reflects() {
        let threat = crate::game::EntityId(10);
        let pursuer = crate::game::EntityId(11);
        for (origin, heading, ordinary) in [
            (
                CellId::new(7, 7),
                waypoint(Direction::West, 5, 7),
                waypoint(Direction::North, 7, 5),
            ),
            (
                CellId::new(7, 7),
                waypoint(Direction::East, 9, 7),
                waypoint(Direction::South, 7, 9),
            ),
        ] {
            assert_eq!(
                choose_sightline(origin, heading, ordinary, pursuer, Some(threat), None),
                Some(GraphPursuit {
                    waypoint: heading,
                    mob: pursuer,
                })
            );
            assert_eq!(
                choose_sightline(origin, heading, ordinary, pursuer, None, None),
                None
            );
            assert_eq!(
                choose_sightline(
                    origin,
                    heading,
                    ordinary,
                    pursuer,
                    Some(threat),
                    Some(threat)
                ),
                None
            );
        }
    }

    #[test]
    fn a_public_blocker_breaks_the_sightline() {
        let start = CellId::new(7, 5);
        let target = CellId::new(9, 5);
        assert!(ray_cells_clear(start, target, Direction::East, |_| true));
        assert!(!ray_cells_clear(start, target, Direction::East, |cell| {
            cell != CellId::new(8, 5)
        }));
    }

    #[test]
    fn late_optional_rejection_is_charged_and_keeps_the_safe_fallback() {
        let baseline = MovementIntent::Direction(Direction::North);
        let mut work = WorkBudget::new(10);

        let selected = charged_trial(&mut work, |trial| {
            trial.try_take(9).ok()?;
            None::<Direction>
        });

        assert_eq!(selected, None);
        assert_eq!(work.spent(), 9);
        assert_eq!(baseline, MovementIntent::Direction(Direction::North));
        assert!(work.try_take(2).is_err());
    }
}
