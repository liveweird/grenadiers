#[cfg(feature = "cpu-experiments")]
use crate::cpu::MovementIntent;
#[cfg(test)]
use crate::cpu::routing::PlantPresence;
#[cfg(feature = "cpu-experiments")]
use crate::game::Tick;

use super::CommittedRoute;

impl CommittedRoute {
    /// True only after Core admitted the typed topology-bound contact plant.
    #[must_use]
    pub fn has_contact_authority(&self) -> bool {
        self.plant
            .as_ref()
            .is_some_and(|plant| plant.contact.is_some())
    }

    /// True only for admitted authority that relies on the opt-in proof that
    /// every possible mob birth origin remains blocked.
    #[must_use]
    pub fn has_blocked_birth_contact_authority(&self) -> bool {
        self.plant
            .as_ref()
            .and_then(|plant| plant.contact.as_ref())
            .is_some_and(|proof| proof.requires_blocked_birth_support())
    }

    #[must_use]
    pub fn requires_reactive_support(&self) -> bool {
        self.reactive.is_some()
    }

    #[cfg(test)]
    pub(crate) fn plant_presence_for_test(&self) -> Option<PlantPresence> {
        self.plant.as_ref().map(|plant| plant.presence)
    }

    #[cfg(feature = "cpu-experiments")]
    #[must_use]
    pub fn finite_stop_authority(&self) -> Option<super::super::FiniteStopAuthority> {
        if self.movement != MovementIntent::Stop {
            return None;
        }
        let accepted = self.transitions.get(self.next_transition.checked_sub(1)?)?;
        let first_update = accepted.command.admission_tick.0.checked_add(1).map(Tick)?;
        let input_boundary = self
            .transitions
            .get(self.next_transition)
            .map_or(self.certificate.survive_until(), |next| {
                next.command.admission_tick
            });
        super::super::finite_wait::bounded_authority(
            first_update,
            input_boundary,
            self.certificate.survive_until(),
            self.last_observation_tick,
        )
    }
}
