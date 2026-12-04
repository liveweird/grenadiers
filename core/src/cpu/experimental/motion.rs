use crate::cpu::forecast::{HazardForecast, TickWindow};
use crate::cpu::{MovementIntent, Observation, WorkBudget, WorkError};
use crate::game::effects::EffectiveSpeed;
use crate::game::geometry::{boundary_distance, distance_to_blocking_cell};
use crate::game::player_collision::{PlayerObstacle, clip_player_segment};
use crate::game::types::UNITS_PER_CELL;
use crate::game::{
    CellId, Direction, MovementSegment, MovementTrace, Position, SeatId, SpeedLevel, Terrain, Tick,
};

use super::grace::BombGrace;
use super::hazard::windows_intersect_charged;
use super::scene::TacticalScene;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MotionError {
    WorkExhausted,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Motion {
    pub(super) position: Position,
    pub(super) heading: Direction,
    pub(super) residual: u16,
    pending: Option<(Direction, i32)>,
}
impl Motion {
    pub(super) const fn own(scene: &TacticalScene, heading: Direction) -> Self {
        Self {
            position: scene.own.position,
            heading,
            residual: scene.residual,
            pending: None,
        }
    }

    pub(super) const fn rival(scene: &TacticalScene, heading: Direction, residual: u16) -> Self {
        Self {
            position: scene.rival.position,
            heading,
            residual,
            pending: None,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn advance(
        &mut self,
        observation: &Observation,
        forecast: &HazardForecast,
        movement: MovementIntent,
        speed: SpeedLevel,
        seat: SeatId,
        obstacles: &[PlayerObstacle],
        tick: Tick,
        grace: BombGrace,
        work: &mut WorkBudget,
    ) -> Result<MovementTrace, MotionError> {
        take(work, 1)?;
        let start = self.position;
        let mut trace = MovementTrace::new(start);
        let MovementIntent::Direction(direction) = movement else {
            self.residual = 0;
            self.pending = None;
            return Ok(trace);
        };
        if self.pending.is_some_and(|pending| pending.0 != direction) {
            self.pending = None;
        }
        let (mut budget, residual) =
            EffectiveSpeed::from_modifiers(speed, 0, false).advance(self.residual);
        self.residual = residual;
        if same_axis(self.heading, direction) {
            self.heading = direction;
            let before = self.position;
            self.move_axis(
                observation,
                forecast,
                direction,
                budget,
                seat,
                obstacles,
                tick,
                grace,
                work,
            )?;
            push_if_moved(&mut trace, before, self.position);
            return Ok(trace);
        }
        let target = self.pending.map_or_else(
            || nearest_center(alignment_coordinate(direction, self.position)),
            |pending| pending.1,
        );
        let correction = target - alignment_coordinate(direction, self.position);
        if correction.unsigned_abs() > observation.parts().rules.settings.turn_assist_units() as u32
        {
            return Ok(trace);
        }
        if correction != 0 {
            let correction_direction = correction_direction(direction, correction);
            let requested = budget.min(correction.abs());
            if self.pending.is_none()
                && self.static_distance(
                    observation,
                    forecast,
                    correction_direction,
                    requested,
                    tick,
                    grace,
                    work,
                )? != requested
            {
                return Ok(trace);
            }
            let before = self.position;
            let moved = self.move_axis(
                observation,
                forecast,
                correction_direction,
                requested,
                seat,
                obstacles,
                tick,
                grace,
                work,
            )?;
            push_if_moved(&mut trace, before, self.position);
            budget -= moved;
            if moved != requested || alignment_coordinate(direction, self.position) != target {
                self.pending = Some((direction, target));
                return Ok(trace);
            }
        }
        self.pending = None;
        self.heading = direction;
        let before = self.position;
        self.move_axis(
            observation,
            forecast,
            direction,
            budget,
            seat,
            obstacles,
            tick,
            grace,
            work,
        )?;
        push_if_moved(&mut trace, before, self.position);
        Ok(trace)
    }

    #[allow(clippy::too_many_arguments)]
    fn move_axis(
        &mut self,
        observation: &Observation,
        forecast: &HazardForecast,
        direction: Direction,
        requested: i32,
        seat: SeatId,
        obstacles: &[PlayerObstacle],
        tick: Tick,
        grace: BombGrace,
        work: &mut WorkBudget,
    ) -> Result<i32, MotionError> {
        let mut allowed = self.static_distance(
            observation,
            forecast,
            direction,
            requested,
            tick,
            grace,
            work,
        )?;
        take(work, 1)?;
        allowed = allowed
            .min(clip_player_segment(seat, self.position, direction, allowed, obstacles).distance);
        self.position = translated(self.position, direction, allowed);
        Ok(allowed)
    }

    #[allow(clippy::too_many_arguments)]
    fn static_distance(
        &self,
        observation: &Observation,
        forecast: &HazardForecast,
        direction: Direction,
        requested: i32,
        tick: Tick,
        grace: BombGrace,
        work: &mut WorkBudget,
    ) -> Result<i32, MotionError> {
        let arena = &observation.parts().arena;
        let mut allowed = boundary_distance(
            self.position,
            direction,
            requested,
            arena.width,
            arena.height,
        );
        let end = translated(self.position, direction, allowed);
        let segment = MovementSegment::new(self.position, end);
        let width = i32::from(arena.width);
        let height = i32::from(arena.height);
        let left = self.position.x.min(end.x).div_euclid(UNITS_PER_CELL) - 1;
        let right = self.position.x.max(end.x).div_euclid(UNITS_PER_CELL) + 1;
        let top = self.position.y.min(end.y).div_euclid(UNITS_PER_CELL) - 1;
        let bottom = self.position.y.max(end.y).div_euclid(UNITS_PER_CELL) + 1;
        for row in top.max(0)..=bottom.min(height - 1) {
            for column in left.max(0)..=right.min(width - 1) {
                take(work, 1)?;
                let cell = CellId::new(column as u16, row as u16);
                if !segment.overlaps_cell(cell) || grace.permits(cell) {
                    continue;
                }
                let terrain = arena
                    .index(cell)
                    .and_then(|index| arena.terrain.get(index))
                    .copied();
                let blocked = if terrain != Some(Terrain::Floor) {
                    true
                } else if let Some(cell_forecast) = forecast.cell(cell) {
                    windows_intersect_charged(
                        &cell_forecast.blocking,
                        TickWindow {
                            start: tick,
                            end: Tick(tick.0.saturating_add(2)),
                        },
                        work,
                    )?
                } else {
                    false
                };
                if blocked
                    && let Some(distance) =
                        distance_to_blocking_cell(self.position, direction, cell)
                {
                    allowed = allowed.min(distance);
                }
            }
        }
        Ok(allowed)
    }
}

const fn same_axis(left: Direction, right: Direction) -> bool {
    matches!(
        (left, right),
        (
            Direction::North | Direction::South,
            Direction::North | Direction::South
        ) | (
            Direction::East | Direction::West,
            Direction::East | Direction::West
        )
    )
}

const fn alignment_coordinate(direction: Direction, position: Position) -> i32 {
    match direction {
        Direction::North | Direction::South => position.x,
        Direction::East | Direction::West => position.y,
    }
}

fn nearest_center(coordinate: i32) -> i32 {
    coordinate
        .div_euclid(UNITS_PER_CELL)
        .saturating_mul(UNITS_PER_CELL)
        .saturating_add(UNITS_PER_CELL / 2)
}

const fn correction_direction(direction: Direction, correction: i32) -> Direction {
    match (direction, correction > 0) {
        (Direction::North | Direction::South, true) => Direction::East,
        (Direction::North | Direction::South, false) => Direction::West,
        (Direction::East | Direction::West, true) => Direction::South,
        (Direction::East | Direction::West, false) => Direction::North,
    }
}

const fn translated(position: Position, direction: Direction, distance: i32) -> Position {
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

fn push_if_moved(trace: &mut MovementTrace, start: Position, end: Position) {
    if start != end {
        trace.push(MovementSegment::new(start, end));
    }
}

fn take(work: &mut WorkBudget, units: u32) -> Result<(), MotionError> {
    work.try_take(units)
        .map_err(|WorkError::Exhausted| MotionError::WorkExhausted)
}
