use grenadiers_core::{
    cpu::{ManualIntent, MovementIntent},
    game::{SeatId, Tick},
};

use super::super::super::super::roster_runtime::RosterAction;
use super::super::super::driver::{Driver, wait_witness::MovementReceipt};
use super::super::{AcceptedHistory, ControllerDecision, ControllerRefusal, MovementLease};
use super::{
    PhaseControlCost, SideMetrics,
    control_cost::{ControlScope, NativeControlKind, measure_diagnostic, measure_native},
    execution_tick,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct ActionAcceptance {
    pub(super) movement_accepted: bool,
    pub(super) bomb_accepted: bool,
    pub(super) movement_receipt: Option<MovementReceipt>,
}

pub(super) struct HumanActionBoundary {
    seat: SeatId,
    history: AcceptedHistory,
    lease: Option<MovementLease>,
    manual_id: u32,
    control_clock: fn() -> std::time::Instant,
}

impl HumanActionBoundary {
    pub(super) fn new(seat: SeatId) -> Self {
        Self {
            seat,
            history: AcceptedHistory::new(seat),
            lease: None,
            manual_id: 0,
            control_clock: std::time::Instant::now,
        }
    }

    pub(super) const fn history(&self) -> &AcceptedHistory {
        &self.history
    }

    pub(super) fn apply(
        &mut self,
        driver: &mut Driver,
        decision: ControllerDecision,
        sampled_running_update: u64,
        observed_tick: Tick,
        metrics: &mut SideMetrics,
        cost: Option<&mut PhaseControlCost>,
    ) -> Result<ActionAcceptance, String> {
        let mut scope = cost.map(|cost| ControlScope::new(cost, self.control_clock));
        let result = (|| {
            let execution_tick = execution_tick(observed_tick)?;
            let ControllerDecision::Proposal(proposal) = decision else {
                metrics.refusals += 1;
                if decision == ControllerDecision::Refusal(ControllerRefusal::WorkExhausted) {
                    return self.submit_stop(driver, execution_tick, true, metrics, &mut scope);
                }
                return Ok(ActionAcceptance::default());
            };
            let lease = MovementLease::new(sampled_running_update, proposal.hold_updates)
                .ok_or_else(|| "search returned invalid league hold".to_owned())?;
            let movement = match proposal.intent.movement {
                MovementIntent::Stop => None,
                MovementIntent::Direction(direction) => Some(direction),
            };
            let epoch = driver.runtime.lifecycle().round_attempt();
            let notice = match measure_native(&mut scope, NativeControlKind::Action, || {
                driver
                    .runtime
                    .action(self.seat, epoch, RosterAction::Movement(movement))
            }) {
                Ok(notice) => notice,
                Err(_) => {
                    metrics.rejected_actions += 1;
                    self.history.record_rejection();
                    return Ok(ActionAcceptance::default());
                }
            };
            let movement_receipt = measure_diagnostic(&mut scope, || {
                driver
                    .register_accepted_movement_for_experiment(self.seat, proposal.intent.movement)
            });
            if let Some(notice) = notice {
                measure_native(&mut scope, NativeControlKind::Publication, || {
                    driver.publish(notice);
                });
            }
            metrics.movement_admitted += 1;
            let bomb_accepted =
                self.apply_manual(driver, proposal.intent.manual, metrics, &mut scope)?;
            self.history.record_admission(
                execution_tick,
                Some(proposal.intent.movement),
                bomb_accepted,
            );
            self.lease = (proposal.intent.movement != MovementIntent::Stop).then_some(lease);
            Ok(ActionAcceptance {
                movement_accepted: true,
                bomb_accepted,
                movement_receipt,
            })
        })();
        if let Some(scope) = scope {
            scope.finish(result.is_err());
        }
        result
    }

    pub(super) fn service_lease(
        &mut self,
        driver: &mut Driver,
        running_update: u64,
        physical_tick: Tick,
        metrics: &mut SideMetrics,
        cost: Option<&mut PhaseControlCost>,
    ) -> Result<(), String> {
        let mut scope = cost.map(|cost| ControlScope::new(cost, self.control_clock));
        let result = (|| {
            if self
                .lease
                .is_some_and(|lease| lease.stop_due(running_update))
            {
                self.submit_stop(
                    driver,
                    execution_tick(physical_tick)?,
                    false,
                    metrics,
                    &mut scope,
                )?;
            }
            Ok(())
        })();
        if let Some(scope) = scope {
            scope.finish(result.is_err());
        }
        result
    }

    fn apply_manual(
        &mut self,
        driver: &mut Driver,
        manual: Option<ManualIntent>,
        metrics: &mut SideMetrics,
        scope: &mut Option<ControlScope<'_>>,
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
        match measure_native(scope, NativeControlKind::Action, || {
            driver.runtime.action(self.seat, epoch, action)
        }) {
            Ok(notice) => {
                if let Some(notice) = notice {
                    measure_native(scope, NativeControlKind::Publication, || {
                        driver.publish(notice);
                    });
                }
                metrics.bombs_admitted += u64::from(manual == ManualIntent::Bomb);
                Ok(manual == ManualIntent::Bomb)
            }
            Err(_) => {
                metrics.rejected_actions += 1;
                Ok(false)
            }
        }
    }

    fn submit_stop(
        &mut self,
        driver: &mut Driver,
        execution_tick: Tick,
        fallback: bool,
        metrics: &mut SideMetrics,
        scope: &mut Option<ControlScope<'_>>,
    ) -> Result<ActionAcceptance, String> {
        let epoch = driver.runtime.lifecycle().round_attempt();
        match measure_native(scope, NativeControlKind::Action, || {
            driver
                .runtime
                .action(self.seat, epoch, RosterAction::Movement(None))
        }) {
            Ok(notice) => {
                let movement_receipt = measure_diagnostic(scope, || {
                    driver
                        .register_accepted_movement_for_experiment(self.seat, MovementIntent::Stop)
                });
                if let Some(notice) = notice {
                    measure_native(scope, NativeControlKind::Publication, || {
                        driver.publish(notice);
                    });
                }
                metrics.movement_admitted += 1;
                metrics.fallback_stops += u64::from(fallback);
                metrics.lease_stops += u64::from(!fallback);
                self.history
                    .record_admission(execution_tick, Some(MovementIntent::Stop), false);
                self.lease = None;
                Ok(ActionAcceptance {
                    movement_accepted: true,
                    bomb_accepted: false,
                    movement_receipt,
                })
            }
            Err(_) => {
                metrics.rejected_actions += 1;
                self.history.record_rejection();
                Ok(ActionAcceptance::default())
            }
        }
    }

    #[cfg(test)]
    pub(super) fn set_control_clock_for_test(&mut self, clock: fn() -> std::time::Instant) {
        self.control_clock = clock;
    }
}

#[cfg(test)]
#[path = "cpu_challenger_league_input_control_tests.rs"]
mod control_tests;
