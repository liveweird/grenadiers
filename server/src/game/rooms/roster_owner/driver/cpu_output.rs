use grenadiers_core::game::SeatId;

use super::Driver;
use crate::game::rooms::roster_runtime::{RosterAction, RosterNotice, RosterRuntimeError};

pub(in crate::game::rooms::roster_owner) const fn fatal(error: RosterRuntimeError) -> bool {
    matches!(
        error,
        RosterRuntimeError::CapacityReached
            | RosterRuntimeError::Publication
            | RosterRuntimeError::SeedUnavailable
    )
}

#[cfg(all(test, feature = "cpu-experiments"))]
pub(super) struct ExperimentOutput {
    enabled: bool,
    next_manual_action: [Option<u32>; 4],
    rejections: [u64; 4],
    fatal_service_output: [Option<RosterRuntimeError>; 4],
}

#[cfg(all(test, feature = "cpu-experiments"))]
impl ExperimentOutput {
    pub(super) const fn new() -> Self {
        Self {
            enabled: false,
            next_manual_action: [Some(1); 4],
            rejections: [0; 4],
            fatal_service_output: [None; 4],
        }
    }
}

impl Driver {
    pub(super) fn submit_cpu_service_output(
        &mut self,
        seat: SeatId,
        expected_epoch: u64,
        action: RosterAction,
    ) -> Result<Option<RosterNotice>, RosterRuntimeError> {
        #[cfg(all(test, feature = "cpu-experiments"))]
        let started = self.authentic_cost.begin_native_service(seat);
        #[cfg(all(test, feature = "cpu-experiments"))]
        if let Some(error) = self.experiment_output.fatal_service_output[seat.index()].take() {
            self.authentic_cost.finish_native_service(
                seat,
                super::authentic_cost::NativeServiceKind::Output,
                started,
            );
            return Err(error);
        }
        let result = self.submit_cpu_output(seat, expected_epoch, action);
        #[cfg(all(test, feature = "cpu-experiments"))]
        self.authentic_cost.finish_native_service(
            seat,
            super::authentic_cost::NativeServiceKind::Output,
            started,
        );
        result
    }

    pub(super) fn fence_cpu_service_inputs(&mut self, seat: SeatId) {
        #[cfg(all(test, feature = "cpu-experiments"))]
        let started = self.authentic_cost.begin_native_service(seat);
        self.fence_seat_inputs(seat);
        #[cfg(all(test, feature = "cpu-experiments"))]
        self.authentic_cost.finish_native_service(
            seat,
            super::authentic_cost::NativeServiceKind::InputFence,
            started,
        );
    }

    pub(super) fn next_cpu_service_manual_action(&mut self, seat: SeatId) -> Option<u32> {
        #[cfg(all(test, feature = "cpu-experiments"))]
        let started = self.authentic_cost.begin_native_service(seat);
        let result = self.next_cpu_manual_action(seat);
        #[cfg(all(test, feature = "cpu-experiments"))]
        self.authentic_cost.finish_native_service(
            seat,
            super::authentic_cost::NativeServiceKind::ManualId,
            started,
        );
        result
    }

    #[cfg(all(test, feature = "cpu-experiments"))]
    pub(in crate::game::rooms::roster_owner) fn enable_human_cpu_output_for_experiment(
        &mut self,
    ) -> Result<(), RosterRuntimeError> {
        if self.cpus.is_empty()
            || self.runtime.lifecycle().settings().enabled_items()
                != grenadiers_core::game::EnabledItems::EMPTY
            || self.cpus.iter().enumerate().any(|(index, cpu)| {
                self.runtime.identity().configuration.controller(cpu.seat())
                    != Some(grenadiers_core::room::SeatControl::Human)
                    || self.cpus[..index]
                        .iter()
                        .any(|other| other.seat() == cpu.seat())
            })
        {
            return Err(RosterRuntimeError::UnsupportedConfiguration);
        }
        self.experiment_output.enabled = true;
        Ok(())
    }

    #[cfg(all(test, feature = "cpu-experiments"))]
    pub(in crate::game::rooms::roster_owner) const fn human_cpu_output_rejections_for_experiment(
        &self,
    ) -> [u64; 4] {
        self.experiment_output.rejections
    }

    /// Test-only boundary plumbing for fatal short-circuit coverage.
    #[cfg(all(test, feature = "cpu-experiments"))]
    pub(in crate::game::rooms::roster_owner) fn inject_fatal_cpu_service_output_for_test(
        &mut self,
        seat: SeatId,
        error: RosterRuntimeError,
    ) {
        debug_assert!(fatal(error));
        self.experiment_output.fatal_service_output[seat.index()] = Some(error);
    }

    pub(super) fn submit_cpu_output(
        &mut self,
        seat: SeatId,
        expected_epoch: u64,
        action: RosterAction,
    ) -> Result<Option<RosterNotice>, RosterRuntimeError> {
        #[cfg(all(test, feature = "cpu-experiments"))]
        let accepted_movement = match action {
            RosterAction::Movement(Some(direction)) => {
                Some(grenadiers_core::cpu::MovementIntent::Direction(direction))
            }
            RosterAction::Movement(None) => Some(grenadiers_core::cpu::MovementIntent::Stop),
            _ => None,
        };
        #[cfg(all(test, feature = "cpu-experiments"))]
        if self.experiment_output.enabled {
            let result = self.runtime.action(seat, expected_epoch, action);
            if result.is_err() {
                self.experiment_output.rejections[seat.index()] =
                    self.experiment_output.rejections[seat.index()].saturating_add(1);
            }
            if result.is_ok()
                && let Some(movement) = accepted_movement
            {
                let _ = self.register_accepted_movement_for_experiment(seat, movement);
            }
            return result;
        }
        let result = self.runtime.submit_cpu_intent(seat, expected_epoch, action);
        #[cfg(all(test, feature = "cpu-experiments"))]
        if result.is_ok()
            && let Some(movement) = accepted_movement
        {
            let _ = self.register_accepted_movement_for_experiment(seat, movement);
        }
        result
    }

    pub(super) fn next_cpu_manual_action(&mut self, seat: SeatId) -> Option<u32> {
        #[cfg(all(test, feature = "cpu-experiments"))]
        if self.experiment_output.enabled {
            let id = self.experiment_output.next_manual_action[seat.index()]?;
            self.experiment_output.next_manual_action[seat.index()] = id
                .checked_add(1)
                .filter(|next| grenadiers_core::protocol::Counter::new(*next).is_ok());
            return Some(id);
        }
        self.runtime.next_cpu_manual_action(seat)
    }
}
