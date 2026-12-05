use grenadiers_core::{
    cpu::{MovementIntent, WorldId, survival::FiniteStopAuthority},
    game::{SeatId, Tick},
    room::MatchPhase,
};

use super::Driver;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::game::rooms::roster_owner) enum WaitWitnessSource {
    SearchRetainedTail,
    CertifiedRoute,
    CertifiedPulse,
    ContinuationGrant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::game::rooms::roster_owner) struct MovementReceipt {
    pub id: u64,
    pub seat: SeatId,
    pub world: WorldId,
    pub command_epoch: u64,
    pub admission_tick: Tick,
    pub movement: MovementIntent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::game::rooms::roster_owner) struct WaitWitness {
    pub seat: SeatId,
    pub world: WorldId,
    pub command_epoch: u64,
    pub movement_receipt: u64,
    pub admission_tick: Tick,
    pub first_update: Tick,
    pub last_update: Tick,
    pub validated_at: Tick,
    pub source: WaitWitnessSource,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::game::rooms::roster_owner) struct WaitContext {
    pub world: WorldId,
    pub command_epoch: u64,
    pub admission_tick: Tick,
}

pub(super) struct WaitRecorder {
    enabled: bool,
    next_id: [Option<u64>; 4],
    receipts: [Option<MovementReceipt>; 4],
    witnesses: [Option<WaitWitness>; 4],
}

fn same_finite_coverage(current: FiniteStopAuthority, stored: FiniteStopAuthority) -> bool {
    current.first_update == stored.first_update && current.last_update == stored.last_update
}

impl WaitRecorder {
    pub(super) const fn new() -> Self {
        Self {
            enabled: false,
            next_id: [Some(1); 4],
            receipts: [None; 4],
            witnesses: [None; 4],
        }
    }
}

impl Driver {
    pub(in crate::game::rooms::roster_owner) fn enable_wait_witnesses_for_experiment(&mut self) {
        self.wait_recorder.enabled = true;
    }

    pub(in crate::game::rooms::roster_owner) fn wait_context_for_experiment(
        &self,
        seat: SeatId,
    ) -> Option<WaitContext> {
        if !self.wait_recorder.enabled
            || self.runtime.lifecycle().phase() != MatchPhase::Running
            || self
                .runtime
                .identity()
                .configuration
                .controller(seat)
                .is_none()
        {
            return None;
        }
        let command_epoch = self.runtime.lifecycle().round_attempt();
        let world = WorldId {
            room_instance: self.runtime.identity().registry_serial,
            physical_round: command_epoch,
        };
        if self
            .cpus
            .iter()
            .find(|cpu| cpu.seat() == seat)
            .is_some_and(|cpu| cpu.current_world_for_experiment() != Some(world))
        {
            return None;
        }
        Some(WaitContext {
            world,
            command_epoch,
            admission_tick: self.runtime.lifecycle().tick(),
        })
    }

    pub(in crate::game::rooms::roster_owner) fn register_accepted_movement_for_experiment(
        &mut self,
        seat: SeatId,
        movement: MovementIntent,
    ) -> Option<MovementReceipt> {
        let context = self.wait_context_for_experiment(seat)?;
        let index = seat.index();
        self.wait_recorder.witnesses[index] = None;
        let id = self.wait_recorder.next_id[index]?;
        let Some(next) = id.checked_add(1) else {
            self.wait_recorder.next_id[index] = None;
            self.wait_recorder.receipts[index] = None;
            return None;
        };
        let receipt = MovementReceipt {
            id,
            seat,
            world: context.world,
            command_epoch: context.command_epoch,
            admission_tick: context.admission_tick,
            movement,
        };
        self.wait_recorder.next_id[index] = Some(next);
        self.wait_recorder.receipts[index] = Some(receipt);
        Some(receipt)
    }

    pub(in crate::game::rooms::roster_owner) fn annotate_wait_witness_for_experiment(
        &mut self,
        receipt: MovementReceipt,
        authority: FiniteStopAuthority,
        source: WaitWitnessSource,
    ) -> bool {
        let Some(context) = self.wait_context_for_experiment(receipt.seat) else {
            return false;
        };
        let index = receipt.seat.index();
        if receipt.movement != MovementIntent::Stop
            || self.wait_recorder.receipts[index] != Some(receipt)
            || receipt.world != context.world
            || receipt.command_epoch != context.command_epoch
            || authority.first_update > authority.last_update
        {
            return false;
        }
        self.wait_recorder.witnesses[index] = Some(WaitWitness {
            seat: receipt.seat,
            world: receipt.world,
            command_epoch: receipt.command_epoch,
            movement_receipt: receipt.id,
            admission_tick: receipt.admission_tick,
            first_update: authority.first_update,
            last_update: authority.last_update,
            validated_at: authority.validated_at,
            source,
        });
        true
    }

    pub(in crate::game::rooms::roster_owner) fn current_movement_receipt_for_experiment(
        &self,
        seat: SeatId,
    ) -> Option<MovementReceipt> {
        let context = self.wait_context_for_experiment(seat)?;
        self.wait_recorder.receipts[seat.index()].filter(|receipt| {
            receipt.world == context.world && receipt.command_epoch == context.command_epoch
        })
    }

    pub(in crate::game::rooms::roster_owner) fn current_wait_witness_for_experiment(
        &self,
        seat: SeatId,
        execution_tick: Tick,
    ) -> Option<WaitWitness> {
        let receipt = self.current_movement_receipt_for_experiment(seat)?;
        let witness = self.wait_recorder.witnesses[seat.index()]?;
        let authority = FiniteStopAuthority {
            first_update: witness.first_update,
            last_update: witness.last_update,
            validated_at: witness.validated_at,
        };
        let authority_matches = match witness.source {
            WaitWitnessSource::SearchRetainedTail => true,
            WaitWitnessSource::CertifiedRoute => self
                .cpus
                .iter()
                .find(|cpu| cpu.seat() == seat)
                .and_then(|cpu| cpu.route_stop_authority_for_experiment(witness.command_epoch))
                .is_some_and(|current| same_finite_coverage(current, authority)),
            WaitWitnessSource::ContinuationGrant => self
                .cpus
                .iter()
                .find(|cpu| cpu.seat() == seat)
                .and_then(|cpu| {
                    cpu.continuation_stop_authority_for_experiment(witness.command_epoch)
                })
                .is_some_and(|current| same_finite_coverage(current, authority)),
            WaitWitnessSource::CertifiedPulse => self
                .cpus
                .iter()
                .find(|cpu| cpu.seat() == seat)
                .and_then(|cpu| cpu.pulse_terminal_stop_authority_for_experiment())
                .is_some_and(|current| same_finite_coverage(current, authority)),
        };
        (authority_matches
            && witness.movement_receipt == receipt.id
            && witness.first_update <= execution_tick
            && execution_tick <= witness.last_update)
            .then_some(witness)
    }

    pub(in crate::game::rooms::roster_owner) fn clear_wait_witness_for_experiment(
        &mut self,
        seat: SeatId,
    ) {
        self.wait_recorder.witnesses[seat.index()] = None;
    }

    pub(super) fn clear_movement_receipt_for_fence(&mut self, seat: SeatId) {
        self.wait_recorder.receipts[seat.index()] = None;
        self.wait_recorder.witnesses[seat.index()] = None;
    }

    pub(in crate::game::rooms::roster_owner) fn fence_wait_witnesses_for_experiment(&mut self) {
        self.wait_recorder.receipts = [None; 4];
        self.wait_recorder.witnesses = [None; 4];
    }

    pub(in crate::game::rooms::roster_owner) fn set_next_movement_receipt_for_test(
        &mut self,
        seat: SeatId,
        next: u64,
    ) {
        self.wait_recorder.next_id[seat.index()] = Some(next);
    }
}

#[cfg(test)]
mod authority_match_tests {
    use super::*;

    #[test]
    fn compatible_revalidation_preserves_original_finite_interval() {
        let stored = FiniteStopAuthority {
            first_update: Tick(11),
            last_update: Tick(14),
            validated_at: Tick(10),
        };
        let revalidated = FiniteStopAuthority {
            validated_at: Tick(12),
            ..stored
        };
        assert!(same_finite_coverage(revalidated, stored));
        assert!(!same_finite_coverage(
            FiniteStopAuthority {
                last_update: Tick(15),
                ..revalidated
            },
            stored,
        ));
    }
}
