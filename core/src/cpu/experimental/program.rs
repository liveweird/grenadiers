use std::collections::BTreeSet;

use crate::cpu::{BombKnowledge, MovementIntent, Observation, WorkBudget};
use crate::game::types::{TICKS_PER_SECOND, UNITS_PER_CELL};
use crate::game::{CellId, Direction, Position, Terrain};

use super::NoPlan;
use super::scene::TacticalScene;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OwnProgram {
    Move(Direction),
    BentMove(BendProgram),
    Plant(Direction),
    BentPlant(BendProgram),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct BendProgram {
    pub(super) root: Direction,
    pub(super) turn: Direction,
    pub(super) switch_offset: u8,
    pub(super) end_offset: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RivalProgram {
    Continue,
    Counter,
    Stationary,
}

impl RivalProgram {
    pub(super) fn hypotheses(occupied: bool) -> &'static [Self] {
        const FRESH: [RivalProgram; 2] = [RivalProgram::Continue, RivalProgram::Counter];
        const OCCUPIED: [RivalProgram; 3] = [
            RivalProgram::Continue,
            RivalProgram::Counter,
            RivalProgram::Stationary,
        ];
        if occupied { &OCCUPIED } else { &FRESH }
    }
}

pub(super) fn own_intent(
    program: OwnProgram,
    offset: u64,
    reengage: Option<Direction>,
) -> MovementIntent {
    if matches!(program, OwnProgram::BentMove(bend) | OwnProgram::BentPlant(bend) if offset >= u64::from(bend.end_offset))
    {
        return MovementIntent::Stop;
    }
    let root = match program {
        OwnProgram::Move(direction) if offset < 12 => Some(direction),
        OwnProgram::Plant(direction) if offset < 60 => Some(direction),
        OwnProgram::BentMove(bend) | OwnProgram::BentPlant(bend)
            if offset < u64::from(bend.switch_offset) =>
        {
            Some(bend.root)
        }
        OwnProgram::BentMove(bend) | OwnProgram::BentPlant(bend)
            if offset < u64::from(bend.end_offset) =>
        {
            Some(bend.turn)
        }
        OwnProgram::Move(_)
        | OwnProgram::BentMove(_)
        | OwnProgram::Plant(_)
        | OwnProgram::BentPlant(_) => None,
    };
    root.or_else(|| (210..222).contains(&offset).then_some(reengage).flatten())
        .map_or(MovementIntent::Stop, MovementIntent::Direction)
}

pub(super) const fn root_direction(program: OwnProgram) -> Direction {
    match program {
        OwnProgram::Move(direction) | OwnProgram::Plant(direction) => direction,
        OwnProgram::BentMove(bend) | OwnProgram::BentPlant(bend) => bend.root,
    }
}

pub(super) fn bend_program(
    observation: &Observation,
    scene: &TacticalScene,
    root: Direction,
    work: &mut WorkBudget,
) -> Result<Option<BendProgram>, NoPlan> {
    let parts = observation.parts();
    let scans = parts
        .arena
        .blocks
        .len()
        .checked_add(parts.oil.len())
        .ok_or(NoPlan::WorkExhausted)?;
    work.try_take(u32::try_from(scans).map_err(|_| NoPlan::WorkExhausted)?)
        .map_err(|_| NoPlan::WorkExhausted)?;
    let blocked = parts.arena.blocks.iter().copied().collect::<BTreeSet<_>>();
    let origin = scene.own.position.cell().ok_or(NoPlan::UnsupportedScene)?;
    let Some(first) = adjacent(origin, root).filter(|cell| is_open(observation, &blocked, *cell))
    else {
        return Ok(None);
    };
    let turn = perpendicular(root).into_iter().find(|direction| {
        adjacent(first, *direction).is_some_and(|cell| is_open(observation, &blocked, cell))
    });
    let Some(turn) = turn else {
        return Ok(None);
    };
    let target = Position::center(first);
    let distance = match root {
        Direction::North | Direction::South => scene.own.position.y.abs_diff(target.y),
        Direction::East | Direction::West => scene.own.position.x.abs_diff(target.x),
    };
    let speed = u32::from(scene.own.speed.units_per_second());
    let residual = u32::from(scene.residual);
    let updates = (1_u32..=60)
        .find(|updates| (residual + updates * speed) / 60 >= distance)
        .ok_or(NoPlan::UnsupportedScene)?;
    let switch_offset = updates.next_multiple_of(3);
    if switch_offset >= 60 {
        return Ok(None);
    }
    Ok(Some(BendProgram {
        root,
        turn,
        switch_offset: u8::try_from(switch_offset).map_err(|_| NoPlan::UnsupportedScene)?,
        end_offset: 60,
    }))
}

pub(super) fn alignment_programs(
    observation: &Observation,
    scene: &TacticalScene,
    work: &mut WorkBudget,
) -> Result<[Option<BendProgram>; 2], NoPlan> {
    let parts = observation.parts();
    let scans = parts
        .arena
        .blocks
        .len()
        .checked_add(parts.oil.len())
        .ok_or(NoPlan::WorkExhausted)?;
    work.try_take(u32::try_from(scans).map_err(|_| NoPlan::WorkExhausted)?)
        .map_err(|_| NoPlan::WorkExhausted)?;
    let blocked = parts.arena.blocks.iter().copied().collect::<BTreeSet<_>>();
    let origin = scene.own.position.cell().ok_or(NoPlan::UnsupportedScene)?;
    let center = Position::center(origin);
    let (root, distance) = if scene.own.position.x == center.x && scene.own.position.y != center.y {
        (
            if scene.own.position.y < center.y {
                Direction::South
            } else {
                Direction::North
            },
            scene.own.position.y.abs_diff(center.y),
        )
    } else if scene.own.position.y == center.y && scene.own.position.x != center.x {
        (
            if scene.own.position.x < center.x {
                Direction::East
            } else {
                Direction::West
            },
            scene.own.position.x.abs_diff(center.x),
        )
    } else {
        return Ok([None, None]);
    };
    let speed = u32::from(scene.own.speed.units_per_second());
    let residual = u32::from(scene.residual);
    let crossing = (1_u32..=60)
        .find(|updates| (residual + updates * speed) / u32::from(TICKS_PER_SECOND) >= distance)
        .ok_or(NoPlan::UnsupportedScene)?;
    let switch = crossing.next_multiple_of(3);
    let traveled = (residual + switch * speed) / u32::from(TICKS_PER_SECOND);
    let overshoot = traveled - distance;
    let next = (residual + (switch + 3) * speed) / u32::from(TICKS_PER_SECOND) - traveled;
    let tolerance = u32::try_from(
        crate::cpu::rules_config(observation)
            .ok_or(NoPlan::UnsupportedScene)?
            .turn_assist(),
    )
    .map_err(|_| NoPlan::UnsupportedScene)?;
    if switch >= 60
        || overshoot > tolerance
        || overshoot > next
        || traveled >= u32::try_from(UNITS_PER_CELL / 2).expect("positive half cell") + distance
    {
        return Ok([None, None]);
    }
    let switch_offset = u8::try_from(switch).map_err(|_| NoPlan::UnsupportedScene)?;
    let mut programs = [None, None];
    for (slot, turn) in programs.iter_mut().zip(perpendicular(root)) {
        if adjacent(origin, turn).is_some_and(|cell| is_open(observation, &blocked, cell)) {
            *slot = Some(BendProgram {
                root,
                turn,
                switch_offset,
                end_offset: 60,
            });
        }
    }
    Ok(programs)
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
        RivalProgram::Continue | RivalProgram::Counter | RivalProgram::Stationary => {
            MovementIntent::Stop
        }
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

fn is_open(observation: &Observation, blocked: &BTreeSet<CellId>, cell: CellId) -> bool {
    observation
        .parts()
        .arena
        .index(cell)
        .and_then(|index| observation.parts().arena.terrain.get(index))
        == Some(&Terrain::Floor)
        && !blocked.contains(&cell)
        && !observation.parts().oil.iter().any(|oil| oil.cell == cell)
}

const fn perpendicular(direction: Direction) -> [Direction; 2] {
    match direction {
        Direction::North | Direction::South => [Direction::West, Direction::East],
        Direction::East | Direction::West => [Direction::North, Direction::South],
    }
}
