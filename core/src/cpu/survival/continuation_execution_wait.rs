use crate::cpu::MovementIntent;
use crate::game::Tick;

use super::CommittedContinuation;

impl CommittedContinuation {
    #[must_use]
    pub fn finite_stop_authority(&self) -> Option<super::super::FiniteStopAuthority> {
        if self.revoked || self.completed || self.movement != MovementIntent::Stop {
            return None;
        }
        let accepted_index = self.next_input.checked_sub(1)?;
        let admission_tick = if self.hold_until.is_some() {
            self.publication.tick
        } else {
            Tick(self.publication.tick.0.checked_add(accepted_index as u64)?)
        };
        let first_update = Tick(admission_tick.0.checked_add(1)?);
        let input_boundary = if self.next_input < 3 {
            Tick(
                self.publication
                    .tick
                    .0
                    .checked_add(self.next_input as u64)?,
            )
        } else {
            self.hold_until
                .unwrap_or(Tick(self.frame.publication().0.checked_add(3)?))
        };
        super::super::finite_wait::bounded_authority(
            first_update,
            input_boundary,
            self.certificate.survive_until(),
            self.publication.tick,
        )
    }
}
