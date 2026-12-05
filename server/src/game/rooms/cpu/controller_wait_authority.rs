use grenadiers_core::cpu::{WorldId, survival::FiniteStopAuthority};

use super::CpuController;

impl CpuController {
    pub(in crate::game::rooms) const fn current_world_for_experiment(&self) -> Option<WorldId> {
        self.world
    }

    pub(in crate::game::rooms) fn route_stop_authority_for_experiment(
        &self,
        command_epoch: u64,
    ) -> Option<FiniteStopAuthority> {
        (self.committed_route_epoch == Some(command_epoch))
            .then(|| self.committed_route.as_ref()?.finite_stop_authority())
            .flatten()
    }

    pub(in crate::game::rooms) fn continuation_stop_authority_for_experiment(
        &self,
        command_epoch: u64,
    ) -> Option<FiniteStopAuthority> {
        let authority = self.continuation.as_ref()?;
        (authority.decision.command_epoch == command_epoch)
            .then(|| authority.committed.finite_stop_authority())
            .flatten()
    }

    pub(in crate::game::rooms) const fn pulse_terminal_stop_authority_for_experiment(
        &self,
    ) -> Option<FiniteStopAuthority> {
        self.pulse_terminal_stop_authority
    }
}
