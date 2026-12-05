use std::collections::BTreeSet;

use crate::cpu::{BombKnowledge, Observation, WorkBudget};
use crate::game::types::TICKS_PER_SECOND;
use crate::game::{CellId, Direction, Position, Terrain};

use super::Diagnostics;
use super::NoPlan;
use super::evaluation::{Completed, evaluate};
use super::navigation::{StrategicGoal, TerrainCache};
use super::program::BendProgram;
use super::program::OwnProgram;
use super::scenario_build::ScenarioCache;
use super::scene::TacticalScene;

const MAX_FORWARD_CELLS: usize = 3;
const MAX_VARIANTS_PER_ROOT: usize = 4;
const MAX_VARIANTS: usize = 16;
const SECOND_LEG_UPDATES: u8 = 60;

#[derive(Default)]
pub(super) struct CompletedDirections([bool; 4]);

impl CompletedDirections {
    pub(super) fn contains(&self, bend: BendProgram) -> bool {
        self.0[direction_index(initial_direction(bend))]
    }

    pub(super) fn insert(&mut self, bend: BendProgram) {
        self.0[direction_index(initial_direction(bend))] = true;
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn search_programs(
    observation: &Observation,
    scene: &TacticalScene,
    empty: &crate::cpu::forecast::scenario::ScenarioForecast,
    execution_tick: crate::game::Tick,
    retreat: Direction,
    goal: StrategicGoal,
    cache: &mut ScenarioCache,
    terrain: &mut TerrainCache,
    work: &mut WorkBudget,
    diagnostics: &mut Diagnostics,
) -> Result<Completed, NoPlan> {
    let programs = approach_turn_programs(observation, scene, work)?;
    let mut best = None;
    let mut exhausted = false;
    let mut completed_directions = CompletedDirections::default();
    for bend in programs {
        if completed_directions.contains(bend) {
            continue;
        }
        match evaluate(
            observation,
            scene,
            empty,
            execution_tick,
            OwnProgram::BentMove(bend),
            retreat,
            goal,
            cache,
            terrain,
            work,
            diagnostics,
        ) {
            Ok(Some(completed)) => {
                completed_directions.insert(bend);
                diagnostics.completed_candidates =
                    diagnostics.completed_candidates.saturating_add(1);
                if best.is_none_or(|current: Completed| completed.score > current.score) {
                    best = Some(completed);
                }
            }
            Ok(None) => {}
            Err(NoPlan::WorkExhausted) => {
                exhausted = true;
                break;
            }
            Err(_) => {
                diagnostics.unsupported_branches =
                    diagnostics.unsupported_branches.saturating_add(1);
            }
        }
    }
    match best {
        Some(completed) => Ok(completed),
        None if exhausted => Err(NoPlan::WorkExhausted),
        None => Err(NoPlan::NoCompletedCandidate),
    }
}

pub(super) fn approach_turn_programs(
    observation: &Observation,
    scene: &TacticalScene,
    work: &mut WorkBudget,
) -> Result<Vec<BendProgram>, NoPlan> {
    let parts = observation.parts();
    let BombKnowledge::Visible(bombs) = &parts.bombs else {
        return Err(NoPlan::UnsupportedScene);
    };
    charge(
        work,
        parts.arena.blocks.len() + parts.oil.len() + bombs.len(),
    )?;
    let blocked = parts.arena.blocks.iter().copied().collect::<BTreeSet<_>>();
    let bomb_cells = bombs.iter().map(|bomb| bomb.cell).collect::<BTreeSet<_>>();
    let origin = scene.own.position.cell().ok_or(NoPlan::UnsupportedScene)?;
    let tolerance = observation
        .parts()
        .rules
        .settings
        .turn_assist_units()
        .unsigned_abs();
    let mut programs = Vec::with_capacity(MAX_VARIANTS);
    let mut zero_turns = [false; 4];
    for root in cardinal_directions() {
        if !transversely_centered(scene.own.position, origin, root) {
            continue;
        }
        let mut cell = origin;
        for distance in 0..=MAX_FORWARD_CELLS {
            charge(work, 1)?;
            if distance > 0 && !is_open(observation, &blocked, &bomb_cells, origin, cell, scene) {
                break;
            }
            let turns = perpendicular(root);
            charge(work, turns.len())?;
            let open_turns = turns.map(|turn| {
                adjacent(cell, turn).is_some_and(|next| {
                    is_open(observation, &blocked, &bomb_cells, origin, next, scene)
                })
            });
            if open_turns.iter().any(|open| *open) {
                let timings = switch_timings(scene, root, cell, tolerance);
                if timings.iter().all(Option::is_none) {
                    let Some(next) = adjacent(cell, root) else {
                        break;
                    };
                    cell = next;
                    continue;
                }
                for (turn, open) in turns.into_iter().zip(open_turns) {
                    if !open {
                        continue;
                    }
                    for switch_offset in timings.into_iter().flatten() {
                        if switch_offset == 0 {
                            let index = direction_index(turn);
                            if zero_turns[index] {
                                continue;
                            }
                            zero_turns[index] = true;
                        }
                        charge(work, 1)?;
                        let end_offset = switch_offset
                            .checked_add(SECOND_LEG_UPDATES)
                            .ok_or(NoPlan::UnsupportedScene)?;
                        let program = BendProgram {
                            root,
                            turn,
                            switch_offset,
                            end_offset,
                        };
                        programs.push(program);
                    }
                }
                debug_assert!(programs.len() <= MAX_VARIANTS);
                break;
            }
            let Some(next) = adjacent(cell, root) else {
                break;
            };
            cell = next;
        }
        debug_assert!(programs.len() <= MAX_VARIANTS);
    }
    debug_assert!(programs.len() <= cardinal_directions().len() * MAX_VARIANTS_PER_ROOT);
    Ok(programs)
}

fn switch_timings(
    scene: &TacticalScene,
    root: Direction,
    junction: CellId,
    tolerance: u32,
) -> [Option<u8>; 2] {
    let target = Position::center(junction);
    let start_coordinate = root_coordinate(scene.own.position, root);
    let target_coordinate = root_coordinate(target, root);
    let distance = target_coordinate.abs_diff(start_coordinate);
    if scene.own.position.cell() == Some(junction) && distance <= tolerance {
        return [Some(0), None];
    }
    if !is_ahead(start_coordinate, target_coordinate, root) {
        return [None, None];
    }
    let speed = u32::from(scene.own.speed.units_per_second());
    let numerator = distance
        .saturating_mul(u32::from(TICKS_PER_SECOND))
        .saturating_sub(u32::from(scene.residual));
    let cadence_distance = speed.saturating_mul(3);
    let floor = numerator / cadence_distance * 3;
    let ceil = numerator.div_ceil(cadence_distance) * 3;
    let mut timings = [None, None];
    for (slot, updates) in timings.iter_mut().zip([floor, ceil]) {
        if updates == 0 || updates > 60 || slot.is_some() {
            continue;
        }
        let traveled = (u32::from(scene.residual) + updates * speed) / u32::from(TICKS_PER_SECOND);
        let projected = advance(scene.own.position, root, traveled);
        if projected.cell() == Some(junction)
            && root_coordinate(projected, root).abs_diff(root_coordinate(target, root)) <= tolerance
        {
            *slot = u8::try_from(updates).ok();
        }
    }
    if timings[0] == timings[1] {
        timings[1] = None;
    }
    timings
}

const fn is_ahead(start: i32, target: i32, root: Direction) -> bool {
    match root {
        Direction::North | Direction::West => target < start,
        Direction::East | Direction::South => target > start,
    }
}

fn advance(position: Position, direction: Direction, distance: u32) -> Position {
    let distance = i32::try_from(distance).unwrap_or(i32::MAX);
    match direction {
        Direction::North => Position {
            y: position.y - distance,
            ..position
        },
        Direction::East => Position {
            x: position.x + distance,
            ..position
        },
        Direction::South => Position {
            y: position.y + distance,
            ..position
        },
        Direction::West => Position {
            x: position.x - distance,
            ..position
        },
    }
}

fn transversely_centered(position: Position, cell: CellId, root: Direction) -> bool {
    let center = Position::center(cell);
    match root {
        Direction::North | Direction::South => position.x == center.x,
        Direction::East | Direction::West => position.y == center.y,
    }
}

fn root_coordinate(position: Position, root: Direction) -> i32 {
    match root {
        Direction::North | Direction::South => position.y,
        Direction::East | Direction::West => position.x,
    }
}

fn is_open(
    observation: &Observation,
    blocked: &BTreeSet<CellId>,
    bombs: &BTreeSet<CellId>,
    origin: CellId,
    cell: CellId,
    scene: &TacticalScene,
) -> bool {
    let origin_grace = cell == origin && scene.origin_grace.is_some_and(|(_, grace)| grace == cell);
    observation
        .parts()
        .arena
        .index(cell)
        .and_then(|index| observation.parts().arena.terrain.get(index))
        == Some(&Terrain::Floor)
        && !blocked.contains(&cell)
        && !observation.parts().oil.iter().any(|oil| oil.cell == cell)
        && (!bombs.contains(&cell) || origin_grace)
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

const fn cardinal_directions() -> [Direction; 4] {
    [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West,
    ]
}

const fn perpendicular(direction: Direction) -> [Direction; 2] {
    match direction {
        Direction::North | Direction::South => [Direction::West, Direction::East],
        Direction::East | Direction::West => [Direction::North, Direction::South],
    }
}

fn charge(work: &mut WorkBudget, units: usize) -> Result<(), NoPlan> {
    work.try_take(u32::try_from(units).map_err(|_| NoPlan::WorkExhausted)?)
        .map_err(|_| NoPlan::WorkExhausted)
}

const fn direction_index(direction: Direction) -> usize {
    match direction {
        Direction::North => 0,
        Direction::East => 1,
        Direction::South => 2,
        Direction::West => 3,
    }
}

const fn initial_direction(bend: BendProgram) -> Direction {
    if bend.switch_offset == 0 {
        bend.turn
    } else {
        bend.root
    }
}
