use crate::cpu::{BombKnowledge, MovementIntent, ObservedBombTrigger, ObservedFlame};
use crate::game::{BlastKind, EntityId, Tick};

use super::history::{History, Record};
use super::{Decision, EscapeContinuation};

impl History {
    pub fn remember_decision(&mut self, decision: &Decision) {
        let Some(continuation) = decision.continuation else {
            self.proposed_continuation = None;
            self.clear_active_continuation();
            return;
        };
        let Ok(proposal) = decision.proposal else {
            self.proposed_continuation = None;
            self.clear_active_continuation();
            return;
        };
        if self.active_continuation == Some(continuation) {
            self.expected_continuation_admission =
                Some((proposal.execution_tick, proposal.intent.movement));
        } else if continuation.placed_at < continuation.started_at {
            self.proposed_continuation = None;
            self.active_continuation = Some(continuation);
            self.continuation_observed_at = proposal.execution_tick.0.checked_sub(1).map(Tick);
            self.expected_continuation_admission =
                Some((proposal.execution_tick, proposal.intent.movement));
        } else {
            self.proposed_continuation = Some(continuation);
        }
    }

    #[must_use]
    pub(crate) const fn continuation(&self) -> Option<EscapeContinuation> {
        self.active_continuation
    }

    pub(super) fn update_continuation(
        &mut self,
        tick: Tick,
        owner: EntityId,
        bombs: &BombKnowledge,
        flames: &[ObservedFlame],
        flame_ticks: Option<u64>,
    ) {
        if let Some(active) = self.active_continuation {
            let cadence_matches = self
                .continuation_observed_at
                .and_then(|last| last.0.checked_add(3).map(Tick))
                == Some(tick);
            let admission_matches =
                self.expected_continuation_admission
                    .and_then(|(expected, movement)| {
                        self.effective_admission(expected)
                            .map(|actual| actual.0 == Some(movement))
                    })
                    == Some(true);
            if !cadence_matches
                || !admission_matches
                || (active.placed_at == active.started_at && owner != active.owner)
                || tick >= active.retire_at
                || !hazard_matches(active, tick, bombs, flames, flame_ticks)
            {
                self.clear_active_continuation();
            } else {
                self.continuation_observed_at = Some(tick);
                self.expected_continuation_admission = None;
            }
        }
        let Some(proposed) = self.proposed_continuation else {
            return;
        };
        if tick.0.checked_sub(proposed.started_at.0) != Some(2) {
            if tick >= proposed.started_at {
                self.proposed_continuation = None;
            }
            return;
        }
        let own_plant = proposed.owner == owner;
        let admitted =
            self.effective_admission(proposed.started_at)
                .is_some_and(|(movement, bomb)| {
                    movement == Some(MovementIntent::Direction(proposed.root))
                        && (!own_plant || bomb)
                });
        let placed = match bombs {
            BombKnowledge::Visible(bombs) => bombs.iter().find(|bomb| {
                bomb.owner == proposed.owner
                    && bomb.placed_at == proposed.placed_at
                    && bomb.cell == proposed.bomb_cell
                    && bomb.range == proposed.bomb_range
                    && bomb.blast == BlastKind::Standard
                    && canonical_timer(bomb, tick)
            }),
            BombKnowledge::Unavailable => None,
        };
        self.proposed_continuation = None;
        if admitted && placed.is_some() && (!own_plant || owner == proposed.owner) {
            let mut active = proposed;
            if active.expected_detonation.is_some() {
                active.observed_bomb = placed.map(|bomb| bomb.id);
            }
            self.active_continuation = Some(active);
            self.continuation_observed_at = Some(tick);
            self.expected_continuation_admission = None;
        }
    }

    fn effective_admission(&self, tick: Tick) -> Option<(Option<MovementIntent>, bool)> {
        let mut found = false;
        let mut movement = None;
        let mut bomb = false;
        for record in &self.records {
            let Record::Admission(admission) = record else {
                continue;
            };
            if admission.execution_tick == tick {
                found = true;
                if admission.movement.is_some() {
                    movement = admission.movement;
                }
                bomb |= admission.bomb_accepted;
            }
        }
        found.then_some((movement, bomb))
    }

    fn clear_active_continuation(&mut self) {
        self.active_continuation = None;
        self.expected_continuation_admission = None;
        self.continuation_observed_at = None;
    }

    pub(super) fn invalidate_continuations(&mut self) {
        self.proposed_continuation = None;
        self.clear_active_continuation();
        self.rival_grace_basis = None;
        self.rival_origin_grace = None;
    }
}

fn hazard_matches(
    continuation: EscapeContinuation,
    tick: Tick,
    bombs: &BombKnowledge,
    flames: &[ObservedFlame],
    flame_ticks: Option<u64>,
) -> bool {
    let BombKnowledge::Visible(bombs) = bombs else {
        return false;
    };
    if continuation.placed_at < continuation.started_at {
        let Some(flame_ticks) = flame_ticks else {
            return false;
        };
        let mut latest = None;
        for bomb in bombs {
            let ObservedBombTrigger::Timed {
                remaining_ticks,
                paused: false,
            } = bomb.trigger
            else {
                return false;
            };
            let Some(retire_at) = tick
                .0
                .checked_add(u64::from(remaining_ticks))
                .and_then(|tick| tick.checked_add(flame_ticks))
                .map(Tick)
            else {
                return false;
            };
            latest = Some(latest.map_or(retire_at, |current: Tick| current.max(retire_at)));
        }
        for flame in flames {
            let Some(retire_at) = tick
                .0
                .checked_add(u64::from(flame.remaining_ticks))
                .map(Tick)
            else {
                return false;
            };
            latest = Some(latest.map_or(retire_at, |current: Tick| current.max(retire_at)));
        }
        return latest.is_some_and(|latest| latest <= continuation.retire_at);
    }
    if let Some(expected) = continuation.expected_detonation {
        let present = bombs.iter().any(|bomb| anchor_identity(continuation, bomb));
        return if tick < expected {
            bombs
                .iter()
                .any(|bomb| anchor_matches(continuation, bomb, tick))
        } else {
            !present
        };
    }
    if bombs.is_empty() {
        return !flames.is_empty();
    }
    bombs.iter().any(|bomb| {
        bomb.owner == continuation.owner
            && bomb.placed_at == continuation.placed_at
            && bomb.cell == continuation.bomb_cell
            && bomb.range == continuation.bomb_range
    })
}

fn anchor_matches(
    continuation: EscapeContinuation,
    bomb: &crate::cpu::ObservedBomb,
    tick: crate::game::Tick,
) -> bool {
    continuation.observed_bomb.is_none_or(|id| id == bomb.id)
        && bomb.owner == continuation.owner
        && bomb.placed_at == continuation.placed_at
        && bomb.cell == continuation.bomb_cell
        && bomb.range == continuation.bomb_range
        && bomb.blast == BlastKind::Standard
        && canonical_timer(bomb, tick)
}

fn anchor_identity(continuation: EscapeContinuation, bomb: &crate::cpu::ObservedBomb) -> bool {
    continuation.observed_bomb == Some(bomb.id)
        || (bomb.owner == continuation.owner
            && bomb.placed_at == continuation.placed_at
            && bomb.cell == continuation.bomb_cell)
}

fn canonical_timer(bomb: &crate::cpu::ObservedBomb, tick: crate::game::Tick) -> bool {
    let ObservedBombTrigger::Timed {
        remaining_ticks,
        paused: false,
    } = bomb.trigger
    else {
        return false;
    };
    bomb.placed_at.0.checked_add(180) == tick.0.checked_add(u64::from(remaining_ticks))
}
