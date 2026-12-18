use grenadiers_core::cpu::Observation;
use grenadiers_core::cpu::survival::PulseStatus;
use grenadiers_core::game::Tick;

use super::CpuController;

impl CpuController {
    pub(super) fn retains_terminal_graph_guidance(
        &self,
        observation: &Observation,
        current_tick: Tick,
    ) -> bool {
        matches!(
            self.profile,
            grenadiers_core::room::CpuProfile::HARD_V73
                | grenadiers_core::room::CpuProfile::HARD_V74
                | grenadiers_core::room::CpuProfile::HARD_V75
        ) && self.committed_pulse.as_ref().is_some_and(|pulse| {
            pulse.terminal_graph_guidance_matches(observation, current_tick, self.settled_stop_tick)
        })
    }

    pub(in crate::game::rooms) fn validate_pulse(
        &mut self,
        observation: &Observation,
        current_tick: Tick,
    ) -> Option<PulseStatus> {
        let status = self
            .committed_pulse
            .as_ref()?
            .validate(observation, current_tick);
        let retain_graph_guidance = status == PulseStatus::Invalidated
            && self.retains_terminal_graph_guidance(observation, current_tick);
        #[cfg(all(test, feature = "cpu-experiments"))]
        let diagnostic = self.controller_diagnostics.begin();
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
        self.controller_diagnostics.finish(diagnostic);
        if matches!(status, PulseStatus::Completed | PulseStatus::Invalidated) {
            self.committed_pulse = None;
            self.committed_contact = None;
        }
        if status == PulseStatus::Invalidated {
            self.cancel();
            let memory = self.memory.expect("world memory initialized");
            self.memory = Some(if retain_graph_guidance {
                memory.without_execution_authority_retaining_mob_graph()
            } else {
                memory.without_execution_authority()
            });
        }
        self.easy68_pulse_status(status);
        Some(status)
    }
}
