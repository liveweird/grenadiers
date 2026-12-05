use std::sync::mpsc::TryRecvError;

use grenadiers_core::cpu::WorkBudget;
use grenadiers_core::cpu::routing::CONTINUATION_RENEWAL_ALLOWANCE;
use grenadiers_core::cpu::survival::{ContinuationPublication, PendingContinuation};
use grenadiers_core::game::Tick;

use super::super::super::worker::WorkerPlan;
use super::super::continuation_types::PreparedAdmission;
use super::super::{CpuController, Pending};

impl CpuController {
    pub(super) fn prepare_worker_continuation(&mut self, current_tick: Tick, command_epoch: u64) {
        let Some(pending) = self.pending.as_mut() else {
            return;
        };
        if pending.completed.is_none() {
            match pending.receiver.try_recv() {
                Ok(result) => pending.completed = Some(result),
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => {
                    self.cancel();
                    return;
                }
            }
        }
        if pending
            .completed
            .as_ref()
            .is_some_and(|result| matches!(result.outcome, WorkerPlan::Ordinary { .. }))
        {
            pending.continuation = None;
            return;
        }
        if pending.completed.is_none() {
            return;
        }
        let admission_tick = pending.decision.observation_tick.0.checked_add(6).map(Tick);
        if current_tick < admission_tick.unwrap_or(Tick(0)) {
            return;
        }
        let Some(pending) = self.pending.take() else {
            return;
        };
        if admission_tick != Some(current_tick)
            || pending.decision.command_epoch != command_epoch
            || pending
                .continuation
                .as_ref()
                .is_none_or(|clock| clock.revoked || clock.observed.len() != 2)
        {
            self.recover_cancelled_continuation();
            return;
        }
        self.prepare_admission(pending, command_epoch);
    }

    fn prepare_admission(&mut self, pending: Pending, command_epoch: u64) {
        let Some(result) = pending.completed else {
            return;
        };
        let WorkerPlan::Continuation(certificate) = result.outcome else {
            return;
        };
        if result
            .escape_origin
            .as_ref()
            .zip(self.escape_origin.as_ref())
            .is_none_or(|(candidate, current)| !candidate.same_origin(current))
        {
            self.recover_cancelled_continuation();
            return;
        }
        let Some(clock) = pending.continuation else {
            self.recover_cancelled_continuation();
            return;
        };
        let Some(key) = self.memory.as_ref().map(|memory| memory.key()) else {
            return;
        };
        let Ok(mut core_pending) =
            PendingContinuation::new(certificate, pending.decision, key, clock.basis_sequence)
        else {
            self.recover_cancelled_continuation();
            return;
        };
        let mut prepared = None;
        for (sequence, observation) in clock.observed {
            let mut work = WorkBudget::new(CONTINUATION_RENEWAL_ALLOWANCE);
            let Ok(publication) = ContinuationPublication::new(
                pending.decision,
                key,
                sequence,
                observation.parts().tick,
            ) else {
                self.recover_cancelled_continuation();
                return;
            };
            match core_pending.observe(&observation, publication, &mut work) {
                Ok(value) => prepared = value.or(prepared),
                Err(_) => {
                    self.recover_cancelled_continuation();
                    return;
                }
            }
        }
        let Some(prepared) = prepared else {
            self.recover_cancelled_continuation();
            return;
        };
        if !self.admit_continuation_decision(pending.decision, command_epoch) {
            self.recover_cancelled_continuation();
            return;
        }
        self.prepared_continuation = Some(PreparedAdmission {
            prepared,
            decision: pending.decision,
            key,
        });
    }

    fn recover_cancelled_continuation(&mut self) {
        self.prepared_continuation = None;
    }
}
