use crate::cpu::MovementIntent;
use crate::game::types::{TICKS_PER_SECOND, UNITS_PER_CELL};
use crate::game::{CellId, Direction, EntityId, Position, SpeedLevel, Tick};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EscapeContinuation {
    pub(crate) owner: EntityId,
    pub(crate) bomb_cell: CellId,
    pub(crate) bomb_range: u16,
    pub(crate) placed_at: Tick,
    pub(crate) started_at: Tick,
    pub(crate) root: Direction,
    pub(crate) turn: Direction,
    pub(crate) switch_at: Tick,
    pub(crate) end_at: Tick,
    pub(crate) retire_at: Tick,
    pub(crate) expected_detonation: Option<Tick>,
    pub(crate) observed_bomb: Option<EntityId>,
    pub(crate) speed: SpeedLevel,
    pub(crate) initial_residual: u16,
}

impl EscapeContinuation {
    pub(crate) fn movement_at(self, tick: Tick) -> MovementIntent {
        if tick < self.switch_at {
            MovementIntent::Direction(self.root)
        } else if tick < self.end_at {
            MovementIntent::Direction(self.turn)
        } else {
            MovementIntent::Stop
        }
    }

    pub(crate) fn residual_at(
        self,
        tick: Tick,
        position: Position,
        heading: Direction,
        speed: SpeedLevel,
    ) -> Option<u16> {
        if speed != self.speed || tick < self.started_at || tick > self.retire_at {
            return None;
        }
        let movement = self.movement_at(tick);
        let MovementIntent::Direction(_) = movement else {
            return Some(0);
        };
        let centered_transverse = match heading {
            Direction::North | Direction::South => position.x.rem_euclid(UNITS_PER_CELL),
            Direction::East | Direction::West => position.y.rem_euclid(UNITS_PER_CELL),
        } == UNITS_PER_CELL / 2;
        if !centered_transverse {
            return None;
        }
        let updates = tick.0.checked_sub(self.started_at.0)?.checked_add(1)?;
        let total = u64::from(self.initial_residual)
            .checked_add(updates.checked_mul(u64::from(speed.units_per_second()))?)?;
        u16::try_from(total % u64::from(TICKS_PER_SECOND)).ok()
    }
}
