use std::collections::BTreeSet;

use crate::cpu::{BombKnowledge, Observation, WorkBudget};
use crate::game::types::{TICKS_PER_SECOND, UNITS_PER_CELL};
use crate::game::{CellId, Direction, Position, Terrain};

use super::NoPlan;
use super::program::BendProgram;
use super::scene::TacticalScene;

pub(super) fn long_straight_program(
    observation: &Observation,
    scene: &TacticalScene,
    root: Direction,
    work: &mut WorkBudget,
) -> Result<Option<BendProgram>, NoPlan> {
    let BombKnowledge::Visible(bombs) = &observation.parts().bombs else {
        return Err(NoPlan::UnsupportedScene);
    };
    if bombs.is_empty() || !transverse_centered(scene.own.position, root) {
        return Ok(None);
    }
    let steps = usize::from(scene.own.bomb_range)
        .checked_add(1)
        .ok_or(NoPlan::WorkExhausted)?;
    let scans = observation
        .parts()
        .arena
        .blocks
        .len()
        .checked_add(observation.parts().oil.len())
        .and_then(|value| value.checked_add(bombs.len()))
        .and_then(|value| value.checked_add(steps))
        .ok_or(NoPlan::WorkExhausted)?;
    work.try_take(u32::try_from(scans).map_err(|_| NoPlan::WorkExhausted)?)
        .map_err(|_| NoPlan::WorkExhausted)?;
    let blocked = observation
        .parts()
        .arena
        .blocks
        .iter()
        .copied()
        .chain(observation.parts().oil.iter().map(|oil| oil.cell))
        .chain(bombs.iter().map(|bomb| bomb.cell))
        .collect::<BTreeSet<_>>();
    let origin = scene.own.position.cell().ok_or(NoPlan::UnsupportedScene)?;
    if advanced_position(scene, root, 1)?.cell() != Some(origin) {
        return Ok(None);
    }
    let mut target = origin;
    for _ in 0..steps {
        let Some(next) = adjacent(target, root) else {
            return Ok(None);
        };
        if observation
            .parts()
            .arena
            .index(next)
            .and_then(|index| observation.parts().arena.terrain.get(index))
            != Some(&Terrain::Floor)
            || blocked.contains(&next)
        {
            return Ok(None);
        }
        target = next;
    }
    let center = Position::center(target);
    let distance = axis_distance(scene.own.position, center, root)?;
    let speed = u64::from(scene.own.speed.units_per_second());
    let required = u64::from(distance)
        .checked_mul(u64::from(TICKS_PER_SECOND))
        .ok_or(NoPlan::UnsupportedScene)?;
    let remaining = required.saturating_sub(u64::from(scene.residual));
    let updates = remaining.div_ceil(speed).next_multiple_of(3);
    if !(61..=180).contains(&updates) {
        return Ok(None);
    }
    let end_offset = u8::try_from(updates).map_err(|_| NoPlan::UnsupportedScene)?;
    Ok(Some(BendProgram {
        root,
        turn: root,
        switch_offset: end_offset,
        end_offset,
    }))
}

fn transverse_centered(position: Position, direction: Direction) -> bool {
    let coordinate = match direction {
        Direction::North | Direction::South => position.x,
        Direction::East | Direction::West => position.y,
    };
    coordinate.rem_euclid(UNITS_PER_CELL) == UNITS_PER_CELL / 2
}

fn advanced_position(
    scene: &TacticalScene,
    direction: Direction,
    updates: u64,
) -> Result<Position, NoPlan> {
    let distance = u64::from(scene.residual)
        .checked_add(
            updates
                .checked_mul(u64::from(scene.own.speed.units_per_second()))
                .ok_or(NoPlan::UnsupportedScene)?,
        )
        .ok_or(NoPlan::UnsupportedScene)?
        / u64::from(TICKS_PER_SECOND);
    let distance = i32::try_from(distance).map_err(|_| NoPlan::UnsupportedScene)?;
    let mut position = scene.own.position;
    match direction {
        Direction::North => position.y -= distance,
        Direction::East => position.x += distance,
        Direction::South => position.y += distance,
        Direction::West => position.x -= distance,
    }
    Ok(position)
}

fn axis_distance(from: Position, to: Position, direction: Direction) -> Result<u32, NoPlan> {
    match direction {
        Direction::North if to.y < from.y => Ok(from.y.abs_diff(to.y)),
        Direction::East if to.x > from.x => Ok(from.x.abs_diff(to.x)),
        Direction::South if to.y > from.y => Ok(from.y.abs_diff(to.y)),
        Direction::West if to.x < from.x => Ok(from.x.abs_diff(to.x)),
        Direction::North | Direction::East | Direction::South | Direction::West => {
            Err(NoPlan::UnsupportedScene)
        }
    }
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
