use grenadiers_core::room::MatchPhase;

use super::Driver;
use crate::game::rooms::roster_runtime::RosterRuntimeError;

impl Driver {
    pub(in crate::game::rooms::roster_owner) fn service_cpu(
        &mut self,
    ) -> Result<(), RosterRuntimeError> {
        if self.cpus.is_empty() {
            return Ok(());
        }
        if self.runtime.lifecycle().phase() != MatchPhase::Running {
            #[cfg(all(test, feature = "cpu-experiments"))]
            self.fence_wait_witnesses_for_experiment();
            for index in 0..self.cpus.len() {
                self.measure_cpu_service(index, |driver| {
                    driver.cpus[index].cancel();
                    Ok(())
                })?;
            }
            self.cpu_stop_at = [None; 4];
            self.cpu_stationary = [true; 4];
            return Ok(());
        }
        let count = self.cpus.len();
        let first = self.next_cpu % count;
        self.next_cpu = (first + 1) % count;
        for offset in 0..count {
            let index = (first + offset) % count;
            self.measure_cpu_service(index, |driver| driver.service_running_cpu(index))?;
        }
        Ok(())
    }

    fn service_running_cpu(&mut self, index: usize) -> Result<(), RosterRuntimeError> {
        if self.apply_teleporter(index)? || self.apply_continuation(index)? {
            return Ok(());
        }
        self.apply_route(index)?;
        self.apply_stop(index)?;
        let tick = self.runtime.lifecycle().tick();
        let epoch = self.runtime.lifecycle().round_attempt();
        if let Some(plan) = self.cpus[index].poll(tick, epoch) {
            self.apply_plan(index, plan)?;
        }
        Ok(())
    }

    fn measure_cpu_service(
        &mut self,
        index: usize,
        service: impl FnOnce(&mut Self) -> Result<(), RosterRuntimeError>,
    ) -> Result<(), RosterRuntimeError> {
        #[cfg(all(test, feature = "cpu-experiments"))]
        {
            let seat = self.cpus[index].seat();
            let active = self.authentic_cost.begin_service(seat);
            let clock = self.authentic_cost.observation_clock();
            self.cpus[index].begin_controller_diagnostics(active, clock);
            let result = service(self);
            let diagnostics = self.cpus[index].take_controller_diagnostics();
            self.authentic_cost.finish_service(
                super::authentic_cost::ServiceDiagnosticExclusions {
                    nanos: diagnostics.nanos,
                    exclusions: diagnostics.exclusions,
                },
            );
            result
        }
        #[cfg(not(all(test, feature = "cpu-experiments")))]
        {
            let _ = index;
            service(self)
        }
    }
}
