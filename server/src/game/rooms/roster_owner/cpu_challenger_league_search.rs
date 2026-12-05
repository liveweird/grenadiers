use grenadiers_core::{
    cpu::{
        MovementIntent, Observation,
        experimental::{CommandPhase, Diagnostics, RenewalDiagnostic, SelectionKind},
        survival::FiniteStopAuthority,
    },
    game::{SeatId, Tick},
};

use super::super::super::driver::{
    Driver,
    wait_witness::{MovementReceipt, WaitWitnessSource},
};
use super::super::{ChallengerController, ControllerDecision, search::SearchController};
use super::{
    PhaseControlCost, SideMetrics, diagnostics::Collector, input::HumanActionBoundary,
    program::SearchProgramDiagnostics,
};

pub(super) struct SearchSide {
    controller: SearchController,
    boundary: HumanActionBoundary,
    program_diagnostics: SearchProgramDiagnostics,
    pub(super) metrics: SideMetrics,
    diagnostics: Option<Collector>,
}

impl SearchSide {
    pub(super) fn new(seat: SeatId, diagnostic_limit: Option<usize>) -> Self {
        Self {
            controller: SearchController::default(),
            boundary: HumanActionBoundary::new(seat),
            program_diagnostics: SearchProgramDiagnostics::default(),
            metrics: SideMetrics::default(),
            diagnostics: diagnostic_limit.map(|limit| Collector::new(limit, seat)),
        }
    }

    pub(super) fn decide(&mut self, observation: &Observation) -> ControllerDecision {
        let started = std::time::Instant::now();
        self.metrics.decisions += 1;
        let decision = self.controller.decide(observation, self.boundary.history());
        let controller_elapsed_nanos =
            u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX);
        self.metrics.controller_time_nanos = Some(
            self.metrics
                .controller_time_nanos
                .unwrap_or(0)
                .saturating_add(controller_elapsed_nanos),
        );
        let core = self.controller.last_core_diagnostics_for_test();
        self.program_diagnostics.record(core);
        if let Some(diagnostics) = &mut self.diagnostics {
            diagnostics.decision(
                observation,
                decision,
                core,
                self.controller.last_continuation_for_test(),
            );
        }
        decision
    }

    pub(super) fn seat(&self) -> SeatId {
        self.boundary.history().seat()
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
        target.search_program_diagnostics = Some(self.program_diagnostics);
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
        control_cost: Option<&mut PhaseControlCost>,
    ) -> Result<(), String> {
        let acceptance = self.boundary.apply(
            driver,
            decision,
            sampled_running_update,
            observed_tick,
            &mut self.metrics,
            control_cost,
        )?;
        if let Some(receipt) = acceptance.movement_receipt
            && let Some(authority) = retained_wait_authority(
                decision,
                self.controller.last_core_diagnostics_for_test(),
                receipt,
                observed_tick,
            )
        {
            let _ = driver.annotate_wait_witness_for_experiment(
                receipt,
                authority,
                WaitWitnessSource::SearchRetainedTail,
            );
        }
        if let Some(diagnostics) = &mut self.diagnostics {
            diagnostics.acceptance(acceptance.movement_accepted, acceptance.bomb_accepted);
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
}

pub(super) fn retained_wait_authority(
    decision: ControllerDecision,
    diagnostics: Option<Diagnostics>,
    receipt: MovementReceipt,
    validated_at: Tick,
) -> Option<FiniteStopAuthority> {
    let ControllerDecision::Proposal(proposal) = decision else {
        return None;
    };
    let diagnostics = diagnostics?;
    let selected = diagnostics.selected?;
    if diagnostics.renewal != RenewalDiagnostic::Accepted
        || selected.kind != SelectionKind::RetainedEscape
        || selected.command_phase != Some(CommandPhase::StopTail)
        || selected.movement != MovementIntent::Stop
        || proposal.intent.movement != MovementIntent::Stop
        || receipt.movement != MovementIntent::Stop
        || selected.execution_tick.0 != receipt.admission_tick.0.checked_add(1)?
    {
        return None;
    }
    let hold_last = selected
        .execution_tick
        .0
        .checked_add(u64::from(proposal.hold_updates).checked_sub(1)?)
        .map(Tick)?;
    let retire_last = selected.retire_at?.0.checked_sub(1).map(Tick)?;
    let last_update = hold_last.min(retire_last);
    (selected.execution_tick <= last_update).then_some(FiniteStopAuthority {
        first_update: selected.execution_tick,
        last_update,
        validated_at,
    })
}
