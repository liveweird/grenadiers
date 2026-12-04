use std::collections::BTreeSet;

use crate::cpu::{BombKnowledge, MovementIntent, Observation, WorkBudget};
use crate::game::{CellId, Direction, Position, Terrain};

use super::NoPlan;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OwnProgram {
    Move(Direction),
    Plant(Direction),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RivalProgram {
    Continue,
    Counter,
}

pub(super) fn own_intent(
    program: OwnProgram,
    offset: u64,
    reengage: Option<Direction>,
) -> MovementIntent {
    let root = match program {
        OwnProgram::Move(direction) if offset < 12 => Some(direction),
        OwnProgram::Plant(direction) if offset < 60 => Some(direction),
        OwnProgram::Move(_) | OwnProgram::Plant(_) => None,
    };
    root.or_else(|| (210..222).contains(&offset).then_some(reengage).flatten())
        .map_or(MovementIntent::Stop, MovementIntent::Direction)
}

pub(super) fn rival_intent(
    program: RivalProgram,
    offset: u64,
    heading: Direction,
    retreat: Direction,
) -> MovementIntent {
    match program {
        RivalProgram::Continue if offset < 60 => MovementIntent::Direction(heading),
        RivalProgram::Counter if offset == 0 => MovementIntent::Direction(heading),
        RivalProgram::Counter if offset <= 60 => MovementIntent::Direction(retreat),
        RivalProgram::Continue | RivalProgram::Counter => MovementIntent::Stop,
    }
}

pub(super) fn approach_direction(own: Position, rival: Position) -> Option<Direction> {
    let dx = rival.x - own.x;
    let dy = rival.y - own.y;
    let horizontal = (dx != 0).then_some(if dx > 0 {
        Direction::East
    } else {
        Direction::West
    });
    let vertical = (dy != 0).then_some(if dy > 0 {
        Direction::South
    } else {
        Direction::North
    });
    match dx.unsigned_abs().cmp(&dy.unsigned_abs()) {
        std::cmp::Ordering::Greater => horizontal,
        std::cmp::Ordering::Less => vertical,
        std::cmp::Ordering::Equal => [
            Direction::North,
            Direction::East,
            Direction::South,
            Direction::West,
        ]
        .into_iter()
        .find(|direction| Some(*direction) == vertical || Some(*direction) == horizontal),
    }
}

pub(super) fn retreat_direction(
    observation: &Observation,
    own: Position,
    rival: Position,
    work: &mut WorkBudget,
) -> Result<Direction, NoPlan> {
    let parts = observation.parts();
    let bomb_count = match &parts.bombs {
        BombKnowledge::Visible(bombs) => bombs.len(),
        BombKnowledge::Unavailable => return Err(NoPlan::UnsupportedScene),
    };
    let scans = parts
        .arena
        .blocks
        .len()
        .checked_add(parts.oil.len())
        .and_then(|value| value.checked_add(bomb_count))
        .ok_or(NoPlan::WorkExhausted)?;
    work.try_take(u32::try_from(scans).map_err(|_| NoPlan::WorkExhausted)?)
        .map_err(|_| NoPlan::WorkExhausted)?;
    let mut blocked = parts.arena.blocks.iter().copied().collect::<BTreeSet<_>>();
    blocked.extend(parts.oil.iter().map(|oil| oil.cell));
    if let BombKnowledge::Visible(bombs) = &parts.bombs {
        blocked.extend(bombs.iter().map(|bomb| bomb.cell));
    }
    let origin = rival.cell().ok_or(NoPlan::UnsupportedScene)?;
    let mut best = None;
    for direction in [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West,
    ] {
        let mut cell = origin;
        let mut length = 0;
        for _ in 0..3 {
            let Some(next) = adjacent(cell, direction) else {
                break;
            };
            let floor = parts
                .arena
                .index(next)
                .and_then(|index| parts.arena.terrain.get(index))
                == Some(&Terrain::Floor);
            if !floor || blocked.contains(&next) {
                break;
            }
            cell = next;
            length += 1;
        }
        let endpoint = Position::center(cell);
        let distance = endpoint.x.abs_diff(own.x) + endpoint.y.abs_diff(own.y);
        if best.is_none_or(|(_, old_length, old_distance)| {
            (length, distance) > (old_length, old_distance)
        }) {
            best = Some((direction, length, distance));
        }
    }
    Ok(best.expect("four cardinal retreat choices").0)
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
