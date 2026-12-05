//! Inactive atomic executor for charged continuation grants.

use std::sync::Arc;

pub(super) use super::continuation_execution_types::{
    ContinuationCommand, ContinuationPublication, ContinuationStatus, EpisodeToken,
};
use crate::cpu::routing::{
    ContinuationCertificate, PreparedFrame, PreparedGrant, PreparedHold, RouteFailure,
};
use crate::cpu::{MovementIntent, Observation, WorkBudget};
use crate::game::Tick;

pub struct PreparedContinuation {
    token: Arc<EpisodeToken>,
    certificate: Box<ContinuationCertificate>,
    publication: ContinuationPublication,
    frame: Box<PreparedGrant>,
    command_issued: bool,
}

pub struct PreparedRenewal {
    token: Arc<EpisodeToken>,
    publication: ContinuationPublication,
    kind: PreparedRenewalKind,
    command_issued: bool,
}

enum PreparedRenewalKind {
    Grant(Box<PreparedGrant>),
    Hold(PreparedHold),
    Complete,
}

pub struct CommittedContinuation {
    certificate: Box<ContinuationCertificate>,
    token: Arc<EpisodeToken>,
    publication: ContinuationPublication,
    frame: Box<PreparedGrant>,
    next_input: usize,
    input_issued: bool,
    movement: MovementIntent,
    revoked: bool,
    completed: bool,
    pending: Option<ContinuationPublication>,
    hold_until: Option<Tick>,
}

pub(super) fn prepare_admission(
    certificate: Box<ContinuationCertificate>,
    current: &Observation,
    publication: ContinuationPublication,
    work: &mut WorkBudget,
) -> Result<PreparedContinuation, RouteFailure> {
    if publication.decision.world != current.parts().world
        || publication.decision.world != certificate.key().world
        || publication.key != certificate.key()
        || publication.decision.observation_tick != certificate.basis_tick()
        || publication.tick != current.parts().tick
        || current.parts().tick != certificate.admission_tick()
    {
        return Err(RouteFailure::IdentityMismatch);
    }
    let frame = super::continuation_compatibility::prepare_checked(&certificate, current, work)?;
    let PreparedFrame::Grant(frame) = frame else {
        return Err(RouteFailure::InvalidRequest);
    };
    Ok(PreparedContinuation {
        token: Arc::new(EpisodeToken),
        certificate,
        publication,
        frame,
        command_issued: false,
    })
}

impl PreparedContinuation {
    pub fn command(&mut self) -> Result<ContinuationCommand, RouteFailure> {
        if self.command_issued {
            return Err(RouteFailure::IdentityMismatch);
        }
        self.command_issued = true;
        Ok(command(&self.token, &self.frame, 0))
    }

    pub fn commit(
        self,
        accepted: ContinuationCommand,
    ) -> Result<CommittedContinuation, RouteFailure> {
        if !self.command_issued || !accepted.matches(&command(&self.token, &self.frame, 0)) {
            return Err(RouteFailure::IdentityMismatch);
        }
        Ok(CommittedContinuation {
            certificate: self.certificate,
            token: self.token,
            publication: self.publication,
            movement: accepted.movement,
            frame: self.frame,
            next_input: 1,
            input_issued: false,
            revoked: false,
            completed: false,
            pending: None,
            hold_until: None,
        })
    }
}

impl PreparedRenewal {
    pub fn command(&mut self) -> Result<ContinuationCommand, RouteFailure> {
        if self.command_issued {
            return Err(RouteFailure::IdentityMismatch);
        }
        self.command_issued = true;
        Ok(self.expected_command())
    }

    fn expected_command(&self) -> ContinuationCommand {
        match &self.kind {
            PreparedRenewalKind::Grant(frame) => command(&self.token, frame, 0),
            PreparedRenewalKind::Hold(frame) => ContinuationCommand {
                token: Arc::clone(&self.token),
                movement: MovementIntent::Stop,
                admission_tick: frame.publication(),
                input_index: 0,
            },
            PreparedRenewalKind::Complete => ContinuationCommand {
                token: Arc::clone(&self.token),
                movement: MovementIntent::Stop,
                admission_tick: self.publication.tick,
                input_index: 0,
            },
        }
    }

    const fn publication(&self) -> ContinuationPublication {
        self.publication
    }

    fn token(&self) -> &Arc<EpisodeToken> {
        &self.token
    }

    #[cfg(test)]
    pub(crate) fn movements_for_test(&self) -> Option<[MovementIntent; 3]> {
        match &self.kind {
            PreparedRenewalKind::Grant(frame) => Some(frame.movements()),
            PreparedRenewalKind::Hold(_) | PreparedRenewalKind::Complete => None,
        }
    }
}

impl CommittedContinuation {
    pub fn complete_at_publication(
        &mut self,
        current: &Observation,
        publication: ContinuationPublication,
    ) -> bool {
        let horizon = self.certificate.survive_until();
        let expected_sequence = self.publication.sequence.checked_add(1);
        if !self.revoked
            && !self.completed
            && self.pending.is_none()
            && self.hold_until == Some(horizon)
            && current.parts().tick == horizon
            && publication.tick == horizon
            && publication.decision == self.publication.decision
            && publication.key == self.publication.key
            && expected_sequence == Some(publication.sequence)
        {
            self.publication = publication;
            self.completed = true;
            true
        } else {
            false
        }
    }

    #[cfg(test)]
    pub(crate) fn fork_for_test(&self) -> Self {
        Self {
            certificate: self.certificate.clone(),
            token: Arc::clone(&self.token),
            publication: self.publication,
            frame: self.frame.clone(),
            next_input: self.next_input,
            input_issued: self.input_issued,
            movement: self.movement,
            revoked: self.revoked,
            completed: self.completed,
            pending: self.pending,
            hold_until: self.hold_until,
        }
    }

    #[cfg(test)]
    pub(crate) fn shorten_horizon_for_test(&mut self, survive_until: Tick) {
        self.certificate.set_survive_until_for_test(survive_until);
    }

    pub fn prepare_grant(
        &mut self,
        current: &Observation,
        publication: ContinuationPublication,
        work: &mut WorkBudget,
    ) -> Result<PreparedRenewal, RouteFailure> {
        let expected_tick = self.hold_until.unwrap_or(Tick(
            self.frame
                .publication()
                .0
                .checked_add(3)
                .ok_or(RouteFailure::InvalidRequest)?,
        ));
        let expected_sequence = self
            .publication
            .sequence
            .checked_add(1)
            .ok_or(RouteFailure::InvalidRequest)?;
        if self.revoked
            || self.completed
            || self.pending.is_some()
            || self.next_input != 3
            || current.parts().tick != expected_tick
            || publication.tick != expected_tick
            || publication.decision != self.publication.decision
            || publication.key != self.publication.key
            || publication.sequence != expected_sequence
        {
            self.revoked = true;
            return Err(RouteFailure::IdentityMismatch);
        }
        let frame = match super::continuation_compatibility::prepare_checked(
            &self.certificate,
            current,
            work,
        ) {
            Ok(frame) => frame,
            Err(failure) => {
                self.revoked = true;
                return Err(failure);
            }
        };
        self.pending = Some(publication);
        Ok(PreparedRenewal {
            token: Arc::clone(&self.token),
            publication,
            kind: match frame {
                PreparedFrame::Grant(frame) => PreparedRenewalKind::Grant(frame),
                PreparedFrame::Hold(frame) => PreparedRenewalKind::Hold(frame),
                PreparedFrame::Complete => PreparedRenewalKind::Complete,
            },
            command_issued: false,
        })
    }

    pub fn poll_command(&mut self, current_tick: Tick, command_epoch: u64) -> ContinuationStatus {
        if self.revoked || command_epoch != self.publication.decision.command_epoch {
            self.revoked = true;
            return ContinuationStatus::Invalidated;
        }
        if current_tick == self.certificate.survive_until()
            && self.hold_until == Some(current_tick)
            && self.pending.is_none()
        {
            self.completed = true;
            return ContinuationStatus::Completed;
        }
        if current_tick >= self.certificate.survive_until() {
            self.revoked = true;
            return ContinuationStatus::Invalidated;
        }
        if self.completed {
            return ContinuationStatus::Completed;
        }
        if self.next_input < 3 {
            let expected = command(&self.token, &self.frame, self.next_input);
            return match current_tick.cmp(&expected.admission_tick) {
                std::cmp::Ordering::Less => self.active_status(),
                std::cmp::Ordering::Equal if !self.input_issued => {
                    self.input_issued = true;
                    ContinuationStatus::Submit(expected)
                }
                std::cmp::Ordering::Equal => {
                    self.revoked = true;
                    ContinuationStatus::Invalidated
                }
                std::cmp::Ordering::Greater => {
                    self.revoked = true;
                    ContinuationStatus::Invalidated
                }
            };
        }
        let renewal_tick = self
            .hold_until
            .unwrap_or(Tick(self.frame.publication().0.saturating_add(3)));
        match current_tick.cmp(&renewal_tick) {
            std::cmp::Ordering::Less => self.active_status(),
            std::cmp::Ordering::Equal => ContinuationStatus::RenewalRequired,
            std::cmp::Ordering::Greater => {
                self.revoked = true;
                ContinuationStatus::Invalidated
            }
        }
    }

    pub fn commit_command(&mut self, accepted: ContinuationCommand) -> bool {
        if self.revoked || self.completed || self.next_input >= 3 || !self.input_issued {
            self.revoked = true;
            return false;
        }
        let expected = command(&self.token, &self.frame, self.next_input);
        if !accepted.matches(&expected) {
            self.revoked = true;
            return false;
        }
        self.next_input += 1;
        self.input_issued = false;
        self.movement = accepted.movement;
        true
    }

    pub fn commit_grant(
        &mut self,
        prepared: PreparedRenewal,
        accepted: ContinuationCommand,
    ) -> bool {
        let expected_publication = self.publication.sequence.checked_add(1);
        if self.revoked
            || self.completed
            || self.next_input != 3
            || self.pending != Some(prepared.publication())
            || expected_publication != Some(prepared.publication().sequence)
            || !Arc::ptr_eq(&self.token, prepared.token())
            || !prepared.command_issued
            || !accepted.matches(&prepared.expected_command())
        {
            self.revoked = true;
            return false;
        }
        self.publication = prepared.publication();
        self.pending = None;
        match prepared.kind {
            PreparedRenewalKind::Grant(frame) => {
                self.frame = frame;
                self.hold_until = None;
                self.next_input = 1;
                self.input_issued = false;
                self.movement = accepted.movement;
            }
            PreparedRenewalKind::Hold(frame) => {
                self.movement = MovementIntent::Stop;
                self.hold_until = Some(frame.renew_at());
                self.next_input = 3;
                self.input_issued = false;
            }
            PreparedRenewalKind::Complete => {
                self.movement = MovementIntent::Stop;
                self.completed = true;
            }
        }
        true
    }

    pub fn revoke(&mut self) {
        self.revoked = true;
        self.movement = MovementIntent::Stop;
    }

    fn active_status(&self) -> ContinuationStatus {
        match self.movement {
            MovementIntent::Stop => ContinuationStatus::Wait,
            MovementIntent::Direction(_) => ContinuationStatus::Continue,
        }
    }
}

#[cfg(feature = "cpu-experiments")]
#[path = "continuation_execution_wait.rs"]
mod finite_wait_authority;

fn command(token: &Arc<EpisodeToken>, frame: &PreparedGrant, index: usize) -> ContinuationCommand {
    ContinuationCommand {
        token: Arc::clone(token),
        movement: frame.movements()[index],
        admission_tick: Tick(frame.publication().0.saturating_add(index as u64)),
        input_index: index as u8,
    }
}
