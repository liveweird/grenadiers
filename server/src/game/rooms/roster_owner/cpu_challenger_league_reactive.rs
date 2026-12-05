use grenadiers_core::{
    cpu::Observation,
    game::{SeatId, Tick},
};

use super::super::super::driver::Driver;
use super::super::{ChallengerController, ControllerDecision, reactive::ReactiveController};
use super::{SideMetrics, input::HumanActionBoundary};

pub(super) struct ReactiveSide {
    controller: ReactiveController,
    boundary: HumanActionBoundary,
    pub(super) metrics: SideMetrics,
}

impl ReactiveSide {
    pub(super) fn new(seat: SeatId) -> Self {
        Self {
            controller: ReactiveController::new(seat),
            boundary: HumanActionBoundary::new(seat),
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
        decision
    }

    pub(super) fn apply(
        &mut self,
        driver: &mut Driver,
        decision: ControllerDecision,
        sampled_running_update: u64,
        observed_tick: Tick,
    ) -> Result<(), String> {
        self.boundary.apply(
            driver,
            decision,
            sampled_running_update,
            observed_tick,
            &mut self.metrics,
        )?;
        Ok(())
    }

    pub(super) fn service_lease(
        &mut self,
        driver: &mut Driver,
        running_update: u64,
        physical_tick: Tick,
    ) -> Result<(), String> {
        self.boundary
            .service_lease(driver, running_update, physical_tick, &mut self.metrics)
    }

    pub(super) fn finish(mut self, target: &mut SideMetrics) {
        self.metrics.controller_work = Some(self.controller.work_spent());
        target.movement_admitted = self.metrics.movement_admitted;
        target.bombs_admitted = self.metrics.bombs_admitted;
        target.rejected_actions = self.metrics.rejected_actions;
        target.lease_stops = self.metrics.lease_stops;
        target.fallback_stops = self.metrics.fallback_stops;
        target.refusals = self.metrics.refusals;
        target.decisions = self.metrics.decisions;
        target.controller_work = self.metrics.controller_work;
        target.controller_time_nanos = self.metrics.controller_time_nanos;
    }
}
