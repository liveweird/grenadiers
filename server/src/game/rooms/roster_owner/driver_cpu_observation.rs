use grenadiers_core::{
    cpu::{
        WorldId,
        policy::EscapeExecution,
        survival::{PulseStatus, RouteStatus},
    },
    protocol::{v14, v15, v16, v17, v18, v19, v20, v21},
    room::MatchPhase,
};

use super::{ContactStatus, Driver, wire_seat};
#[cfg(test)]
use grenadiers_core::game::Tick;

impl Driver {
    pub(in crate::game::rooms::roster_owner::driver) fn observe_cpus(
        &mut self,
        notice: &crate::game::rooms::roster_runtime::RosterNotice,
    ) {
        let Some(publication_sequence) = self.publication_sequence else {
            for index in 0..self.cpus.len() {
                self.measure_cpu_observation(index, |driver| {
                    let seat = driver.cpus[index].seat();
                    if !driver.cpus[index].observe_continuation_publication(u64::MAX, None) {
                        driver.cpu_stop_at[seat.index()] = Some(driver.runtime.lifecycle().tick());
                    }
                });
            }
            return;
        };
        if self.runtime.lifecycle().phase() != MatchPhase::Running {
            for index in 0..self.cpus.len() {
                self.measure_cpu_observation(index, |driver| {
                    let _ = driver.cpus[index]
                        .observe_continuation_publication(publication_sequence, None);
                    driver.cpus[index].cancel();
                });
            }
            return;
        }
        let physical_round = self.runtime.lifecycle().round_attempt();
        let room_instance = self.runtime.identity().registry_serial;
        let world = WorldId {
            room_instance,
            physical_round,
        };
        let cpus = &self.cpus;
        #[cfg(all(test, feature = "cpu-experiments"))]
        let authentic_cost = &mut self.authentic_cost;
        let observations: Vec<Option<_>> = if let Some(publication) =
            notice.spike_v21_cpu_publication()
        {
            cpus.iter()
                .map(|cpu| {
                    project_for_cpu(
                        cpu.seat(),
                        |seat| v21::observe_cpu_recipient(publication, wire_seat(seat), world),
                        #[cfg(all(test, feature = "cpu-experiments"))]
                        authentic_cost,
                    )
                })
                .collect()
        } else if let Some(publication) = notice.spike_v20_cpu_publication() {
            cpus.iter()
                .map(|cpu| {
                    project_for_cpu(
                        cpu.seat(),
                        |seat| v20::observe_cpu_recipient(publication, wire_seat(seat), world),
                        #[cfg(all(test, feature = "cpu-experiments"))]
                        authentic_cost,
                    )
                })
                .collect()
        } else if let Some(publication) = notice.spike_v19_cpu_publication() {
            cpus.iter()
                .map(|cpu| {
                    project_for_cpu(
                        cpu.seat(),
                        |seat| v19::observe_cpu_recipient(publication, wire_seat(seat), world),
                        #[cfg(all(test, feature = "cpu-experiments"))]
                        authentic_cost,
                    )
                })
                .collect()
        } else if let Some(publication) = notice.spike_cpu_publication() {
            cpus.iter()
                .map(|cpu| {
                    project_for_cpu(
                        cpu.seat(),
                        |seat| v18::observe_cpu_recipient(publication, wire_seat(seat), world),
                        #[cfg(all(test, feature = "cpu-experiments"))]
                        authentic_cost,
                    )
                })
                .collect()
        } else if let Some(publication) = notice.respawn_cpu_publication() {
            cpus.iter()
                .map(|cpu| {
                    project_for_cpu(
                        cpu.seat(),
                        |seat| v17::observe_cpu_recipient(publication, wire_seat(seat), world),
                        #[cfg(all(test, feature = "cpu-experiments"))]
                        authentic_cost,
                    )
                })
                .collect()
        } else if let Some(publication) = notice.lair_cpu_publication() {
            cpus.iter()
                .map(|cpu| {
                    project_for_cpu(
                        cpu.seat(),
                        |seat| v16::observe_cpu_recipient(publication, wire_seat(seat), world),
                        #[cfg(all(test, feature = "cpu-experiments"))]
                        authentic_cost,
                    )
                })
                .collect()
        } else if let Some(publication) = notice.environment_cpu_publication() {
            cpus.iter()
                .map(|cpu| {
                    project_for_cpu(
                        cpu.seat(),
                        |seat| v15::observe_cpu_recipient(publication, wire_seat(seat), world),
                        #[cfg(all(test, feature = "cpu-experiments"))]
                        authentic_cost,
                    )
                })
                .collect()
        } else if let Some(publication) = notice.legacy_cpu_publication() {
            cpus.iter()
                .map(|cpu| {
                    project_for_cpu(
                        cpu.seat(),
                        |seat| v14::observe_cpu_recipient(publication, wire_seat(seat), world),
                        #[cfg(all(test, feature = "cpu-experiments"))]
                        authentic_cost,
                    )
                })
                .collect()
        } else {
            for index in 0..self.cpus.len() {
                self.measure_cpu_observation(index, |driver| {
                    if !driver.cpus[index]
                        .observe_continuation_publication(publication_sequence, None)
                    {
                        let seat = driver.cpus[index].seat();
                        driver.cpu_stop_at[seat.index()] = Some(driver.runtime.lifecycle().tick());
                    }
                });
            }
            return;
        };
        let epoch = self.runtime.lifecycle().round_attempt();
        let mut urgent_candidates = vec![false; observations.len()];
        let mut refuge_candidates = vec![false; observations.len()];
        for (index, observation) in observations.iter().enumerate() {
            let (urgent, refuge) = self.measure_cpu_observation(index, |driver| {
                driver.observe_cpu_body(index, observation.as_ref(), publication_sequence, epoch)
            });
            urgent_candidates[index] = urgent;
            refuge_candidates[index] = refuge;
        }
        let available = observations
            .iter()
            .map(|value| value.as_ref())
            .collect::<Vec<_>>();
        self.submit_cpu_candidates(&available, &urgent_candidates, &refuge_candidates, epoch);
    }

    fn observe_cpu_body(
        &mut self,
        index: usize,
        observation: Option<&grenadiers_core::cpu::Observation>,
        publication_sequence: u64,
        epoch: u64,
    ) -> (bool, bool) {
        let seat = self.cpus[index].seat();
        if !self.cpus[index].observe_continuation_publication(publication_sequence, observation) {
            self.cpu_stop_at[seat.index()] = Some(self.runtime.lifecycle().tick());
            return (false, false);
        }
        let Some(observation) = observation else {
            return (false, false);
        };
        self.cpus[index].validate_escape_epoch(epoch);
        if !self.cpus[index].accept_observation(observation) {
            return (false, false);
        }
        match self.cpus[index].observe_teleporter(observation) {
            Some(grenadiers_core::cpu::survival::TeleporterStepStatus::Completed(_)) => {}
            Some(grenadiers_core::cpu::survival::TeleporterStepStatus::Invalidated) => {
                self.cpu_stop_at[seat.index()] = Some(self.runtime.lifecycle().tick());
                return (false, false);
            }
            Some(_) => return (false, false),
            None if self.cpus[index].teleporter_controlled() => return (false, false),
            None => {}
        }
        if self.cpus[index].validate_contact(observation, observation.parts().tick)
            == Some(ContactStatus::Invalidated)
        {
            self.cpu_stop_at[seat.index()] = Some(self.runtime.lifecycle().tick());
            return (false, false);
        }
        let route = self.cpus[index].observe_route(observation);
        if route == Some(RouteStatus::Invalidated) {
            self.cpu_stop_at[seat.index()] = Some(self.runtime.lifecycle().tick());
            return (false, false);
        }
        if matches!(
            route,
            Some(RouteStatus::Continue | RouteStatus::Wait | RouteStatus::Submit(_))
        ) {
            let refuge = route == Some(RouteStatus::Wait)
                && self.cpu_stationary[seat.index()]
                && !self.cpus[index].has_pending();
            return (false, refuge);
        }
        let pulse = self.cpus[index].validate_pulse(observation, observation.parts().tick);
        if pulse == Some(PulseStatus::Invalidated) && !self.cpu_stationary[seat.index()] {
            self.cpu_stop_at[seat.index()] = Some(self.runtime.lifecycle().tick());
            return (false, false);
        }
        if matches!(pulse, Some(PulseStatus::Continue | PulseStatus::Wait)) {
            return (false, false);
        }
        if self.cpus[index].is_escaping() {
            match self.cpus[index].follow_escape(observation).ok() {
                Some(EscapeExecution::Continue(plan) | EscapeExecution::Wait(plan))
                    if self.cpu_stationary[seat.index()] =>
                {
                    let _ = self.apply_escape(index, plan);
                    return (false, false);
                }
                Some(EscapeExecution::Continue(_) | EscapeExecution::Wait(_)) => {
                    return (false, false);
                }
                Some(EscapeExecution::Invalidated) if !self.cpu_stationary[seat.index()] => {
                    self.cpu_stop_at[seat.index()] = Some(self.runtime.lifecycle().tick());
                    return (false, false);
                }
                Some(EscapeExecution::Completed | EscapeExecution::Invalidated) | None => {}
            }
        }
        if self.cpu_stationary[seat.index()] && self.cpus[index].needs_stop_confirmation() {
            self.cpu_stop_at[seat.index()] = Some(self.runtime.lifecycle().tick());
            (false, false)
        } else {
            (
                self.cpu_stationary[seat.index()] && !self.cpus[index].has_pending(),
                false,
            )
        }
    }

    fn measure_cpu_observation<R>(
        &mut self,
        index: usize,
        observe: impl FnOnce(&mut Self) -> R,
    ) -> R {
        #[cfg(all(test, feature = "cpu-experiments"))]
        {
            let seat = self.cpus[index].seat();
            let active = self.authentic_cost.begin_observation(seat);
            let clock = self.authentic_cost.observation_clock();
            self.cpus[index].begin_observation_diagnostics(active, clock);
            let result = observe(self);
            let diagnostics = self.cpus[index].take_observation_diagnostics();
            self.authentic_cost.finish_observation(
                super::super::authentic_cost::ObservationExclusions {
                    diagnostic_nanos: diagnostics.nanos,
                    diagnostic_exclusions: diagnostics.exclusions,
                },
            );
            result
        }
        #[cfg(not(all(test, feature = "cpu-experiments")))]
        {
            let _ = index;
            observe(self)
        }
    }

    pub(super) fn submit_cpu_candidates(
        &mut self,
        observations: &[Option<&grenadiers_core::cpu::Observation>],
        urgent: &[bool],
        refuge: &[bool],
        epoch: u64,
    ) {
        for (index, observation) in observations.iter().enumerate() {
            if urgent[index]
                && let Some(observation) = observation
            {
                #[cfg(all(test, feature = "cpu-experiments"))]
                let seat = self.cpus[index].seat();
                #[cfg(all(test, feature = "cpu-experiments"))]
                let started = self.authentic_cost.begin(seat);
                let _enqueued = self.cpus[index].submit((*observation).clone(), epoch);
                #[cfg(all(test, feature = "cpu-experiments"))]
                self.authentic_cost.finish(
                    seat,
                    super::super::authentic_cost::SubmissionKind::Ordinary,
                    started,
                    _enqueued,
                );
            }
        }
        // Refuge replacement is opportunistic. Every seat's ordinary/urgent
        // work gets first access to the bounded shared queue.
        for (index, observation) in observations.iter().enumerate() {
            if refuge[index]
                && let Some(observation) = observation
            {
                #[cfg(all(test, feature = "cpu-experiments"))]
                let seat = self.cpus[index].seat();
                #[cfg(all(test, feature = "cpu-experiments"))]
                let started = self.authentic_cost.begin(seat);
                let _enqueued =
                    self.cpus[index].submit_refuge_handoff((*observation).clone(), epoch);
                #[cfg(all(test, feature = "cpu-experiments"))]
                self.authentic_cost.finish(
                    seat,
                    super::super::authentic_cost::SubmissionKind::Refuge,
                    started,
                    _enqueued,
                );
            }
        }
    }

    #[cfg(test)]
    pub(in crate::game::rooms::roster_owner) fn expire_contact_for_test(
        &mut self,
        index: usize,
    ) -> bool {
        let Some(observation) = self.cpus[index].latest_observation_for_test() else {
            return false;
        };
        if self.cpus[index].validate_contact(&observation, Tick(u64::MAX - 1))
            != Some(ContactStatus::Invalidated)
        {
            return false;
        }
        let seat = self.cpus[index].seat();
        self.cpu_stop_at[seat.index()] = Some(self.runtime.lifecycle().tick());
        true
    }
}

fn project_for_cpu<E>(
    seat: grenadiers_core::game::SeatId,
    project: impl FnOnce(grenadiers_core::game::SeatId) -> Result<grenadiers_core::cpu::Observation, E>,
    #[cfg(all(test, feature = "cpu-experiments"))]
    authentic_cost: &mut super::super::authentic_cost::AuthenticCost,
) -> Option<grenadiers_core::cpu::Observation> {
    #[cfg(all(test, feature = "cpu-experiments"))]
    let result = authentic_cost.measure_projection(seat, || project(seat));
    #[cfg(not(all(test, feature = "cpu-experiments")))]
    let result = project(seat);
    result.ok()
}
