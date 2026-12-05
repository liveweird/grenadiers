use std::time::Instant;

use grenadiers_core::room::CpuProfile;

use super::{super::Driver, AuthenticCostSnapshot};
use crate::game::rooms::roster_runtime::RosterRuntimeError;

impl Driver {
    pub(in crate::game::rooms::roster_owner) fn enable_authentic_cost_for_experiment(
        &mut self,
    ) -> Result<(), RosterRuntimeError> {
        let mut active = [false; 4];
        for cpu in &self.cpus {
            let seat = cpu.seat();
            if !matches!(
                cpu.profile(),
                CpuProfile::HARD_V70 | CpuProfile::RECOVERY_V62_STANDARD
            ) || active[seat.index()]
            {
                self.authentic_cost.disable_without_snapshot();
                return Err(RosterRuntimeError::UnsupportedConfiguration);
            }
            active[seat.index()] = true;
        }
        if self.cpus.is_empty() {
            self.authentic_cost.disable_without_snapshot();
            return Err(RosterRuntimeError::UnsupportedConfiguration);
        }
        self.authentic_cost.enable(active);
        Ok(())
    }

    pub(in crate::game::rooms::roster_owner) fn take_authentic_cost_for_experiment(
        &mut self,
    ) -> Option<AuthenticCostSnapshot> {
        self.authentic_cost.take()
    }

    pub(in crate::game::rooms::roster_owner) fn snapshot_authentic_cost_for_experiment(
        &self,
    ) -> Option<AuthenticCostSnapshot> {
        self.authentic_cost.snapshot()
    }

    pub(in crate::game::rooms::roster_owner) fn disable_authentic_cost_for_experiment(
        &mut self,
    ) -> Option<AuthenticCostSnapshot> {
        let snapshot = self.authentic_cost.take();
        self.authentic_cost.disable_without_snapshot();
        snapshot
    }

    #[cfg(test)]
    pub(in crate::game::rooms::roster_owner) fn set_authentic_observation_clock_for_test(
        &mut self,
        clock: fn() -> Instant,
    ) {
        self.authentic_cost.set_observation_clock_for_test(clock);
    }
}
