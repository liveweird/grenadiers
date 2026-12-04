use grenadiers_core::{
    cpu::{ManualIntent, MovementIntent, Observation},
    game::{SeatId, Tick},
};

use super::super::super::super::roster_runtime::RosterAction;
use super::super::super::driver::Driver;
use super::super::{
    AcceptedHistory, ChallengerController, ControllerDecision, ControllerRefusal, MovementLease,
    search::SearchController,
};
use super::{SideMetrics, diagnostics::Collector, execution_tick};

pub(super) struct SearchSide {
    seat: SeatId,
    controller: SearchController,
    history: AcceptedHistory,
    lease: Option<MovementLease>,
    manual_id: u32,
    pub(super) metrics: SideMetrics,
    diagnostics: Option<Collector>,
}

impl SearchSide {
    pub(super) fn new(seat: SeatId, diagnostic_limit: Option<usize>) -> Self {
        Self {
            seat,
            controller: SearchController::default(),
            history: AcceptedHistory::new(seat),
            lease: None,
            manual_id: 0,
            metrics: SideMetrics::default(),
            diagnostics: diagnostic_limit.map(|limit| Collector::new(limit, seat)),
        }
    }

    pub(super) fn decide(&mut self, observation: &Observation) -> ControllerDecision {
        let started = std::time::Instant::now();
        self.metrics.decisions += 1;
        let decision = self.controller.decide(observation, &self.history);
        let controller_elapsed_nanos =
            u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX);
        if let Some(diagnostics) = &mut self.diagnostics {
            diagnostics.decision(
                observation,
                decision,
                self.controller.last_core_diagnostics_for_test(),
                self.controller.last_continuation_for_test(),
            );
        }
        self.metrics.controller_time_nanos = Some(
            self.metrics
                .controller_time_nanos
                .unwrap_or(0)
                .saturating_add(controller_elapsed_nanos),
        );
        decision
    }

    pub(super) fn finish(
        mut self,
        target: &mut SideMetrics,
    ) -> Option<Vec<super::diagnostics::DecisionDiagnostic>> {
        self.metrics.controller_work =
            Some(self.controller.diagnostics_for_test().combined_work_spent);
        target.movement_admitted = self.metrics.movement_admitted;
        target.bombs_admitted = self.metrics.bombs_admitted;
        target.rejected_actions = self.metrics.rejected_actions;
        target.lease_stops = self.metrics.lease_stops;
        target.fallback_stops = self.metrics.fallback_stops;
        target.refusals = self.metrics.refusals;
        target.decisions = self.metrics.decisions;
        target.controller_work = self.metrics.controller_work;
        target.controller_time_nanos = self.metrics.controller_time_nanos;
        self.diagnostics.map(Collector::finish)
    }

    pub(super) fn apply(
        &mut self,
        driver: &mut Driver,
        decision: ControllerDecision,
        sampled_running_update: u64,
        observed_tick: Tick,
    ) -> Result<(), String> {
        let execution_tick = execution_tick(observed_tick)?;
        let ControllerDecision::Proposal(proposal) = decision else {
            self.metrics.refusals += 1;
            if decision == ControllerDecision::Refusal(ControllerRefusal::WorkExhausted) {
                self.submit_stop(driver, execution_tick, true)?;
            } else if let Some(diagnostics) = &mut self.diagnostics {
                diagnostics.acceptance(false, false);
            }
            return Ok(());
        };
        let lease = MovementLease::new(sampled_running_update, proposal.hold_updates)
            .ok_or_else(|| "search returned invalid league hold".to_owned())?;
        let movement = match proposal.intent.movement {
            MovementIntent::Stop => None,
            MovementIntent::Direction(direction) => Some(direction),
        };
        let epoch = driver.runtime.lifecycle().round_attempt();
        let notice = match driver
            .runtime
            .action(self.seat, epoch, RosterAction::Movement(movement))
        {
            Ok(notice) => notice,
            Err(_) => {
                self.metrics.rejected_actions += 1;
                self.history.record_rejection();
                if let Some(diagnostics) = &mut self.diagnostics {
                    diagnostics.acceptance(false, false);
                }
                return Ok(());
            }
        };
        if let Some(notice) = notice {
            driver.publish(notice);
        }
        self.metrics.movement_admitted += 1;
        let bomb_accepted = self.apply_manual(driver, proposal.intent.manual)?;
        self.history.record_admission(
            execution_tick,
            Some(proposal.intent.movement),
            bomb_accepted,
        );
        self.lease = (proposal.intent.movement != MovementIntent::Stop).then_some(lease);
        if let Some(diagnostics) = &mut self.diagnostics {
            diagnostics.acceptance(true, bomb_accepted);
        }
        Ok(())
    }

    pub(super) fn observe_evaluator(
        &mut self,
        state: &grenadiers_core::game::State,
        events: &[grenadiers_core::game::StepEvent],
    ) {
        if let Some(diagnostics) = &mut self.diagnostics {
            diagnostics.evaluator_step(state, events);
        }
    }

    pub(super) fn service_lease(
        &mut self,
        driver: &mut Driver,
        running_update: u64,
        physical_tick: Tick,
    ) -> Result<(), String> {
        if self
            .lease
            .is_some_and(|lease| lease.stop_due(running_update))
        {
            self.submit_stop(driver, execution_tick(physical_tick)?, false)?;
        }
        Ok(())
    }

    fn apply_manual(
        &mut self,
        driver: &mut Driver,
        manual: Option<ManualIntent>,
    ) -> Result<bool, String> {
        let Some(manual) = manual else {
            return Ok(false);
        };
        self.manual_id = self
            .manual_id
            .checked_add(1)
            .ok_or_else(|| "league search manual id overflow".to_owned())?;
        let action = match manual {
            ManualIntent::Bomb => RosterAction::Bomb(self.manual_id),
            ManualIntent::Equipment => RosterAction::Equipment(self.manual_id),
        };
        let epoch = driver.runtime.lifecycle().round_attempt();
        match driver.runtime.action(self.seat, epoch, action) {
            Ok(notice) => {
                if let Some(notice) = notice {
                    driver.publish(notice);
                }
                self.metrics.bombs_admitted += u64::from(manual == ManualIntent::Bomb);
                Ok(manual == ManualIntent::Bomb)
            }
            Err(_) => {
                self.metrics.rejected_actions += 1;
                Ok(false)
            }
        }
    }

    fn submit_stop(
        &mut self,
        driver: &mut Driver,
        execution_tick: Tick,
        fallback: bool,
    ) -> Result<(), String> {
        let epoch = driver.runtime.lifecycle().round_attempt();
        match driver
            .runtime
            .action(self.seat, epoch, RosterAction::Movement(None))
        {
            Ok(notice) => {
                if let Some(notice) = notice {
                    driver.publish(notice);
                }
                self.metrics.movement_admitted += 1;
                self.metrics.fallback_stops += u64::from(fallback);
                self.metrics.lease_stops += u64::from(!fallback);
                self.history
                    .record_admission(execution_tick, Some(MovementIntent::Stop), false);
                self.lease = None;
                if fallback && let Some(diagnostics) = &mut self.diagnostics {
                    diagnostics.acceptance(true, false);
                }
            }
            Err(_) => {
                self.metrics.rejected_actions += 1;
                self.history.record_rejection();
                if fallback && let Some(diagnostics) = &mut self.diagnostics {
                    diagnostics.acceptance(false, false);
                }
            }
        }
        Ok(())
    }
}
