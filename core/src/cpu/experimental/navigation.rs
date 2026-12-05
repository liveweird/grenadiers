use std::collections::{BTreeSet, VecDeque};

use crate::cpu::{Observation, ObservedActor, WorkBudget};
use crate::game::types::UNITS_PER_CELL;
use crate::game::{CellId, Direction, Position, Terrain};

use super::scene::TacticalScene;
use super::{NoPlan, Objective};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct StrategicGoal {
    pub(super) objective: Objective,
    pub(super) target: Option<Position>,
    pub(super) rival_reachable: bool,
}

impl StrategicGoal {
    pub(super) fn select(
        observation: &Observation,
        scene: &TacticalScene,
        work: &mut WorkBudget,
    ) -> Result<Self, NoPlan> {
        let reachability = TerrainField::new(observation, scene.own.position, work)?;
        let rival_reachable = reachability.cost(scene.rival.position) != u32::MAX;
        let parts = observation.parts();
        if parts.pickups.is_empty() && rival_reachable {
            return Ok(Self {
                objective: Objective::Rival,
                target: None,
                rival_reachable,
            });
        }
        if !parts.pickups.is_empty() {
            let scans = parts.actors.len().saturating_add(parts.pickups.len());
            work.try_take(u32::try_from(scans).map_err(|_| NoPlan::WorkExhausted)?)
                .map_err(|_| NoPlan::WorkExhausted)?;
            let actor = parts
                .actors
                .iter()
                .find_map(|actor| match actor {
                    ObservedActor::Visible(actor) if actor.seat == parts.recipient => Some(actor),
                    _ => None,
                })
                .ok_or(NoPlan::UnsupportedScene)?;
            let pickup = parts
                .pickups
                .iter()
                .filter(|pickup| {
                    crate::cpu::policy::pickup_value(observation, actor, pickup.kind).is_some()
                })
                .filter_map(|pickup| {
                    let cost = reachability.cost(Position::center(pickup.cell));
                    (cost != u32::MAX).then_some((cost, pickup.cell))
                })
                .min();
            if let Some((_, cell)) = pickup {
                return Ok(Self {
                    objective: Objective::Pickup,
                    target: Some(Position::center(cell)),
                    rival_reachable,
                });
            }
        }
        if rival_reachable {
            return Ok(Self {
                objective: Objective::Rival,
                target: None,
                rival_reachable,
            });
        }
        let scans = parts.arena.blocks.len().saturating_mul(4);
        work.try_take(u32::try_from(scans).map_err(|_| NoPlan::WorkExhausted)?)
            .map_err(|_| NoPlan::WorkExhausted)?;
        let blocked = parts.arena.blocks.iter().copied().collect::<BTreeSet<_>>();
        let frontier = parts
            .arena
            .blocks
            .iter()
            .flat_map(|block| {
                directions()
                    .into_iter()
                    .filter_map(|direction| adjacent(*block, direction))
            })
            .filter(|cell| is_open(&parts.arena, &blocked, *cell))
            .filter_map(|cell| {
                let cost = reachability.cost(Position::center(cell));
                (cost != u32::MAX).then_some((cost, cell.row, cell.column, cell))
            })
            .min();
        Ok(frontier.map_or(
            Self {
                objective: Objective::None,
                target: None,
                rival_reachable,
            },
            |(_, _, _, cell)| Self {
                objective: Objective::Frontier,
                target: Some(Position::center(cell)),
                rival_reachable,
            },
        ))
    }
}

pub(super) struct TerrainField {
    width: u16,
    distances: Vec<u16>,
}

#[derive(Default)]
pub(super) struct TerrainCache {
    entries: Vec<(CellId, TerrainField)>,
}

impl TerrainCache {
    pub(super) fn cost(
        &mut self,
        observation: &Observation,
        position: Position,
        target: Position,
        work: &mut WorkBudget,
    ) -> Result<u32, NoPlan> {
        work.try_take(u32::try_from(self.entries.len()).map_err(|_| NoPlan::WorkExhausted)?)
            .map_err(|_| NoPlan::WorkExhausted)?;
        let target_cell = target.cell().ok_or(NoPlan::UnsupportedScene)?;
        let index = if let Some(index) = self
            .entries
            .iter()
            .position(|(cell, _)| *cell == target_cell)
        {
            index
        } else {
            let field = TerrainField::new(observation, target, work)?;
            self.entries.push((target_cell, field));
            self.entries.len() - 1
        };
        Ok(self.entries[index].1.cost(position))
    }
}

impl TerrainField {
    pub(super) fn new(
        observation: &Observation,
        target: Position,
        work: &mut WorkBudget,
    ) -> Result<Self, NoPlan> {
        let arena = &observation.parts().arena;
        let cell_count = arena.terrain.len();
        let units = cell_count
            .checked_mul(5)
            .and_then(|value| value.checked_add(arena.blocks.len()))
            .ok_or(NoPlan::WorkExhausted)?;
        work.try_take(u32::try_from(units).map_err(|_| NoPlan::WorkExhausted)?)
            .map_err(|_| NoPlan::WorkExhausted)?;
        let blocked = arena.blocks.iter().copied().collect::<BTreeSet<_>>();
        let target = target.cell().ok_or(NoPlan::UnsupportedScene)?;
        let mut distances = vec![u16::MAX; cell_count];
        if !is_open(arena, &blocked, target) {
            return Err(NoPlan::UnsupportedScene);
        }
        distances[arena.index(target).expect("target is in arena")] = 0;
        let mut queue = VecDeque::from([target]);
        while let Some(cell) = queue.pop_front() {
            let distance = distances[arena.index(cell).expect("queued cell is in arena")];
            for direction in directions() {
                let Some(next) = adjacent(cell, direction) else {
                    continue;
                };
                let Some(index) = arena.index(next) else {
                    continue;
                };
                if distances[index] == u16::MAX && is_open(arena, &blocked, next) {
                    distances[index] = distance.saturating_add(1);
                    queue.push_back(next);
                }
            }
        }
        Ok(Self {
            width: arena.width,
            distances,
        })
    }

    pub(super) fn cost(&self, position: Position) -> u32 {
        let Some(cell) = position.cell() else {
            return u32::MAX;
        };
        let Some(distance) = self.distance(cell) else {
            return u32::MAX;
        };
        if distance == 0 {
            let center = Position::center(cell);
            return position.x.abs_diff(center.x) + position.y.abs_diff(center.y);
        }
        let waypoint = directions()
            .into_iter()
            .filter_map(|direction| adjacent(cell, direction))
            .find(|next| self.distance(*next) == Some(distance - 1))
            .map(Position::center)
            .unwrap_or(Position::center(cell));
        u32::from(distance - 1)
            .saturating_mul(UNITS_PER_CELL as u32)
            .saturating_add(position.x.abs_diff(waypoint.x))
            .saturating_add(position.y.abs_diff(waypoint.y))
    }

    fn distance(&self, cell: CellId) -> Option<u16> {
        let index = usize::from(cell.row)
            .checked_mul(usize::from(self.width))?
            .checked_add(usize::from(cell.column))?;
        self.distances
            .get(index)
            .copied()
            .filter(|distance| *distance != u16::MAX)
    }
}

fn is_open(arena: &crate::cpu::ObservedArena, blocked: &BTreeSet<CellId>, cell: CellId) -> bool {
    arena.index(cell).and_then(|index| arena.terrain.get(index)) == Some(&Terrain::Floor)
        && !blocked.contains(&cell)
}

const fn directions() -> [Direction; 4] {
    [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West,
    ]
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
