use grenadiers_core::{
    cpu::Observation,
    game::{SeatId, Tick},
};

use super::super::super::driver::Driver;
use super::super::{
    ChallengerController, ControllerDecision, ControllerRefusal, reactive::ReactiveController,
};
use super::{ControllerRefusalReasons, PhaseControlCost, SideMetrics, input::HumanActionBoundary};

pub(super) struct ReactiveSide {
    controller: ReactiveController,
    boundary: HumanActionBoundary,
    refusal_reasons: ControllerRefusalReasons,
    pub(super) metrics: SideMetrics,
}

impl ReactiveSide {
    pub(super) fn new(seat: SeatId) -> Self {
        Self {
            controller: ReactiveController::new(seat),
            boundary: HumanActionBoundary::new(seat),
            refusal_reasons: ControllerRefusalReasons::default(),
            metrics: SideMetrics::default(),
        }
    }

    pub(super) fn decide(&mut self, observation: &Observation) -> ControllerDecision {
        let started = std::time::Instant::now();
        self.metrics.decisions += 1;
        let decision = self.controller.decide(observation, self.boundary.history());
        self.metrics.controller_time_nanos = Some(
            self.metrics
                .controller_time_nanos
                .unwrap_or(0)
                .saturating_add(u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX)),
        );
        if let ControllerDecision::Refusal(refusal) = decision {
            match refusal {
                ControllerRefusal::UnsupportedScene => {
                    self.refusal_reasons.unsupported_scene += 1;
                }
                ControllerRefusal::Strategic => self.refusal_reasons.strategic += 1,
                ControllerRefusal::WorkExhausted => self.refusal_reasons.work_exhausted += 1,
            }
        }
        decision
    }

    pub(super) fn seat(&self) -> SeatId {
        self.boundary.history().seat()
    }

    pub(super) fn apply(
        &mut self,
        driver: &mut Driver,
        decision: ControllerDecision,
        sampled_running_update: u64,
        observed_tick: Tick,
        control_cost: Option<&mut PhaseControlCost>,
    ) -> Result<(), String> {
        self.boundary.apply(
            driver,
            decision,
            sampled_running_update,
            observed_tick,
            &mut self.metrics,
            control_cost,
        )?;
        Ok(())
    }

    pub(super) fn service_lease(
        &mut self,
        driver: &mut Driver,
        running_update: u64,
        physical_tick: Tick,
        control_cost: Option<&mut PhaseControlCost>,
    ) -> Result<(), String> {
        self.boundary.service_lease(
            driver,
            running_update,
            physical_tick,
            &mut self.metrics,
            control_cost,
        )
    }

    pub(super) fn finish(mut self, target: &mut SideMetrics) {
        self.metrics.controller_work = Some(self.controller.work_spent());
        let known_refusals = self.refusal_reasons.unsupported_scene
            + self.refusal_reasons.strategic
            + self.refusal_reasons.work_exhausted;
        self.refusal_reasons.boundary_other = self
            .metrics
            .refusals
            .checked_sub(known_refusals)
            .expect("reactive refusal reasons exceed boundary refusals");
        target.movement_admitted = self.metrics.movement_admitted;
        target.bombs_admitted = self.metrics.bombs_admitted;
        target.rejected_actions = self.metrics.rejected_actions;
        target.lease_stops = self.metrics.lease_stops;
        target.fallback_stops = self.metrics.fallback_stops;
        target.refusals = self.metrics.refusals;
        target.controller_refusal_reasons = Some(self.refusal_reasons);
        target.decisions = self.metrics.decisions;
        target.controller_work = self.metrics.controller_work;
        target.controller_time_nanos = self.metrics.controller_time_nanos;
    }
}
