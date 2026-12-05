use std::time::Instant;

use super::{
    update_collector::{CollectionError, UpdateCostCollector},
    update_collector_snapshot::nanos,
    update_reconcile::{self, ReconcileSnapshots},
    update_series::UpdateCostReport,
};
use crate::game::rooms::{
    cpu::{PumpReport, WorkerCostSnapshot},
    roster_owner::driver::authentic_cost::AuthenticCostSnapshot,
};

pub(super) struct FinalAuthorities<'a> {
    pub running_authentic: Option<AuthenticCostSnapshot>,
    pub setup_worker: Option<WorkerCostSnapshot>,
    pub running_worker: Option<WorkerCostSnapshot>,
    pub terminal_worker: Option<WorkerCostSnapshot>,
    pub queue: &'a PumpReport,
    pub final_legacy: [(u64, u64); 4],
}

impl UpdateCostCollector {
    pub(super) fn finish(self, running_updates: u64) -> Result<UpdateCostReport, CollectionError> {
        self.finish_inner(running_updates, None)
    }

    pub(super) fn finish_reconciled(
        self,
        running_updates: u64,
        authorities: FinalAuthorities<'_>,
    ) -> Result<UpdateCostReport, CollectionError> {
        let snapshots = ReconcileSnapshots {
            collected_authentic: self.previous_authentic,
            running_authentic: authorities.running_authentic,
            setup_worker: authorities.setup_worker,
            collected_worker: self.previous_worker,
            running_worker: authorities.running_worker,
            terminal_worker: authorities.terminal_worker,
            running_lab: self.previous_lab,
            final_legacy: authorities.final_legacy,
            queue: authorities.queue,
        };
        self.finish_inner(running_updates, Some(snapshots))
    }

    fn finish_inner(
        mut self,
        running_updates: u64,
        snapshots: Option<ReconcileSnapshots<'_>>,
    ) -> Result<UpdateCostReport, CollectionError> {
        if let Some(error) = self.error {
            return Err(error);
        }
        if self.overhead.sample_calls != running_updates {
            return Err(CollectionError::RunningUpdateMismatch);
        }
        let started = Instant::now();
        if let Some(snapshots) = snapshots {
            update_reconcile::reconcile(
                &self.seats,
                self.unattributed_worker.as_ref(),
                snapshots,
                running_updates,
            )?;
        }
        let mut scratch = Vec::new();
        for row in &mut self.seats {
            for series in &mut row.phases {
                series.summarize(&mut scratch)?;
            }
        }
        if let Some(worker) = &mut self.unattributed_worker {
            worker.dequeue.summarize(&mut scratch)?;
            worker.execution.summarize(&mut scratch)?;
        }
        self.overhead.aggregation_nanos = nanos(started.elapsed().as_nanos())?;
        let attribution_complete = self.unattributed_worker.as_ref().is_none_or(|worker| {
            worker.dequeue.summary.event_count == 0 && worker.execution.summary.event_count == 0
        });
        Ok(UpdateCostReport::new(
            running_updates,
            attribution_complete,
            self.overhead,
            self.seats,
            self.unattributed_worker,
        ))
    }
}
