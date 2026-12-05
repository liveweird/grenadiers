use grenadiers_core::cpu::Observation;
use grenadiers_core::cpu::survival::PulseStatus;
use grenadiers_core::game::Tick;

use super::CpuController;

impl CpuController {
    pub(in crate::game::rooms) fn validate_pulse(
        &mut self,
        observation: &Observation,
        current_tick: Tick,
    ) -> Option<PulseStatus> {
        let status = self
            .committed_pulse
            .as_ref()?
            .validate(observation, current_tick);
        #[cfg(all(test, feature = "cpu-experiments"))]
        let diagnostic = self.observation_diagnostics.begin();
        #[cfg(all(test, feature = "cpu-experiments"))]
        {
            self.pulse_terminal_stop_authority = match status {
                PulseStatus::Wait => self
                    .committed_pulse
                    .as_ref()
                    .and_then(|pulse| pulse.terminal_stop_authority(current_tick)),
                PulseStatus::Invalidated => None,
                PulseStatus::Continue | PulseStatus::Completed => {
                    self.pulse_terminal_stop_authority
                }
            };
        }
        #[cfg(all(test, feature = "cpu-experiments"))]
        self.observation_diagnostics.finish(diagnostic);
        if matches!(status, PulseStatus::Completed | PulseStatus::Invalidated) {
            self.committed_pulse = None;
            self.committed_contact = None;
        }
        if status == PulseStatus::Invalidated {
            self.cancel();
            self.memory = Some(
                self.memory
                    .expect("world memory initialized")
                    .without_execution_authority(),
            );
        }
        self.easy68_pulse_status(status);
        Some(status)
    }
}
