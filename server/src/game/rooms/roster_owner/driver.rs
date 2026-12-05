#[cfg(all(test, feature = "cpu-experiments"))]
pub(in crate::game::rooms::roster_owner) mod authentic_cost;
mod cpu;
mod cpu_output;
#[path = "driver/cpu_service_scope.rs"]
mod cpu_service_scope;
#[path = "driver/lifecycle.rs"]
mod lifecycle;
#[cfg(all(test, feature = "cpu-experiments"))]
pub(super) mod wait_witness;
pub(super) use cpu_output::fatal;

#[cfg(all(test, feature = "cpu-experiments"))]
#[path = "driver/experiment_tests.rs"]
mod experiment_tests;

use std::sync::Arc;

use grenadiers_core::{
    game::SeatId,
    protocol::RoomId,
    room::{DepartureReason, MatchPhase},
};
use tokio::{
    sync::{oneshot, watch},
    time::Instant,
};

use super::super::{
    RandomFill,
    cpu::CpuController,
    roster_runtime::{RosterAction, RosterNotice, RosterRuntime, RosterRuntimeError},
    types::{BindingKey, RoomError},
};
use super::types::{
    OwnerCommand, PendingDeparture, RosterOwnerNotice, SeatSlot, map_runtime_error,
};

pub(super) struct Driver {
    pub(super) runtime: RosterRuntime,
    pub(super) room_id: RoomId,
    pub(super) notices: watch::Sender<RosterOwnerNotice>,
    pub(super) last: RosterNotice,
    pub(super) seats: [Option<SeatSlot>; 4],
    pub(super) retired_credentials: Vec<super::super::resume::ResumeCredential>,
    pub(super) terminal_at: Option<Instant>,
    pub(super) lobby_deadline: Option<Instant>,
    pub(super) random_fill: Arc<RandomFill>,
    pub(super) cpus: Vec<CpuController>,
    pub(super) cpu_stop_at: [Option<grenadiers_core::game::Tick>; 4],
    pub(super) cpu_stationary: [bool; 4],
    pub(super) next_cpu: usize,
    pub(super) publication_sequence: Option<u64>,
    #[cfg(all(test, feature = "cpu-experiments"))]
    experiment_output: cpu_output::ExperimentOutput,
    #[cfg(all(test, feature = "cpu-experiments"))]
    wait_recorder: wait_witness::WaitRecorder,
    #[cfg(all(test, feature = "cpu-experiments"))]
    pub(super) authentic_cost: authentic_cost::AuthenticCost,
    #[cfg(test)]
    pub(super) continuation_rejections: [bool; 2],
}

impl Driver {
    pub(super) fn new(
        runtime: RosterRuntime,
        initial: RosterNotice,
        notices: watch::Sender<RosterOwnerNotice>,
        lobby_deadline: Instant,
        random_fill: Arc<RandomFill>,
        cpus: Vec<CpuController>,
    ) -> Self {
        let room_id = runtime.identity().id.clone();
        Self {
            room_id,
            runtime,
            notices,
            last: initial,
            seats: [None, None, None, None],
            retired_credentials: Vec::new(),
            terminal_at: None,
            lobby_deadline: Some(lobby_deadline),
            random_fill,
            cpus,
            cpu_stop_at: [None; 4],
            cpu_stationary: [true; 4],
            next_cpu: 0,
            publication_sequence: Some(0),
            #[cfg(all(test, feature = "cpu-experiments"))]
            experiment_output: cpu_output::ExperimentOutput::new(),
            #[cfg(all(test, feature = "cpu-experiments"))]
            wait_recorder: wait_witness::WaitRecorder::new(),
            #[cfg(all(test, feature = "cpu-experiments"))]
            authentic_cost: authentic_cost::AuthenticCost::new(),
            #[cfg(test)]
            continuation_rejections: [false; 2],
        }
    }

    pub(super) fn command(
        &mut self,
        command: OwnerCommand,
        now: Instant,
    ) -> Result<(), RosterRuntimeError> {
        match command {
            OwnerCommand::Join {
                creator,
                binding,
                sequence,
                reply,
            } => self.join(creator, binding, sequence, reply),
            OwnerCommand::Resume {
                binding,
                sequence,
                room_id,
                token,
                reply,
            } => self.resume(binding, sequence, &room_id, &token, reply),
            OwnerCommand::Action {
                binding,
                room_id,
                round_id,
                action,
                reply,
            } => {
                let result = self.action(binding, &room_id, round_id, action, now);
                let fatal_error = result.err().filter(|error| cpu_output::fatal(*error));
                let _ = reply.send(result.map_err(map_runtime_error));
                fatal_error.map_or(Ok(()), Err)
            }
            OwnerCommand::LairSettings {
                binding,
                room_id,
                round_id,
                action,
                reply,
            } => {
                let result = self.lair_settings(binding, &room_id, round_id, action, now);
                let fatal_error = result.err().filter(|error| cpu_output::fatal(*error));
                let _ = reply.send(result.map_err(map_runtime_error));
                fatal_error.map_or(Ok(()), Err)
            }
            OwnerCommand::Leave {
                binding,
                room_id,
                round_id,
                reply,
            } => {
                self.leave(binding, &room_id, round_id, reply);
                Ok(())
            }
        }
    }

    fn action(
        &mut self,
        binding: BindingKey,
        room_id: &RoomId,
        round_id: u64,
        action: RosterAction,
        now: Instant,
    ) -> Result<(), RosterRuntimeError> {
        let seat = self
            .validate(binding, room_id, round_id)
            .map_err(|_| RosterRuntimeError::StaleEpoch)?;
        if matches!(action, RosterAction::Rematch(_)) && self.has_pending() {
            return Err(RosterRuntimeError::StaleEpoch);
        }
        let was_terminal = matches!(
            self.runtime.lifecycle().phase(),
            MatchPhase::MatchResult { .. }
        );
        if let Some(notice) = self.runtime.action(seat, round_id, action)? {
            self.publish(notice);
        }
        if was_terminal && self.runtime.lifecycle().phase() == MatchPhase::Waiting {
            self.terminal_at = None;
            self.lobby_deadline = Some(now + super::runner::LOBBY_LIFETIME);
        }
        self.observe_phase(now);
        Ok(())
    }

    fn lair_settings(
        &mut self,
        binding: BindingKey,
        room_id: &RoomId,
        round_id: u64,
        action: super::super::live_registry::LairSettingsAction,
        now: Instant,
    ) -> Result<(), RosterRuntimeError> {
        let seat = self
            .validate(binding, room_id, round_id)
            .map_err(|_| RosterRuntimeError::StaleEpoch)?;
        if let Some(notice) = self.runtime.update_spike_settings(
            seat,
            round_id,
            action.settings_revision,
            action.settings,
            action.cloud,
            action.tuning,
            action.spike_pits,
        )? {
            self.publish(notice);
        }
        self.observe_phase(now);
        Ok(())
    }

    fn leave(
        &mut self,
        binding: BindingKey,
        room_id: &RoomId,
        round_id: u64,
        reply: oneshot::Sender<Result<(), RoomError>>,
    ) {
        let Ok(seat) = self.validate(binding, room_id, round_id) else {
            let _ = reply.send(Err(RoomError::StaleRoom));
            return;
        };
        self.fence_seat_inputs(seat);
        self.seats[seat.index()]
            .as_mut()
            .unwrap()
            .live
            .as_mut()
            .unwrap()
            .pending = Some(PendingDeparture {
            binding,
            reason: DepartureReason::Explicit,
            reply: Some(reply),
        });
    }

    fn validate(
        &self,
        binding: BindingKey,
        room_id: &RoomId,
        round_id: u64,
    ) -> Result<SeatId, RoomError> {
        if room_id != &self.room_id || round_id != self.runtime.lifecycle().round_attempt() {
            return Err(RoomError::StaleRoom);
        }
        self.seats
            .iter()
            .enumerate()
            .find_map(|(index, slot)| {
                slot.as_ref()?
                    .live
                    .as_ref()
                    .filter(|live| live.pending.is_none() && live.fence.matches(binding))
                    .map(|_| SeatId::ALL[index])
            })
            .ok_or(RoomError::StaleRoom)
    }
}
