use grenadiers_core::{
    game::SeatId,
    room::{DepartureReason, InterruptReason, MatchPhase, RosterParticipant},
};
use tokio::time::Instant;

use super::Driver;
use crate::game::rooms::{
    ClosingReason,
    roster_owner::{RosterOwnerNotice, types::PendingDeparture},
    roster_runtime::{RosterNotice, RosterRuntimeError},
    types::RoomError,
};

impl Driver {
    pub(in crate::game::rooms::roster_owner) fn fence_seat_inputs(&mut self, seat: SeatId) {
        self.runtime.stop_seat_inputs(seat);
        #[cfg(all(test, feature = "cpu-experiments"))]
        self.clear_movement_receipt_for_fence(seat);
    }

    pub(in crate::game::rooms::roster_owner) fn inspect_departures(&mut self) {
        for index in 0..self.seats.len() {
            let departure = self.seats[index]
                .as_mut()
                .and_then(|slot| slot.live.as_mut())
                .filter(|live| live.pending.is_none())
                .and_then(|live| {
                    live.departure
                        .try_recv()
                        .ok()
                        .map(|reason| (live.fence.current(), reason))
                });
            let Some((binding, reason)) = departure else {
                continue;
            };
            self.fence_seat_inputs(SeatId::ALL[index]);
            self.seats[index]
                .as_mut()
                .and_then(|slot| slot.live.as_mut())
                .expect("departure retained live seat")
                .pending = Some(PendingDeparture {
                binding,
                reason,
                reply: None,
            });
        }
    }

    fn pending_reasons(&self) -> [Option<DepartureReason>; 4] {
        self.seats.each_ref().map(|slot| {
            slot.as_ref()?
                .live
                .as_ref()?
                .pending
                .as_ref()
                .map(|pending| pending.reason)
        })
    }

    fn finish_pending(&mut self) {
        for slot in &mut self.seats {
            let Some(()) = slot
                .as_ref()
                .and_then(|slot| slot.live.as_ref())
                .and_then(|live| live.pending.as_ref())
                .map(|_| ())
            else {
                continue;
            };
            let mut live = slot.as_mut().unwrap().live.take().unwrap();
            let mut pending = live.pending.take().unwrap();
            debug_assert_eq!(pending.binding, live.fence.current());
            if let Some(reply) = pending.reply.take() {
                let _ = reply.send(Ok(()));
            }
        }
    }

    pub(in crate::game::rooms::roster_owner) fn tick(
        &mut self,
        now: Instant,
    ) -> Result<(), RosterRuntimeError> {
        self.service_cpu()?;
        if let Some(notice) = self.runtime.settle_boundary(self.pending_reasons())? {
            self.publish(notice);
        }
        self.finish_pending();
        self.retire_released_credentials();
        self.drop_expired_credentials();
        self.observe_phase(now);
        Ok(())
    }

    pub(in crate::game::rooms::roster_owner) fn interrupt_and_commit(
        &mut self,
        reason: InterruptReason,
        now: Instant,
    ) -> Result<bool, RosterRuntimeError> {
        let published = if self.has_pending() {
            let notice = self
                .runtime
                .interrupt_and_depart(reason, self.pending_reasons())?;
            self.publish(notice);
            self.finish_pending();
            true
        } else if let Some(notice) = self.runtime.interrupt(reason)? {
            self.publish(notice);
            true
        } else {
            false
        };
        self.observe_phase(now);
        Ok(published)
    }

    pub(in crate::game::rooms::roster_owner) fn publish(&mut self, notice: RosterNotice) {
        self.publication_sequence = self
            .publication_sequence
            .and_then(|sequence| sequence.checked_add(1));
        self.observe_cpus(&notice);
        self.last = notice.clone();
        self.notices
            .send_replace(RosterOwnerNotice::Publication(notice));
    }

    pub(in crate::game::rooms::roster_owner) fn is_empty(&self) -> bool {
        self.runtime.retained_human_count() == 0
    }

    pub(in crate::game::rooms::roster_owner) fn has_pending(&self) -> bool {
        self.seats.iter().flatten().any(|slot| {
            slot.live
                .as_ref()
                .is_some_and(|live| live.pending.is_some())
        })
    }

    pub(in crate::game::rooms::roster_owner) fn closing(&mut self, reason: ClosingReason) {
        let last = self
            .runtime
            .current_notice()
            .unwrap_or_else(|_| self.last.clone());
        self.last = last.clone();
        self.notices
            .send_replace(RosterOwnerNotice::Closing { last, reason });
        self.reject_waiters(RoomError::RoomNotFound);
    }

    pub(in crate::game::rooms::roster_owner) fn fail(&mut self) {
        self.closing(ClosingReason::InternalFailure);
    }

    pub(in crate::game::rooms::roster_owner) fn settle_shutdown(&mut self, now: Instant) {
        let _ = self.interrupt_and_commit(InterruptReason::ServerStopped, now);
        self.closing(ClosingReason::ServerStopped);
    }

    pub(super) fn observe_phase(&mut self, now: Instant) {
        if self.runtime.lifecycle().actual_round_number() > 0 {
            self.lobby_deadline = None;
        }
        if matches!(
            self.runtime.lifecycle().phase(),
            MatchPhase::MatchResult { .. } | MatchPhase::Interrupted { .. }
        ) {
            self.terminal_at.get_or_insert(now);
        }
    }

    fn reject_waiters(&mut self, error: RoomError) {
        for slot in self.seats.iter_mut().flatten() {
            if let Some(pending) = slot.live.as_mut().and_then(|live| live.pending.take())
                && let Some(reply) = pending.reply
            {
                let _ = reply.send(Err(error));
            }
        }
    }

    fn drop_expired_credentials(&mut self) {
        for (index, slot) in self.seats.iter_mut().enumerate() {
            if self
                .runtime
                .lifecycle()
                .participant(SeatId::ALL[index])
                .ok()
                == Some(RosterParticipant::Departed)
                && let Some(slot) = slot
            {
                slot.live = None;
            }
        }
    }
}
