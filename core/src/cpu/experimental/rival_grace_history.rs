use crate::cpu::{BombKnowledge, Observation, ObservedActor, ObservedBombTrigger, WorkBudget};
use crate::game::{BlastKind, CellId, EntityId, SeatId, Tick};

use super::history::{History, HistoryError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RivalGraceCertificate {
    pub(super) bomb: EntityId,
    pub(super) cell: CellId,
    pub(super) owner: EntityId,
    pub(super) observed_at: Tick,
    pub(super) placed_at: Tick,
    pub(super) range: u16,
    pub(super) remaining: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct RivalGraceBasis {
    tick: Tick,
    world: crate::cpu::WorldId,
    rules: StableRules,
    actors: Vec<StableActor>,
    bombs: Vec<StableBomb>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct StableRules {
    version: u16,
    punch: crate::game::PunchActivationPolicy,
    tick_rate: u16,
    settings: crate::room::RoomSettings,
    running_updates: u16,
    remaining_ticks: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct StableActor {
    id: EntityId,
    seat: SeatId,
    alive: bool,
    last_teleport: Option<Tick>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct StableBomb {
    id: EntityId,
    placed_at: Tick,
    cell: CellId,
    owner: EntityId,
    range: u16,
    remaining: u16,
}

impl History {
    pub(super) fn update_rival_origin_grace(
        &mut self,
        observation: &Observation,
        work: &mut WorkBudget,
    ) -> Result<(), HistoryError> {
        let current_scan = observation
            .parts()
            .actors
            .len()
            .checked_add(match &observation.parts().bombs {
                BombKnowledge::Visible(bombs) => bombs.len(),
                BombKnowledge::Unavailable => 0,
            })
            .ok_or(HistoryError::WorkExhausted)?;
        let Some(basis) = &self.rival_grace_basis else {
            self.rival_origin_grace = None;
            work.try_take(u32::try_from(current_scan).map_err(|_| HistoryError::WorkExhausted)?)
                .map_err(|_| HistoryError::WorkExhausted)?;
            return Ok(());
        };
        let parts = observation.parts();
        let BombKnowledge::Visible(bombs) = &parts.bombs else {
            self.rival_origin_grace = None;
            return Ok(());
        };
        let pairs = basis
            .bombs
            .len()
            .checked_mul(bombs.len())
            .and_then(|value| value.checked_mul(2))
            .ok_or(HistoryError::WorkExhausted)?;
        let overlap_scans = bombs
            .len()
            .checked_mul(parts.actors.len())
            .ok_or(HistoryError::WorkExhausted)?;
        let scans = basis
            .actors
            .len()
            .checked_add(basis.bombs.len())
            .and_then(|value| value.checked_add(parts.actors.len()))
            .and_then(|value| value.checked_add(bombs.len()))
            .and_then(|value| value.checked_add(current_scan))
            .and_then(|value| value.checked_add(pairs))
            .and_then(|value| value.checked_add(overlap_scans))
            .and_then(|value| value.checked_add(parts.actors.len()))
            .and_then(|value| value.checked_add(bombs.len()))
            .ok_or(HistoryError::WorkExhausted)?;
        work.try_take(u32::try_from(scans).map_err(|_| HistoryError::WorkExhausted)?)
            .map_err(|_| HistoryError::WorkExhausted)?;
        if let Some(cert) = self.rival_origin_grace {
            self.rival_origin_grace = bombs
                .iter()
                .find(|bomb| {
                    bomb.id == cert.bomb
                        && bomb.cell == cert.cell
                        && bomb.owner == cert.owner
                        && bomb.placed_at == cert.placed_at
                        && bomb.range == cert.range
                        && canonical_timer(observation, bomb)
                })
                .filter(|_| actor_overlaps(parts, cert.owner, cert.cell))
                .map(|bomb| RivalGraceCertificate {
                    observed_at: parts.tick,
                    remaining: bomb_remaining(bomb).unwrap(),
                    ..cert
                });
        }
        if !stable_transition(basis, observation) {
            self.rival_origin_grace = None;
            return Ok(());
        }
        if self.rival_origin_grace.is_some() {
            return Ok(());
        }
        let own = parts
            .actors
            .iter()
            .find(|actor| actor.seat() == parts.recipient)
            .map(ObservedActor::id);
        let candidates = bombs
            .iter()
            .filter(|bomb| {
                Some(bomb.owner) != own
                    && !basis.bombs.iter().any(|old| old.id == bomb.id)
                    && basis.tick < bomb.placed_at
                    && bomb.placed_at <= parts.tick
                    && bomb.blast == BlastKind::Standard
                    && matches!(
                        bomb.trigger,
                        ObservedBombTrigger::Timed {
                            remaining_ticks: 1..,
                            paused: false
                        }
                    )
                    && canonical_timer(observation, bomb)
                    && actor_overlaps(parts, bomb.owner, bomb.cell)
            })
            .map(|bomb| RivalGraceCertificate {
                bomb: bomb.id,
                cell: bomb.cell,
                owner: bomb.owner,
                observed_at: parts.tick,
                placed_at: bomb.placed_at,
                range: bomb.range,
                remaining: bomb_remaining(bomb).unwrap(),
            })
            .collect::<Vec<_>>();
        if candidates.len() == 1 {
            self.rival_origin_grace = candidates.first().copied();
        }
        Ok(())
    }

    pub(super) fn remember_rival_grace_basis(&mut self, observation: &Observation) {
        let renewal = self.active_continuation.is_some() || self.proposed_continuation.is_some();
        self.rival_grace_basis = basis(observation, renewal);
        if self.rival_grace_basis.is_none() {
            self.rival_origin_grace = None;
        }
    }
}

impl RivalGraceCertificate {
    pub(super) fn matches(self, bomb: &crate::cpu::ObservedBomb, tick: Tick) -> bool {
        self.observed_at == tick
            && bomb.id == self.bomb
            && bomb.cell == self.cell
            && bomb.owner == self.owner
            && bomb.placed_at == self.placed_at
            && bomb.range == self.range
            && bomb.blast == BlastKind::Standard
            && bomb_remaining(bomb) == Some(self.remaining)
    }
}

fn stable_transition(basis: &RivalGraceBasis, observation: &Observation) -> bool {
    let parts = observation.parts();
    let Some(delta) = parts.tick.0.checked_sub(basis.tick.0) else {
        return false;
    };
    if delta != 3 || basis.world != parts.world || basis.rules.static_changed(parts, delta) {
        return false;
    }
    let actors = stable_actors(observation);
    if actors.as_deref() != Some(&basis.actors) {
        return false;
    }
    let BombKnowledge::Visible(current) = &parts.bombs else {
        return false;
    };
    let Ok(delta) = u16::try_from(delta) else {
        return false;
    };
    current.iter().all(|bomb| {
        basis
            .bombs
            .iter()
            .find(|old| old.id == bomb.id)
            .is_none_or(|old| {
                stable_bomb(bomb).is_some_and(|new| {
                    new.id == old.id
                        && new.placed_at == old.placed_at
                        && new.cell == old.cell
                        && new.owner == old.owner
                        && new.range == old.range
                        && old.remaining.checked_sub(delta) == Some(new.remaining)
                })
            })
    })
}

impl StableRules {
    fn static_changed(self, parts: &crate::cpu::ObservationParts, delta: u64) -> bool {
        self.version != parts.rules.version
            || self.punch != parts.rules.punch_activation_policy
            || self.tick_rate != parts.rules.tick_rate
            || self.settings != parts.rules.settings
            || self
                .running_updates
                .checked_add(u16::try_from(delta).unwrap_or(u16::MAX))
                != Some(parts.rules.running_updates)
            || self
                .remaining_ticks
                .checked_sub(u16::try_from(delta).unwrap_or(u16::MAX))
                != Some(parts.rules.remaining_ticks)
            || !parts.oil.is_empty()
    }
}

fn basis(observation: &Observation, renewal: bool) -> Option<RivalGraceBasis> {
    let parts = observation.parts();
    let BombKnowledge::Visible(bombs) = &parts.bombs else {
        return None;
    };
    let limit = if renewal { 4 } else { 2 };
    if parts.actors.len() != 2 || bombs.len() > limit {
        return None;
    }
    Some(RivalGraceBasis {
        tick: parts.tick,
        world: parts.world,
        rules: StableRules {
            version: parts.rules.version,
            punch: parts.rules.punch_activation_policy,
            tick_rate: parts.rules.tick_rate,
            settings: parts.rules.settings,
            running_updates: parts.rules.running_updates,
            remaining_ticks: parts.rules.remaining_ticks,
        },
        actors: stable_actors(observation)?,
        bombs: bombs
            .iter()
            .map(|bomb| {
                canonical_timer(observation, bomb)
                    .then(|| stable_bomb(bomb))
                    .flatten()
            })
            .collect::<Option<Vec<_>>>()?,
    })
}

fn stable_actors(observation: &Observation) -> Option<Vec<StableActor>> {
    observation
        .parts()
        .actors
        .iter()
        .map(|actor| match actor {
            ObservedActor::Visible(actor)
                if actor.alive
                    && actor.equipment.is_none()
                    && actor.weapon.is_none()
                    && actor.effects.is_empty()
                    && !actor.voluntary_actions_frozen
                    && actor.damage_grace_remaining_ticks == 0 =>
            {
                Some(StableActor {
                    id: actor.id,
                    seat: actor.seat,
                    alive: actor.alive,
                    last_teleport: actor.last_teleport_tick,
                })
            }
            _ => None,
        })
        .collect()
}

fn stable_bomb(bomb: &crate::cpu::ObservedBomb) -> Option<StableBomb> {
    let ObservedBombTrigger::Timed {
        remaining_ticks,
        paused: false,
    } = bomb.trigger
    else {
        return None;
    };
    (bomb.blast == BlastKind::Standard).then_some(StableBomb {
        id: bomb.id,
        placed_at: bomb.placed_at,
        cell: bomb.cell,
        owner: bomb.owner,
        range: bomb.range,
        remaining: remaining_ticks,
    })
}

fn bomb_remaining(bomb: &crate::cpu::ObservedBomb) -> Option<u16> {
    match bomb.trigger {
        ObservedBombTrigger::Timed {
            remaining_ticks,
            paused: false,
        } => Some(remaining_ticks),
        _ => None,
    }
}

fn actor_overlaps(parts: &crate::cpu::ObservationParts, owner: EntityId, cell: CellId) -> bool {
    parts.actors.iter().any(|actor| match actor {
        ObservedActor::Visible(actor) if actor.id == owner => {
            crate::game::geometry::position_overlaps_cell(actor.position, cell)
        }
        _ => false,
    })
}

fn canonical_timer(observation: &Observation, bomb: &crate::cpu::ObservedBomb) -> bool {
    let ObservedBombTrigger::Timed {
        remaining_ticks,
        paused: false,
    } = bomb.trigger
    else {
        return false;
    };
    bomb.placed_at
        .0
        .checked_add(observation.parts().rules.settings.bomb_fuse_ticks())
        == observation
            .parts()
            .tick
            .0
            .checked_add(u64::from(remaining_ticks))
}
