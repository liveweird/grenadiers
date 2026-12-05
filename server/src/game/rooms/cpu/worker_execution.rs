use std::sync::atomic::Ordering;

use grenadiers_core::cpu::{WorkBudget, survival::WORK_ALLOWANCE};

#[cfg(all(test, feature = "cpu-experiments"))]
use super::cost::{Attribution, ExecutionProbe, WorkerCostLedger};
use super::{JobStatus, PlanJob, PlanResult, WorkerPlan};
#[cfg(test)]
use super::{PlannedResultWitness, PlanningBasis, PumpReport};

type ExecutionResult = (
    JobStatus,
    u32,
    Option<grenadiers_core::cpu::Intent>,
    Option<std::time::Duration>,
);

pub(super) fn execute_job(
    job: PlanJob,
    measure: bool,
    #[cfg(test)] inspect: Option<&mut dyn FnMut(PlannedResultWitness<'_>)>,
    #[cfg(all(test, feature = "cpu-experiments"))] ledger: Option<
        &std::sync::Mutex<Option<WorkerCostLedger>>,
    >,
) -> ExecutionResult {
    #[cfg(all(test, feature = "cpu-experiments"))]
    let attribution = Attribution::from_job(&job);
    #[cfg(all(test, feature = "cpu-experiments"))]
    let mut probe = ledger.map(|ledger| ExecutionProbe::start(ledger, attribution));
    let result = execute_job_inner(
        job,
        measure,
        #[cfg(test)]
        inspect,
        #[cfg(all(test, feature = "cpu-experiments"))]
        probe.as_mut(),
    );
    #[cfg(all(test, feature = "cpu-experiments"))]
    if let Some(probe) = probe {
        probe.finish(result.0);
    }
    result
}

fn execute_job_inner(
    mut job: PlanJob,
    measure: bool,
    #[cfg(test)] inspect: Option<&mut dyn FnMut(PlannedResultWitness<'_>)>,
    #[cfg(all(test, feature = "cpu-experiments"))] mut cost: Option<&mut ExecutionProbe<'_>>,
) -> ExecutionResult {
    if !job.live.load(Ordering::Acquire) {
        return (JobStatus::CancelledBeforePlan, 0, None, None);
    }
    let mut work = WorkBudget::new(WORK_ALLOWANCE);
    #[cfg(all(test, feature = "cpu-experiments"))]
    let preparation_started = cost.as_ref().and_then(|probe| probe.exclusion_started());
    #[cfg(test)]
    let rng_draws_before = job.rng.draws();
    #[cfg(test)]
    let rng_before = job.rng.clone();
    #[cfg(all(test, feature = "cpu-experiments"))]
    if let Some(probe) = cost.as_mut() {
        probe.finish_preparation(preparation_started);
    }
    let started = measure.then(std::time::Instant::now);
    let planned = super::plan::plan(&mut job, &mut work);
    let Ok(outcome) = planned else {
        return (
            JobStatus::Failed,
            work.spent(),
            None,
            started.map(|value| value.elapsed()),
        );
    };
    #[cfg(test)]
    if let Some(inspect) = inspect {
        #[cfg(all(test, feature = "cpu-experiments"))]
        let callback_started = cost.as_ref().and_then(|probe| probe.exclusion_started());
        let (plan, has_contact) = match &outcome {
            WorkerPlan::Ordinary { plan, contact } => (Some(plan.as_ref()), contact.is_some()),
            WorkerPlan::Continuation(_)
            | WorkerPlan::TeleporterStep(_)
            | WorkerPlan::NoReplacement => (None, false),
        };
        inspect(PlannedResultWitness {
            basis: PlanningBasis {
                policy: &job.policy,
                observation: &job.observation,
                memory: &job.memory,
                hazard_memory: &job.hazard_memory,
                settled_stop_tick: job.settled_stop_tick,
                rng: &job.rng,
                escape_origin: job.escape_origin.as_ref(),
            },
            rng_before: &rng_before,
            plan,
            has_contact,
            work_spent: work.spent(),
            rng_draws_before,
            rng_draws_after: job.rng.draws(),
        });
        #[cfg(all(test, feature = "cpu-experiments"))]
        if let Some(probe) = cost.as_mut() {
            probe.finish_callback(callback_started);
        }
    }
    let planner_time = started.map(|value| value.elapsed());
    let intent = match &outcome {
        WorkerPlan::Ordinary { plan, .. } => Some(plan.control.intent),
        WorkerPlan::Continuation(_) | WorkerPlan::TeleporterStep(_) | WorkerPlan::NoReplacement => {
            None
        }
    };
    let escape_origin = job.escape_origin;
    if !job.live.load(Ordering::Acquire) {
        return (
            JobStatus::CancelledAfterPlan,
            work.spent(),
            intent,
            planner_time,
        );
    }
    let status = match job.result.try_send(PlanResult {
        outcome,
        basis: job.observation,
        rng: job.rng,
        escape_origin,
    }) {
        Ok(()) => JobStatus::Delivered,
        Err(std::sync::mpsc::TrySendError::Full(returned)) => {
            drop(returned);
            JobStatus::DroppedFull
        }
        Err(std::sync::mpsc::TrySendError::Disconnected(returned)) => {
            drop(returned);
            JobStatus::DroppedDisconnected
        }
    };
    (status, work.spent(), intent, planner_time)
}

#[cfg(test)]
pub(super) fn record(report: &mut PumpReport, result: ExecutionResult) {
    let (status, spent, intent, planner_time) = result;
    report.dequeued += 1;
    report.planner_times.extend(planner_time);
    match status {
        JobStatus::Delivered => report.delivered += 1,
        JobStatus::CancelledBeforePlan | JobStatus::CancelledAfterPlan => report.cancelled += 1,
        JobStatus::Failed => report.failed += 1,
        JobStatus::DroppedFull | JobStatus::DroppedDisconnected => report.dropped += 1,
    }
    report.work.push(spent);
    report.planned_intents_by_job.push(intent);
    report.planned_intents.extend(intent);
}
