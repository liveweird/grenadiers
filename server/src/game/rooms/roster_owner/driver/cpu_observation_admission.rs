use grenadiers_core::{cpu::policy::ControlPlan, game::Tick};

use super::{Driver, fatal, movement};
use crate::game::rooms::roster_runtime::{RosterAction, RosterRuntimeError};

impl Driver {
    pub(super) fn apply_escape(
        &mut self,
        index: usize,
        plan: ControlPlan,
    ) -> Result<(), RosterRuntimeError> {
        let seat = self.cpus[index].seat();
        let tick = self.runtime.lifecycle().tick();
        let direction = movement(plan.intent.movement);
        #[cfg(all(test, feature = "cpu-experiments"))]
        let native_started = self.authentic_cost.begin_native_admission(seat);
        let submitted = self.submit_cpu_output(
            seat,
            self.runtime.lifecycle().round_attempt(),
            RosterAction::Movement(direction),
        );
        #[cfg(all(test, feature = "cpu-experiments"))]
        self.authentic_cost
            .finish_native_admission(seat, native_started);
        match submitted {
            Ok(_) => {}
            Err(error) if fatal(error) => return Err(error),
            Err(_) => return Ok(()),
        }
        self.cpu_stationary[seat.index()] = direction.is_none();
        self.cpu_stop_at[seat.index()] = direction
            .is_some()
            .then(|| tick.0.checked_add(u64::from(plan.hold_ticks)).map(Tick))
            .flatten();
        if direction.is_some() {
            self.cpus[index].on_movement_admitted();
        } else {
            self.cpus[index].on_stop_admitted(tick);
        }
        self.cpus[index].commit_escape(plan);
        Ok(())
    }

    #[cfg(all(test, feature = "cpu-experiments"))]
    pub(in crate::game::rooms::roster_owner) fn apply_escape_for_observation_cost_test(
        &mut self,
        index: usize,
        plan: ControlPlan,
    ) -> Result<(), RosterRuntimeError> {
        self.apply_escape(index, plan)
    }
}
