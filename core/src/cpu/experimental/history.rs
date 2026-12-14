use std::collections::VecDeque;

use crate::cpu::{
    BombKnowledge, MemoryKey, MovementIntent, Observation, ObservedActor, WorkBudget, WorkError,
};
use crate::game::types::{TICKS_PER_SECOND, UNITS_PER_CELL};
use crate::game::{Direction, EntityId, Position, SpeedLevel, Tick};

use super::EscapeContinuation;

const MAX_RECORDS: usize = 32;
// The room mailbox clears an unrefreshed direction before the fifteenth later update.
const MOVEMENT_LEASE_UPDATES: u64 = 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnAdmission {
    pub key: MemoryKey,
    pub execution_tick: Tick,
    pub movement: Option<MovementIntent>,
    pub bomb_accepted: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistoryError {
    WrongKey,
    RegressingTick,
    InvalidObservation,
    WorkExhausted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StopBasis {
    pub(crate) tick: Tick,
    pub(crate) speed: SpeedLevel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExactError {
    Unconfirmed,
    WorkExhausted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Record {
    Observation { tick: Tick },
    Admission(OwnAdmission),
}

impl Record {
    const fn tick(self) -> Tick {
        match self {
            Self::Observation { tick } => tick,
            Self::Admission(admission) => admission.execution_tick,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct History {
    key: MemoryKey,
    pub(super) records: VecDeque<Record>,
    stop_basis: Option<StopBasis>,
    truncated_after_basis: bool,
    pending_bomb: Option<Tick>,
    origin_grace: Option<(EntityId, crate::game::CellId)>,
    pub(super) rival_grace_basis: Option<super::rival_grace_history::RivalGraceBasis>,
    pub(super) rival_origin_grace: Option<super::rival_grace_history::RivalGraceCertificate>,
    pub(super) proposed_continuation: Option<EscapeContinuation>,
    pub(super) active_continuation: Option<EscapeContinuation>,
    pub(super) expected_continuation_admission: Option<(Tick, MovementIntent)>,
    pub(super) continuation_observed_at: Option<Tick>,
}

impl History {
    #[must_use]
    pub fn new(key: MemoryKey) -> Self {
        Self {
            key,
            records: VecDeque::with_capacity(MAX_RECORDS),
            stop_basis: None,
            truncated_after_basis: false,
            pending_bomb: None,
            origin_grace: None,
            rival_grace_basis: None,
            rival_origin_grace: None,
            proposed_continuation: None,
            active_continuation: None,
            expected_continuation_admission: None,
            continuation_observed_at: None,
        }
    }

    pub fn observe(
        &mut self,
        observation: &Observation,
        work: &mut WorkBudget,
    ) -> Result<(), HistoryError> {
        let parts = observation.parts();
        if parts.world != self.key.world || parts.recipient != self.key.cpu_seat {
            self.invalidate_continuations();
            return Err(HistoryError::WrongKey);
        }
        if let Err(error) = self.require_tick(parts.tick) {
            self.invalidate_continuations();
            return Err(error);
        }
        let bomb_count = match &parts.bombs {
            BombKnowledge::Unavailable => 0,
            BombKnowledge::Visible(bombs) => bombs.len(),
        };
        let scan = parts
            .actors
            .len()
            .saturating_add(bomb_count)
            .saturating_add(parts.flames.len())
            .saturating_add(parts.pickups.len())
            .saturating_add(1);
        if let Err(error) = charge(work, scan) {
            self.invalidate_continuations();
            return Err(error);
        }
        let own = parts
            .actors
            .iter()
            .find_map(|actor| match actor {
                ObservedActor::Visible(actor) if actor.seat == self.key.cpu_seat => Some(actor),
                _ => None,
            })
            .cloned();
        let Some(own) = own else {
            self.invalidate_continuations();
            return Err(HistoryError::InvalidObservation);
        };
        if let Err(error) = charge(work, self.records.len()) {
            self.invalidate_continuations();
            return Err(error);
        }
        let continuation_slots = usize::from(self.proposed_continuation.is_some())
            .saturating_add(usize::from(self.active_continuation.is_some()));
        let continuation_scan = self
            .records
            .len()
            .checked_add(bomb_count)
            .and_then(|scan| scan.checked_add(parts.flames.len()))
            .and_then(|scan| scan.checked_mul(continuation_slots))
            .ok_or(HistoryError::WorkExhausted);
        if let Err(error) = continuation_scan.and_then(|scan| charge(work, scan)) {
            self.invalidate_continuations();
            return Err(error);
        }
        if let Err(error) = self.update_rival_origin_grace(observation, work) {
            self.invalidate_continuations();
            return Err(error);
        }
        self.update_continuation(
            parts.tick,
            own.id,
            &parts.bombs,
            &parts.flames,
            crate::cpu::rules_config(observation).map(|rules| rules.flame_ticks()),
        );
        if self.stop_confirmed_at(parts.tick) {
            self.stop_basis = Some(StopBasis {
                tick: parts.tick,
                speed: own.speed,
            });
            self.truncated_after_basis = false;
        }
        self.update_origin_grace(parts.tick, own.id, own.position, &parts.bombs);
        self.remember_rival_grace_basis(observation);
        self.push(Record::Observation { tick: parts.tick });
        Ok(())
    }

    pub fn admitted(&mut self, admission: OwnAdmission) -> Result<(), HistoryError> {
        if admission.key != self.key {
            return Err(HistoryError::WrongKey);
        }
        self.require_tick(admission.execution_tick)?;
        if admission.bomb_accepted {
            self.pending_bomb = Some(admission.execution_tick);
        }
        self.push(Record::Admission(admission));
        Ok(())
    }

    #[must_use]
    pub(crate) const fn key(&self) -> MemoryKey {
        self.key
    }

    #[must_use]
    pub(crate) const fn origin_grace(&self) -> Option<(EntityId, crate::game::CellId)> {
        self.origin_grace
    }

    pub(crate) fn rival_origin_grace(
        &self,
        tick: Tick,
    ) -> Option<super::rival_grace_history::RivalGraceCertificate> {
        match self.rival_origin_grace {
            Some(grace) if grace.observed_at == tick => Some(grace),
            Some(_) | None => None,
        }
    }

    pub(crate) fn exact_residual(
        &self,
        observation_tick: Tick,
        position: Position,
        heading: Direction,
        speed: SpeedLevel,
        work: &mut WorkBudget,
    ) -> Result<u16, ExactError> {
        let basis = self.stop_basis.ok_or(ExactError::Unconfirmed)?;
        let elapsed = observation_tick
            .0
            .checked_sub(basis.tick.0)
            .ok_or(ExactError::Unconfirmed)?;
        if elapsed > 256
            || basis.speed != speed
            || self.truncated_after_basis
            || self
                .records
                .back()
                .is_some_and(|record| record.tick() > observation_tick)
        {
            return Err(ExactError::Unconfirmed);
        }
        exact_charge(work, self.records.len())?;
        let mut active = MovementIntent::Stop;
        let mut last_direction_tick = None;
        let mut residual = 0_u16;
        let mut records = self.records.iter().peekable();
        for tick in basis.tick.0.saturating_add(1)..=observation_tick.0 {
            exact_charge(work, 1)?;
            while records.peek().is_some_and(|record| record.tick().0 < tick) {
                records.next();
            }
            while records.peek().is_some_and(|record| record.tick().0 == tick) {
                if let Some(Record::Admission(admission)) = records.next()
                    && let Some(movement) = admission.movement
                {
                    active = movement;
                    match movement {
                        MovementIntent::Stop => {
                            residual = 0;
                            last_direction_tick = None;
                        }
                        MovementIntent::Direction(_) => {
                            last_direction_tick = Some(admission.execution_tick);
                        }
                    }
                }
            }
            match active {
                MovementIntent::Stop => residual = 0,
                MovementIntent::Direction(_) => {
                    if last_direction_tick
                        .is_none_or(|pressed| tick - pressed.0 >= MOVEMENT_LEASE_UPDATES)
                    {
                        return Err(ExactError::Unconfirmed);
                    }
                    residual = (residual + speed.units_per_second()) % TICKS_PER_SECOND;
                }
            }
        }
        let centered_transverse = match heading {
            Direction::North | Direction::South => position.x.rem_euclid(UNITS_PER_CELL),
            Direction::East | Direction::West => position.y.rem_euclid(UNITS_PER_CELL),
        } == UNITS_PER_CELL / 2;
        centered_transverse
            .then_some(residual)
            .ok_or(ExactError::Unconfirmed)
    }

    fn stop_confirmed_at(&self, observation_tick: Tick) -> bool {
        let mut stopped = false;
        for record in &self.records {
            let Record::Admission(admission) = record else {
                continue;
            };
            if admission.execution_tick > observation_tick {
                continue;
            }
            match admission.movement {
                Some(MovementIntent::Stop) => stopped = true,
                Some(MovementIntent::Direction(_)) => stopped = false,
                None => {}
            }
        }
        stopped
    }

    fn require_tick(&self, tick: Tick) -> Result<(), HistoryError> {
        if self
            .records
            .back()
            .is_some_and(|record| tick < record.tick())
        {
            Err(HistoryError::RegressingTick)
        } else {
            Ok(())
        }
    }

    fn push(&mut self, record: Record) {
        if self.records.len() == MAX_RECORDS
            && let Some(Record::Admission(admission)) = self.records.pop_front()
            && self
                .stop_basis
                .is_some_and(|basis| admission.execution_tick > basis.tick)
        {
            self.truncated_after_basis = true;
        }
        self.records.push_back(record);
    }

    fn update_origin_grace(
        &mut self,
        tick: Tick,
        owner: EntityId,
        position: Position,
        bombs: &BombKnowledge,
    ) {
        let BombKnowledge::Visible(bombs) = bombs else {
            self.origin_grace = None;
            self.pending_bomb = None;
            return;
        };
        if let Some((id, cell)) = self.origin_grace
            && (!bombs.iter().any(|bomb| bomb.id == id && bomb.cell == cell)
                || !crate::game::geometry::position_overlaps_cell(position, cell))
        {
            self.origin_grace = None;
        }
        if let Some(placed_at) = self.pending_bomb.filter(|placed_at| *placed_at <= tick) {
            self.origin_grace = bombs
                .iter()
                .find(|bomb| {
                    bomb.owner == owner
                        && bomb.placed_at == placed_at
                        && crate::game::geometry::position_overlaps_cell(position, bomb.cell)
                })
                .map(|bomb| (bomb.id, bomb.cell));
            self.pending_bomb = None;
        }
    }
}

fn charge(work: &mut WorkBudget, count: usize) -> Result<(), HistoryError> {
    let units = u32::try_from(count).map_err(|_| HistoryError::WorkExhausted)?;
    work.try_take(units)
        .map_err(|WorkError::Exhausted| HistoryError::WorkExhausted)
}

fn exact_charge(work: &mut WorkBudget, count: usize) -> Result<(), ExactError> {
    let units = u32::try_from(count).map_err(|_| ExactError::WorkExhausted)?;
    work.try_take(units)
        .map_err(|WorkError::Exhausted| ExactError::WorkExhausted)
}
