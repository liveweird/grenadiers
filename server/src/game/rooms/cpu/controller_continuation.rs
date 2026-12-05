use grenadiers_core::cpu::routing::CONTINUATION_RENEWAL_ALLOWANCE;
use grenadiers_core::cpu::survival::{
    ContinuationCommand, ContinuationPublication, ContinuationStatus, PreparedRenewal,
    continuation_recovery_memory,
};
use grenadiers_core::cpu::{MovementIntent, Observation, WorkBudget};
use grenadiers_core::game::Tick;

use super::CpuController;
use super::continuation_types::{ContinuationAuthority, PreparedAdmission};

#[path = "controller_continuation_prepare.rs"]
mod prepare;
pub(in crate::game::rooms) enum ContinuationService {
    Idle,
    Controlled,
    Submit(ContinuationSubmission),
    Invalidated,
    Completed,
}

pub(in crate::game::rooms) struct ContinuationSubmission {
    command: ContinuationCommand,
    kind: SubmissionKind,
}

enum SubmissionKind {
    Admission(PreparedAdmission),
    Renewal(PreparedRenewal),
    Command,
}

impl ContinuationSubmission {
    pub(in crate::game::rooms) const fn movement(&self) -> MovementIntent {
        self.command.movement()
    }

    pub(in crate::game::rooms) const fn admission_tick(&self) -> Tick {
        self.command.admission_tick()
    }
}

impl CpuController {
    pub(in crate::game::rooms) fn observe_continuation_publication(
        &mut self,
        sequence: u64,
        observation: Option<&Observation>,
    ) -> bool {
        self.publication_sequence = Some(sequence);
        let pending_valid = self
            .pending
            .as_mut()
            .and_then(|pending| pending.continuation.as_mut())
            .is_none_or(|clock| clock.observe(sequence, observation));
        if !pending_valid {
            self.cancel();
            return false;
        }
        if self.prepared_continuation.is_some() {
            self.invalidate_continuation();
            return false;
        }
        let Some(authority) = self.continuation.as_mut() else {
            return true;
        };
        let Some(current) = observation else {
            self.invalidate_continuation();
            return false;
        };
        let Ok(publication) = ContinuationPublication::new(
            authority.decision,
            authority.key,
            sequence,
            current.parts().tick,
        ) else {
            self.invalidate_continuation();
            return false;
        };
        let mut work = WorkBudget::new(CONTINUATION_RENEWAL_ALLOWANCE);
        if authority
            .committed
            .complete_at_publication(current, publication)
        {
            return true;
        }
        match authority
            .committed
            .prepare_grant(current, publication, &mut work)
        {
            Ok(prepared) => {
                #[cfg(all(test, feature = "cpu-experiments"))]
                let diagnostic = self.controller_diagnostics.begin();
                #[cfg(test)]
                {
                    self.continuation_trace.maximum_renewal_work = self
                        .continuation_trace
                        .maximum_renewal_work
                        .max(work.spent());
                }
                #[cfg(all(test, feature = "cpu-experiments"))]
                self.controller_diagnostics.finish(diagnostic);
                authority.renewal = Some(prepared);
                true
            }
            Err(_) => {
                self.invalidate_continuation();
                false
            }
        }
    }

    pub(in crate::game::rooms) fn service_continuation(
        &mut self,
        current_tick: Tick,
        command_epoch: u64,
    ) -> ContinuationService {
        if std::mem::take(&mut self.continuation_fence_required) {
            return ContinuationService::Invalidated;
        }
        if self.prepared_continuation.is_none() && self.continuation.is_none() {
            self.prepare_worker_continuation(current_tick, command_epoch);
        }
        if let Some(mut prepared) = self.prepared_continuation.take() {
            let Ok(command) = prepared.prepared.command() else {
                self.invalidate_continuation();
                return ContinuationService::Invalidated;
            };
            return ContinuationService::Submit(ContinuationSubmission {
                command,
                kind: SubmissionKind::Admission(prepared),
            });
        }
        let Some(authority) = self.continuation.as_mut() else {
            return if self
                .pending
                .as_ref()
                .is_some_and(|pending| pending.continuation.is_some())
            {
                ContinuationService::Controlled
            } else {
                ContinuationService::Idle
            };
        };
        if let Some(mut renewal) = authority.renewal.take() {
            let Ok(command) = renewal.command() else {
                self.invalidate_continuation();
                return ContinuationService::Invalidated;
            };
            return ContinuationService::Submit(ContinuationSubmission {
                command,
                kind: SubmissionKind::Renewal(renewal),
            });
        }
        match authority
            .committed
            .poll_command(current_tick, command_epoch)
        {
            ContinuationStatus::Submit(command) => {
                ContinuationService::Submit(ContinuationSubmission {
                    command,
                    kind: SubmissionKind::Command,
                })
            }
            ContinuationStatus::Continue | ContinuationStatus::Wait => {
                ContinuationService::Controlled
            }
            ContinuationStatus::RenewalRequired => {
                self.invalidate_continuation();
                self.continuation_fence_required = false;
                ContinuationService::Invalidated
            }
            ContinuationStatus::Completed => {
                #[cfg(all(test, feature = "cpu-experiments"))]
                let diagnostic = self.controller_diagnostics.begin();
                #[cfg(test)]
                {
                    self.continuation_trace
                        .completion_tick
                        .get_or_insert(current_tick);
                }
                #[cfg(all(test, feature = "cpu-experiments"))]
                self.controller_diagnostics.finish(diagnostic);
                self.continuation = None;
                ContinuationService::Completed
            }
            ContinuationStatus::Invalidated => {
                self.invalidate_continuation();
                self.continuation_fence_required = false;
                ContinuationService::Invalidated
            }
        }
    }

    pub(in crate::game::rooms) fn commit_continuation(
        &mut self,
        submission: ContinuationSubmission,
    ) -> bool {
        #[cfg(all(test, feature = "cpu-experiments"))]
        let diagnostic = self.controller_diagnostics.begin();
        #[cfg(test)]
        let movement = submission.command.movement();
        #[cfg(test)]
        let command_tick = submission.command.admission_tick();
        #[cfg(all(test, feature = "cpu-experiments"))]
        self.controller_diagnostics.finish(diagnostic);
        match submission.kind {
            SubmissionKind::Admission(prepared) => {
                #[cfg(test)]
                let admission_tick = submission.command.admission_tick();
                let Ok(committed) = prepared.prepared.commit(submission.command) else {
                    self.invalidate_continuation();
                    return false;
                };
                let Some(memory) = self.memory.as_ref() else {
                    return false;
                };
                self.memory = Some(continuation_recovery_memory(memory));
                self.clear_escape_origin();
                self.committed_pulse = None;
                #[cfg(all(test, feature = "cpu-experiments"))]
                let diagnostic = self.controller_diagnostics.begin();
                #[cfg(all(test, feature = "cpu-experiments"))]
                {
                    self.pulse_terminal_stop_authority = None;
                }
                #[cfg(all(test, feature = "cpu-experiments"))]
                self.controller_diagnostics.finish(diagnostic);
                self.committed_route = None;
                self.committed_contact = None;
                self.committed_route_epoch = None;
                self.continuation = Some(ContinuationAuthority {
                    committed,
                    decision: prepared.decision,
                    key: prepared.key,
                    renewal: None,
                });
                #[cfg(all(test, feature = "cpu-experiments"))]
                let diagnostic = self.controller_diagnostics.begin();
                #[cfg(test)]
                {
                    self.continuation_trace.admission_tick = Some(admission_tick);
                    self.trace_first_movement(movement, command_tick);
                }
                #[cfg(all(test, feature = "cpu-experiments"))]
                self.controller_diagnostics.finish(diagnostic);
                true
            }
            SubmissionKind::Renewal(prepared) => {
                let committed = self.continuation.as_mut().is_some_and(|authority| {
                    authority
                        .committed
                        .commit_grant(prepared, submission.command)
                });
                #[cfg(all(test, feature = "cpu-experiments"))]
                let diagnostic = self.controller_diagnostics.begin();
                #[cfg(test)]
                if committed {
                    self.continuation_trace.renewal_commits += 1;
                    self.trace_first_movement(movement, command_tick);
                }
                #[cfg(all(test, feature = "cpu-experiments"))]
                self.controller_diagnostics.finish(diagnostic);
                committed
            }
            SubmissionKind::Command => {
                let committed = self.continuation.as_mut().is_some_and(|authority| {
                    authority.committed.commit_command(submission.command)
                });
                #[cfg(all(test, feature = "cpu-experiments"))]
                let diagnostic = self.controller_diagnostics.begin();
                #[cfg(test)]
                if committed {
                    self.continuation_trace.command_commits += 1;
                    self.trace_first_movement(movement, command_tick);
                }
                #[cfg(all(test, feature = "cpu-experiments"))]
                self.controller_diagnostics.finish(diagnostic);
                committed
            }
        }
    }

    #[cfg(test)]
    fn trace_first_movement(&mut self, movement: MovementIntent, tick: Tick) {
        if matches!(movement, MovementIntent::Direction(_))
            && self
                .continuation_trace
                .first_movement_command_tick
                .is_none()
        {
            self.continuation_trace.first_movement_command_tick = Some(tick);
        }
    }

    pub(in crate::game::rooms) fn invalidate_continuation(&mut self) {
        self.continuation_fence_required |=
            self.continuation.is_some() || self.prepared_continuation.is_some();
        if let Some(authority) = self.continuation.as_mut() {
            authority.committed.revoke();
        }
        self.continuation = None;
        self.prepared_continuation = None;
    }

    pub(in crate::game::rooms) fn finish_continuation_fence(&mut self) {
        self.invalidate_continuation();
        self.continuation_fence_required = false;
    }
}
