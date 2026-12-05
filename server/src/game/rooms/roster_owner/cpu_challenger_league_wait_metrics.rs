use std::time::Instant;

use grenadiers_core::{
    cpu::MovementIntent,
    game::{EntityId, Position, SeatId, State, Tick},
};
use serde::Serialize;

use super::super::super::driver::{
    Driver,
    wait_witness::{MovementReceipt, WaitWitness, WaitWitnessSource},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ActorStart {
    pub(super) id: EntityId,
    pub(super) seat: SeatId,
    pub(super) position: Position,
    pub(super) alive: bool,
    pub(super) frozen: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ActorEnd {
    pub(super) id: EntityId,
    pub(super) position: Position,
    pub(super) alive: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct WaitSourceCounts {
    pub search_retained_tail: u64,
    pub certified_route: u64,
    pub certified_pulse: u64,
    pub continuation_grant: u64,
}

impl WaitSourceCounts {
    fn record(&mut self, source: WaitWitnessSource) {
        let count = match source {
            WaitWitnessSource::SearchRetainedTail => &mut self.search_retained_tail,
            WaitWitnessSource::CertifiedRoute => &mut self.certified_route,
            WaitWitnessSource::CertifiedPulse => &mut self.certified_pulse,
            WaitWitnessSource::ContinuationGrant => &mut self.continuation_grant,
        };
        *count += 1;
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct FiniteWaitMetrics {
    pub controllable_updates: u64,
    pub dead_at_start_updates: u64,
    pub frozen_at_start_updates: u64,
    pub witnessed_wait_updates: u64,
    pub known_directional_updates: u64,
    pub unknown_wait_updates: u64,
    pub witnessed_stationary_updates: u64,
    pub non_exempt_stationary_updates: u64,
    pub unknown_stationary_updates: u64,
    pub current_non_exempt_stationary_span: u64,
    pub longest_non_exempt_stationary_span: u64,
    pub sources: WaitSourceCounts,
    pub evaluator_classifications: u64,
    pub evaluator_time_nanos: u64,
}

impl FiniteWaitMetrics {
    pub(super) fn observe(
        &mut self,
        start: ActorStart,
        end: ActorEnd,
        receipt: Option<MovementReceipt>,
        witness: Option<WaitWitness>,
        execution_tick: Tick,
    ) {
        self.evaluator_classifications += 1;
        if !start.alive {
            self.dead_at_start_updates += 1;
            self.current_non_exempt_stationary_span = 0;
            return;
        }
        if start.frozen {
            self.frozen_at_start_updates += 1;
            self.current_non_exempt_stationary_span = 0;
            return;
        }
        self.controllable_updates += 1;
        let stationary = end.id == start.id && end.position == start.position;
        // Eligibility is intentionally based only on the start facts. Reading
        // this makes explicit that death on this update does not exclude it.
        let _ended_alive = end.alive;
        match receipt.filter(|receipt| receipt.seat == start.seat) {
            Some(receipt) if matches!(receipt.movement, MovementIntent::Direction(_)) => {
                self.known_directional_updates += 1;
                if stationary {
                    self.non_exempt_stationary_updates += 1;
                    self.current_non_exempt_stationary_span += 1;
                    self.longest_non_exempt_stationary_span = self
                        .longest_non_exempt_stationary_span
                        .max(self.current_non_exempt_stationary_span);
                } else {
                    self.current_non_exempt_stationary_span = 0;
                }
            }
            Some(receipt)
                if witness
                    .is_some_and(|witness| witness_matches(receipt, witness, execution_tick)) =>
            {
                let source = witness.expect("matched witness is present").source;
                self.witnessed_wait_updates += 1;
                self.witnessed_stationary_updates += u64::from(stationary);
                self.sources.record(source);
                self.current_non_exempt_stationary_span = 0;
            }
            _ => {
                self.unknown_wait_updates += 1;
                self.unknown_stationary_updates += u64::from(stationary);
                self.current_non_exempt_stationary_span = 0;
            }
        }
    }

    fn add_evaluator_time(&mut self, elapsed: std::time::Duration) {
        self.evaluator_time_nanos = self
            .evaluator_time_nanos
            .saturating_add(u64::try_from(elapsed.as_nanos()).unwrap_or(u64::MAX));
    }
}

fn witness_matches(receipt: MovementReceipt, witness: WaitWitness, execution_tick: Tick) -> bool {
    receipt.movement == MovementIntent::Stop
        && witness.seat == receipt.seat
        && witness.world == receipt.world
        && witness.command_epoch == receipt.command_epoch
        && witness.movement_receipt == receipt.id
        && witness.admission_tick == receipt.admission_tick
        && witness.first_update <= execution_tick
        && execution_tick <= witness.last_update
}

#[derive(Default)]
pub(super) struct WaitMetricCollector {
    pub(super) sides: [FiniteWaitMetrics; 2],
    pub(super) start_capture_time_nanos: u64,
}

impl WaitMetricCollector {
    pub(super) fn capture(&mut self, state: &State) -> Result<[ActorStart; 2], String> {
        let measured_at = Instant::now();
        let frozen = state
            .voluntary_actions_frozen_next_update()
            .ok_or_else(|| "league wait metrics next tick overflow".to_owned())?;
        let starts = [SeatId::One, SeatId::Two].map(|seat| {
            let actor = &state.actors()[seat.index()];
            ActorStart {
                id: actor.id(),
                seat,
                position: actor.position(),
                alive: actor.alive(),
                frozen: frozen[seat.index()],
            }
        });
        self.start_capture_time_nanos = self
            .start_capture_time_nanos
            .saturating_add(u64::try_from(measured_at.elapsed().as_nanos()).unwrap_or(u64::MAX));
        Ok(starts)
    }

    pub(super) fn observe(&mut self, driver: &Driver, starts: [ActorStart; 2]) {
        let state = driver
            .runtime
            .state_for_test()
            .expect("running league state");
        let execution_tick = state.tick();
        for seat in [SeatId::One, SeatId::Two] {
            let measured_at = Instant::now();
            let actor = &state.actors()[seat.index()];
            let receipt = driver.current_movement_receipt_for_experiment(seat);
            let witness = driver.current_wait_witness_for_experiment(seat, execution_tick);
            self.sides[seat.index()].observe(
                starts[seat.index()],
                ActorEnd {
                    id: actor.id(),
                    position: actor.position(),
                    alive: actor.alive(),
                },
                receipt,
                witness,
                execution_tick,
            );
            self.sides[seat.index()].add_evaluator_time(measured_at.elapsed());
        }
    }
}
