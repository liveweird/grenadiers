use std::sync::{Arc, atomic::AtomicBool, mpsc::sync_channel};

use grenadiers_core::cpu::forecast::ObservedHazardMemory;
use grenadiers_core::cpu::survival::{CommittedPulse, CommittedRoute, PlantEscapeOrigin};
use grenadiers_core::cpu::{
    CpuMemory, CpuRng, DecisionId, Intent, Observation, WorldId, policy::UtilityMemory,
};
use grenadiers_core::game::{SeatId, Tick};
use grenadiers_core::room::CpuProfile;

use self::cadence::CadenceState;
pub(in crate::game::rooms) use self::continuation::ContinuationService;
#[cfg(test)]
pub(in crate::game::rooms) use self::continuation_types::ContinuationTrace;
use self::continuation_types::{ContinuationAuthority, ContinuationClock, PreparedAdmission};
#[cfg(all(test, feature = "cpu-experiments"))]
use self::diagnostic_cost::ControllerDiagnosticProbe;
#[cfg(test)]
pub(in crate::game::rooms) use self::easy68_cadence::Easy68CadenceMetrics;
pub(in crate::game::rooms) use self::teleporter::TeleporterService;
pub(in crate::game::rooms) use self::types::AcceptedPlan;
use self::types::{Pending, StopAdmission};
#[cfg(all(test, feature = "cpu-experiments"))]
use super::worker::WorkerOrigin;
use super::worker::{CpuPlanner, PlanJob};
pub(in crate::game::rooms) struct CpuController {
    planner: CpuPlanner,
    cpu_seat: SeatId,
    room_instance: u64,
    private_seed: [u8; 32],
    world: Option<WorldId>,
    admission_memory: Option<CpuMemory>,
    memory: Option<UtilityMemory>,
    hazard_memory: Option<ObservedHazardMemory>,
    rng: Option<CpuRng>,
    pending: Option<Pending>,
    request_serial: u64,
    escaping: bool,
    last_observation_tick: Option<Tick>,
    latest_observation: Option<Observation>,
    stop_admission: Option<StopAdmission>,
    settled_stop_tick: Option<Tick>,
    committed_pulse: Option<CommittedPulse>,
    #[cfg(all(test, feature = "cpu-experiments"))]
    pulse_terminal_stop_authority: Option<grenadiers_core::cpu::survival::FiniteStopAuthority>,
    committed_route: Option<CommittedRoute>,
    committed_contact: Option<grenadiers_core::cpu::MobContactLease>,
    committed_route_epoch: Option<u64>,
    escape_origin: Option<PlantEscapeOrigin>,
    escape_origin_epoch: Option<u64>,
    profile: CpuProfile,
    cadence: CadenceState,
    easy68_cadence: easy68_cadence::Easy68CadenceState,
    strategic_blast: Option<intent::StrategicBlastContext>,
    refuge_attempt: Option<refuge_handoff::AttemptIdentity>,
    publication_sequence: Option<u64>,
    prepared_continuation: Option<PreparedAdmission>,
    continuation: Option<ContinuationAuthority>,
    continuation_fence_required: bool,
    committed_teleporter: Option<grenadiers_core::cpu::survival::CommittedTeleporterStep>,
    #[cfg(test)]
    continuation_trace: continuation_types::ContinuationTrace,
    #[cfg(test)]
    admission_trace: admission::AdmissionTrace,
    #[cfg(test)]
    route_trace: Vec<route::RouteTrace>,
    #[cfg(all(test, feature = "cpu-experiments"))]
    controller_diagnostics: ControllerDiagnosticProbe,
}

impl CpuController {
    pub(in crate::game::rooms) fn new(
        planner: CpuPlanner,
        cpu_seat: SeatId,
        room_instance: u64,
        private_seed: [u8; 32],
        profile: CpuProfile,
    ) -> Self {
        Self {
            planner,
            cpu_seat,
            room_instance,
            private_seed,
            world: None,
            admission_memory: None,
            memory: None,
            hazard_memory: None,
            rng: None,
            pending: None,
            request_serial: 0,
            escaping: false,
            last_observation_tick: None,
            latest_observation: None,
            stop_admission: None,
            settled_stop_tick: None,
            committed_pulse: None,
            #[cfg(all(test, feature = "cpu-experiments"))]
            pulse_terminal_stop_authority: None,
            committed_route: None,
            committed_contact: None,
            committed_route_epoch: None,
            escape_origin: None,
            escape_origin_epoch: None,
            profile,
            cadence: CadenceState::default(),
            easy68_cadence: easy68_cadence::Easy68CadenceState::default(),
            strategic_blast: None,
            refuge_attempt: None,
            publication_sequence: None,
            prepared_continuation: None,
            continuation: None,
            continuation_fence_required: false,
            committed_teleporter: None,
            #[cfg(test)]
            continuation_trace: continuation_types::ContinuationTrace::default(),
            #[cfg(test)]
            admission_trace: admission::AdmissionTrace::default(),
            #[cfg(test)]
            route_trace: Vec::new(),
            #[cfg(all(test, feature = "cpu-experiments"))]
            controller_diagnostics: ControllerDiagnosticProbe::new(),
        }
    }

    pub(in crate::game::rooms) fn submit(
        &mut self,
        observation: Observation,
        command_epoch: u64,
    ) -> bool {
        if observation.parts().recipient != self.cpu_seat {
            return false;
        }
        self.validate_escape_epoch(command_epoch);
        if self.escaping
            || self.committed_pulse.is_some()
            || self.committed_route.is_some()
            || self.prepared_continuation.is_some()
            || self.continuation.is_some()
            || self.committed_teleporter.is_some()
            || self.pending.is_some()
            || self.world != Some(observation.parts().world)
        {
            return false;
        }
        let Some(settled_stop_tick) = self.settled_stop_tick else {
            return false;
        };
        if self.defer_easy68_planning(&observation, command_epoch)
            || self.defer_planning(&observation, command_epoch)
        {
            return false;
        }
        let Some(serial) = self.request_serial.checked_add(1) else {
            return false;
        };
        let decision = DecisionId {
            world: observation.parts().world,
            command_epoch,
            observation_tick: observation.parts().tick,
            checked_request_serial: serial,
        };
        let continuation = if self.supports_continuation() && self.escape_origin.is_some() {
            let Some(sequence) = self.publication_sequence else {
                return false;
            };
            Some(ContinuationClock::new(decision, sequence))
        } else {
            None
        };
        let (sender, receiver) = sync_channel(1);
        let live = Arc::new(AtomicBool::new(true));
        let job = PlanJob {
            #[cfg(all(test, feature = "cpu-experiments"))]
            origin: Some(WorkerOrigin {
                seat: self.cpu_seat,
                profile: self.profile,
            }),
            policy: self.profile.policy,
            observation,
            memory: *self.memory.as_ref().expect("world memory initialized"),
            hazard_memory: self
                .hazard_memory
                .as_ref()
                .expect("world hazard memory initialized")
                .clone(),
            settled_stop_tick,
            rng: self.rng.as_ref().expect("world rng initialized").clone(),
            escape_origin: self.escape_origin.clone(),
            refuge_handoff: None,
            live: Arc::clone(&live),
            result: sender,
        };
        if !self.planner.try_submit(job) {
            return false;
        }
        self.request_serial = serial;
        self.pending = Some(Pending {
            decision,
            receiver,
            live,
            completed: None,
            refuge_handoff: None,
            continuation,
        });
        true
    }
    pub(in crate::game::rooms) fn commit(&mut self, accepted: AcceptedPlan, actual_intent: Intent) {
        self.arm_easy68_cadence_after(&accepted, actual_intent);
        self.arm_cadence_after(&accepted, actual_intent);
        let manual_admitted =
            accepted.intent.manual.is_some() && actual_intent.manual == accepted.intent.manual;
        self.memory = Some(
            if accepted.certified_manual.is_none()
                && accepted.intent.manual == Some(grenadiers_core::cpu::ManualIntent::Bomb)
                && !manual_admitted
            {
                UtilityMemory::new(accepted.next_memory.key())
            } else {
                accepted.next_memory
            },
        );
        if accepted.certified_manual == Some(grenadiers_core::cpu::ManualIntent::Bomb)
            && !manual_admitted
            && let Some(memory) = self.memory
        {
            let reason = memory.strategic_intent().map_or(
                grenadiers_core::cpu::policy::StrategicSwitchReason::Initial,
                |intent| intent.last_switch_reason,
            );
            self.memory = Some(memory.mark_strategic_phase(
                grenadiers_core::cpu::policy::StrategicPhase::Approach,
                reason,
                accepted.decision.observation_tick,
            ));
        }
        self.rng = Some(accepted.next_rng);
        self.escaping = accepted.certified_manual.is_none()
            && accepted.intent.manual == Some(grenadiers_core::cpu::ManualIntent::Bomb)
            && manual_admitted;
        self.committed_pulse = accepted.committed_pulse;
        #[cfg(all(test, feature = "cpu-experiments"))]
        let diagnostic = self.controller_diagnostics.begin();
        #[cfg(all(test, feature = "cpu-experiments"))]
        {
            self.pulse_terminal_stop_authority = None;
        }
        #[cfg(all(test, feature = "cpu-experiments"))]
        self.controller_diagnostics.finish(diagnostic);
        if accepted.escape_origin
            && actual_intent.movement != grenadiers_core::cpu::MovementIntent::Stop
            && self.committed_pulse.is_none()
        {
            self.clear_escape_origin();
        }
        self.committed_route_epoch = accepted
            .committed_route
            .as_ref()
            .map(|_| accepted.decision.command_epoch);
        self.committed_route = accepted.committed_route;
        self.committed_contact = accepted.contact;
        if !manual_admitted {
            match accepted.certified_manual {
                Some(grenadiers_core::cpu::ManualIntent::Bomb) => {
                    let _ = self
                        .committed_route
                        .as_mut()
                        .is_some_and(CommittedRoute::select_absent_plant);
                }
                Some(grenadiers_core::cpu::ManualIntent::Equipment) => {
                    let _ = self
                        .committed_route
                        .as_mut()
                        .is_some_and(CommittedRoute::select_unchanged_punch);
                }
                None => {}
            }
        }
        if self.escaping {
            self.cancel();
        }
        if let Some(memory) = self.admission_memory.as_mut() {
            let _ = memory.remember(accepted.decision, actual_intent);
        }
    }

    pub(in crate::game::rooms) const fn is_escaping(&self) -> bool {
        self.escaping
    }
}
#[path = "controller_debug.rs"]
mod debug;
#[cfg(all(test, feature = "cpu-experiments"))]
#[path = "controller_diagnostic_cost.rs"]
mod diagnostic_cost;
#[path = "controller_lifecycle.rs"]
mod lifecycle;
#[path = "controller_observation.rs"]
mod observation;
#[path = "controller_route.rs"]
mod route;
#[cfg(test)]
pub(in crate::game::rooms) use route::RouteTrace;
#[path = "controller_admission.rs"]
pub(in crate::game::rooms) mod admission;
#[path = "controller_intent.rs"]
mod intent;
#[path = "controller_pulse.rs"]
mod pulse;
#[cfg(all(test, feature = "cpu-experiments"))]
#[path = "controller_wait_authority.rs"]
mod wait_authority;

#[path = "controller_cadence.rs"]
mod cadence;
#[path = "controller_contact.rs"]
pub(in crate::game::rooms) mod contact;
#[path = "controller_easy68_cadence.rs"]
mod easy68_cadence;
#[path = "controller_escape.rs"]
mod escape;
#[cfg(test)]
#[path = "controller_route_tests.rs"]
mod route_tests;
#[path = "controller_seed.rs"]
mod seed;
#[cfg(test)]
#[path = "controller_test_support.rs"]
mod test_support;
#[cfg(test)]
#[path = "controller_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "controller_bracelet_tests.rs"]
mod bracelet_tests;

#[cfg(test)]
#[path = "controller_plant_tests.rs"]
mod plant_tests;

#[cfg(test)]
#[path = "controller_plant_test_support.rs"]
mod plant_test_support;

#[cfg(test)]
#[path = "controller_recovery_tests.rs"]
mod recovery_tests;

#[cfg(test)]
#[path = "controller_lair_recovery_tests.rs"]
mod lair_recovery_tests;

#[cfg(test)]
#[path = "controller_lair_recovery_test_support.rs"]
mod lair_recovery_test_support;

#[cfg(test)]
#[path = "controller_weapon_tests.rs"]
mod weapon_tests;

#[cfg(test)]
#[path = "controller_multiplayer_tests.rs"]
mod multiplayer_tests;

#[cfg(test)]
#[path = "controller_respawn_tests.rs"]
mod respawn_tests;

#[path = "controller_profile.rs"]
mod profile;

#[path = "controller_profile_stable_roster.rs"]
mod profile_stable_roster;

#[path = "controller_refuge_handoff.rs"]
mod refuge_handoff;

#[path = "controller_continuation.rs"]
mod continuation;

#[path = "controller_continuation_types.rs"]
mod continuation_types;

#[path = "controller_teleporter.rs"]
mod teleporter;

#[cfg(test)]
#[path = "controller_continuation_tests.rs"]
mod continuation_tests;

#[path = "controller_types.rs"]
mod types;

#[cfg(test)]
#[path = "controller_refuge_handoff_tests.rs"]
mod refuge_handoff_tests;

#[cfg(test)]
#[path = "refuge_handoff_test_support.rs"]
mod refuge_handoff_test_support;
