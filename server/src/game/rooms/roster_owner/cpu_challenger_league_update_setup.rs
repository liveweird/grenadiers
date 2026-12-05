use std::time::Instant;

use super::super::super::super::cpu::{CpuPlanner, PumpReport, WorkerCostSnapshot};
use super::super::super::driver::Driver;
use super::super::super::driver::authentic_cost::AuthenticCostSnapshot;
use super::{
    LeagueCase, SideMetrics,
    control_report::LaboratoryCostRouting,
    reactive_side::ReactiveSide,
    search_side::SearchSide,
    update_collector::{CollectorInputs, UpdateCostCollector},
    update_collector_finish::FinalAuthorities,
    update_series::UpdateCostReport,
};

#[derive(Default)]
pub(super) struct UpdateCollection(Option<UpdateCostCollector>);

pub(super) type FinalCosts<'a> = (
    Option<AuthenticCostSnapshot>,
    Option<WorkerCostSnapshot>,
    Option<WorkerCostSnapshot>,
    Option<WorkerCostSnapshot>,
    &'a PumpReport,
    &'a [SideMetrics; 2],
);

impl UpdateCollection {
    pub(super) fn new<'a>(
        enabled: bool,
        case: LeagueCase,
        update_cap: u64,
        inputs: impl FnOnce() -> CollectorInputs<'a>,
    ) -> Result<Self, String> {
        if !enabled {
            return Ok(Self::default());
        }
        let started = Instant::now();
        let snapshot = inputs();
        UpdateCostCollector::new_started(started, case, update_cap, snapshot)
            .map(|collector| Self(Some(collector)))
            .map_err(|error| format!("initialize league update cost: {error:?}"))
    }

    pub(super) fn sample<'a>(&mut self, inputs: impl FnOnce() -> CollectorInputs<'a>) {
        if let Some(collector) = self.0.as_mut() {
            let started = Instant::now();
            let snapshot = inputs();
            collector.sample_started(started, snapshot);
        }
    }

    pub(super) fn finish(
        self,
        running_updates: u64,
        (running_authentic, setup_worker, running_worker, terminal_worker, queue, sides): FinalCosts<'_>,
    ) -> Result<Option<UpdateCostReport>, String> {
        self.0
            .map(|collector| {
                collector.finish_reconciled(
                    running_updates,
                    FinalAuthorities {
                        running_authentic,
                        setup_worker,
                        running_worker,
                        terminal_worker,
                        queue,
                        final_legacy: finalized_legacy(sides),
                    },
                )
            })
            .transpose()
            .map_err(|error| format!("finalize league update cost: {error:?}"))
    }
}

fn finalized_legacy(sides: &[SideMetrics; 2]) -> [(u64, u64); 4] {
    let mut result = [(0, 0); 4];
    for (index, side) in sides.iter().enumerate() {
        result[index] = (side.controller_time_nanos.unwrap_or(0), side.decisions);
    }
    result
}

pub(super) fn inputs<'a>(
    driver: &Driver,
    planner: &CpuPlanner,
    costs: &'a LaboratoryCostRouting,
    search: Option<&SearchSide>,
    reactive: Option<&ReactiveSide>,
) -> CollectorInputs<'a> {
    let mut decisions = [(0, 0); 4];
    if let Some(side) = search {
        decisions[side.seat().index()] = (
            side.metrics.controller_time_nanos.unwrap_or(0),
            side.metrics.decisions,
        );
    }
    if let Some(side) = reactive {
        decisions[side.seat().index()] = (
            side.metrics.controller_time_nanos.unwrap_or(0),
            side.metrics.decisions,
        );
    }
    CollectorInputs {
        authentic: driver.snapshot_authentic_cost_for_experiment(),
        worker: planner.snapshot_worker_cost_for_experiment(),
        laboratory_projection: costs.projection.as_ref(),
        laboratory_control: costs.control.as_ref(),
        laboratory_decisions: decisions,
    }
}
