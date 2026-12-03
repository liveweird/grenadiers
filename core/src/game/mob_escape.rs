use std::collections::{BTreeSet, VecDeque};

use super::arena::Terrain;
use super::input::Direction;
use super::lairs::MOB_UNITS_PER_SECOND;
use super::mob_hazards::{TimedMobHazards, WorkBudget};
use super::types::{CellId, HALF_FOOTPRINT, Position, TICKS_PER_SECOND, Tick, UNITS_PER_CELL};
use super::world::World;

pub(crate) use super::mob_escape_off_center::{
    EscapeCenterCandidate, OffCenterEscapeEnvironment, max_off_center_search_work,
    off_center_escape_direction,
};

#[derive(Clone, Copy)]
struct SearchNode {
    cell: CellId,
    steps: u16,
    first_direction: u8,
}

#[derive(Clone, Copy)]
pub(crate) struct EscapeEnvironment<'a> {
    pub(crate) world: &'a World,
    pub(crate) spike_pits: Option<&'a BTreeSet<CellId>>,
    pub(crate) hazards: &'a TimedMobHazards,
    pub(crate) tick: Tick,
}

#[derive(Clone, Copy)]
pub(crate) struct PotentialEscapeEnvironment<'a> {
    pub(crate) world: &'a World,
    pub(crate) spike_pits: Option<&'a BTreeSet<CellId>>,
    pub(crate) danger: &'a BTreeSet<CellId>,
    pub(crate) tick: Tick,
}

#[derive(Clone, Copy)]
pub(super) struct SearchEnvironment<'a> {
    pub(super) world: &'a World,
    pub(super) spike_pits: Option<&'a BTreeSet<CellId>>,
    pub(super) tick: Tick,
}

#[derive(Clone, Copy)]
pub(super) enum EscapeForecast<'a> {
    Timed(&'a TimedMobHazards),
    Potential(&'a BTreeSet<CellId>),
}

pub(crate) const fn max_search_work(cell_count: usize) -> usize {
    cell_count.saturating_mul(5).saturating_add(4)
}

pub(crate) fn escape_direction(
    environment: EscapeEnvironment<'_>,
    budget: &mut WorkBudget,
    position: Position,
    residual: u16,
) -> Option<u8> {
    search_direction(
        SearchEnvironment {
            world: environment.world,
            spike_pits: environment.spike_pits,
            tick: environment.tick,
        },
        EscapeForecast::Timed(environment.hazards),
        budget,
        position,
        residual,
    )
}

pub(crate) fn potential_escape_direction(
    environment: PotentialEscapeEnvironment<'_>,
    budget: &mut WorkBudget,
    position: Position,
) -> Option<u8> {
    search_direction(
        SearchEnvironment {
            world: environment.world,
            spike_pits: environment.spike_pits,
            tick: environment.tick,
        },
        EscapeForecast::Potential(environment.danger),
        budget,
        position,
        0,
    )
}

pub(super) fn search_direction(
    environment: SearchEnvironment<'_>,
    forecast: EscapeForecast<'_>,
    budget: &mut WorkBudget,
    position: Position,
    residual: u16,
) -> Option<u8> {
    let start = position.cell()?;
    if position != Position::center(start)
        || !forecast.contains(start)
        || !forecast.permits(start, 0, residual, environment.tick)?
    {
        return None;
    }

    let mut visited = vec![false; environment.world.arena.cell_count()];
    visited[index(environment.world, start)] = true;
    let mut pending = VecDeque::new();
    for direction in 0..4 {
        enqueue(
            environment,
            forecast,
            budget,
            residual,
            SearchNode {
                cell: super::lairs::adjacent(start, direction),
                steps: 1,
                first_direction: direction,
            },
            &mut visited,
            &mut pending,
        )?;
    }

    while let Some(node) = pending.pop_front() {
        budget.charge()?;
        if !forecast.contains(node.cell) {
            return Some(node.first_direction);
        }
        for direction in 0..4 {
            enqueue(
                environment,
                forecast,
                budget,
                residual,
                SearchNode {
                    cell: super::lairs::adjacent(node.cell, direction),
                    steps: node.steps.checked_add(1)?,
                    first_direction: node.first_direction,
                },
                &mut visited,
                &mut pending,
            )?;
        }
    }
    None
}

fn enqueue(
    environment: SearchEnvironment<'_>,
    forecast: EscapeForecast<'_>,
    budget: &mut WorkBudget,
    residual: u16,
    node: SearchNode,
    visited: &mut [bool],
    pending: &mut VecDeque<SearchNode>,
) -> Option<()> {
    budget.charge()?;
    if !traversable(
        node.cell,
        environment.world,
        environment.spike_pits,
        environment.tick,
    ) {
        return Some(());
    }
    let cell_index = index(environment.world, node.cell);
    if visited[cell_index] {
        return Some(());
    }
    if !forecast.permits(node.cell, node.steps, residual, environment.tick)? {
        return Some(());
    }
    visited[cell_index] = true;
    pending.push_back(node);
    Some(())
}

impl EscapeForecast<'_> {
    pub(super) fn contains(self, cell: CellId) -> bool {
        match self {
            Self::Timed(hazards) => hazards.contains(cell),
            Self::Potential(danger) => danger.contains(&cell),
        }
    }

    fn permits(self, cell: CellId, steps: u16, residual: u16, tick: Tick) -> Option<bool> {
        match self {
            Self::Timed(hazards) => hazards.deadline(cell).map_or(Some(true), |_| {
                clears_before_deadline(hazards, cell, steps, residual, tick)
            }),
            Self::Potential(_) => Some(true),
        }
    }
}

fn clears_before_deadline(
    hazards: &TimedMobHazards,
    cell: CellId,
    steps: u16,
    residual: u16,
    tick: Tick,
) -> Option<bool> {
    let deadline = hazards.deadline(cell)?;
    let distance = i64::from(steps)
        .checked_mul(i64::from(UNITS_PER_CELL))?
        .checked_add(i64::from(UNITS_PER_CELL / 2 + HALF_FOOTPRINT))?;
    clears_distance_before_deadline(distance, residual, tick, deadline)
}

pub(crate) fn clears_cell_before_deadline(
    position: Position,
    direction: Direction,
    cell: CellId,
    residual: u16,
    tick: Tick,
    deadline: Tick,
) -> Option<bool> {
    let center = Position::center(cell);
    let clearance = i64::from(UNITS_PER_CELL / 2 + HALF_FOOTPRINT);
    let distance = match direction {
        Direction::North => i64::from(position.y) - (i64::from(center.y) - clearance),
        Direction::East => i64::from(center.x) + clearance - i64::from(position.x),
        Direction::South => i64::from(center.y) + clearance - i64::from(position.y),
        Direction::West => i64::from(position.x) - (i64::from(center.x) - clearance),
    }
    .max(0);
    clears_distance_before_deadline(distance, residual, tick, deadline)
}

fn clears_distance_before_deadline(
    distance: i64,
    residual: u16,
    tick: Tick,
    deadline: Tick,
) -> Option<bool> {
    let numerator = distance
        .checked_mul(i64::from(TICKS_PER_SECOND))?
        .checked_sub(i64::from(residual))?
        .max(0);
    let speed = i64::from(MOB_UNITS_PER_SECOND);
    let travel_ticks = numerator.checked_add(speed - 1)?.checked_div(speed)?;
    let elapsed_after_current_tick = u64::try_from(travel_ticks).ok()?.checked_sub(1)?;
    let arrival = tick.0.checked_add(elapsed_after_current_tick)?;
    Some(arrival <= deadline.0)
}

pub(crate) fn traversable(
    cell: CellId,
    world: &World,
    spike_pits: Option<&BTreeSet<CellId>>,
    tick: Tick,
) -> bool {
    world.arena.terrain(cell) == Some(Terrain::Floor)
        && !world.arena.blocks().contains(&cell)
        && !world.bombs.values().any(|bomb| bomb.cell() == cell)
        && !world.oil.unlit(cell)
        && world.oil.state(cell) != Some(super::oil::OilState::Pending)
        && !world.has_fire(cell, tick)
        && !spike_pits.is_some_and(|pits| pits.contains(&cell))
}

fn index(world: &World, cell: CellId) -> usize {
    usize::from(cell.row) * usize::from(world.arena.width()) + usize::from(cell.column)
}
