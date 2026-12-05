use std::{
    cell::RefCell,
    collections::VecDeque,
    sync::{Mutex, OnceLock},
    time::Instant,
};

use grenadiers_core::{
    game::SeatId,
    room::{CpuPolicy, CpuProfile},
};
use serde::Serialize;

use super::{JobStatus, PlanJob, PlannerInner};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms) struct SuccessfulDequeueCost {
    pub elapsed_nanos: u64,
    pub jobs: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms) struct WorkerExecutionCost {
    pub gross_nanos: u64,
    pub excluded_nanos: u64,
    pub elapsed_nanos: u64,
    pub jobs: u64,
    pub delivered: u64,
    pub cancelled_before_plan: u64,
    pub cancelled_after_plan: u64,
    pub failed: u64,
    pub dropped_full: u64,
    pub dropped_disconnected: u64,
    pub diagnostic_preparations: u64,
    pub witness_callbacks: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms) struct SeatWorkerCost {
    pub dequeue: SuccessfulDequeueCost,
    pub execution: WorkerExecutionCost,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::game::rooms) struct WorkerCostSnapshot {
    pub profiles: [Option<CpuProfile>; 4],
    pub seats: [SeatWorkerCost; 4],
    pub unattributed: SeatWorkerCost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::game::rooms) struct WorkerOrigin {
    pub(in crate::game::rooms) seat: SeatId,
    pub(in crate::game::rooms) profile: CpuProfile,
}

#[derive(Clone, Copy)]
pub(super) struct Attribution {
    origin: Option<WorkerOrigin>,
    recipient: SeatId,
}

impl Attribution {
    pub(super) fn from_job(job: &PlanJob) -> Self {
        Self {
            origin: job.origin,
            recipient: job.observation.parts().recipient,
        }
    }
}

pub(super) struct WorkerCostLedger {
    snapshot: WorkerCostSnapshot,
}

impl WorkerCostLedger {
    fn new(profiles: [Option<CpuProfile>; 4]) -> Self {
        Self {
            snapshot: WorkerCostSnapshot {
                profiles,
                ..WorkerCostSnapshot::default()
            },
        }
    }

    fn bucket(&mut self, attribution: Attribution) -> &mut SeatWorkerCost {
        let Some(origin) = attribution.origin else {
            return &mut self.snapshot.unattributed;
        };
        let index = origin.seat.index();
        if origin.seat == attribution.recipient
            && self.snapshot.profiles[index] == Some(origin.profile)
        {
            &mut self.snapshot.seats[index]
        } else {
            &mut self.snapshot.unattributed
        }
    }

    fn take(&mut self) -> WorkerCostSnapshot {
        let profiles = self.snapshot.profiles;
        std::mem::replace(
            &mut self.snapshot,
            WorkerCostSnapshot {
                profiles,
                ..WorkerCostSnapshot::default()
            },
        )
    }

    fn snapshot(&self) -> Option<WorkerCostSnapshot> {
        let complete = self
            .snapshot
            .seats
            .iter()
            .chain(std::iter::once(&self.snapshot.unattributed))
            .all(|cost| cost.dequeue.jobs == cost.execution.jobs);
        complete.then_some(self.snapshot)
    }
}

pub(super) struct DequeueProbe<'a> {
    ledger: &'a Mutex<Option<WorkerCostLedger>>,
    started: Option<u64>,
}

impl<'a> DequeueProbe<'a> {
    pub(super) fn start(ledger: &'a Mutex<Option<WorkerCostLedger>>) -> Self {
        let enabled = ledger
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .is_some();
        Self {
            ledger,
            started: enabled.then(worker_cost_now),
        }
    }

    pub(super) fn successful(self, job: &PlanJob) {
        let Some(started) = self.started else {
            return;
        };
        let elapsed = worker_cost_now().saturating_sub(started);
        let attribution = Attribution::from_job(job);
        let mut guard = self
            .ledger
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let Some(ledger) = guard.as_mut() else {
            return;
        };
        let cost = &mut ledger.bucket(attribution).dequeue;
        cost.elapsed_nanos = cost.elapsed_nanos.saturating_add(elapsed);
        cost.jobs = cost.jobs.saturating_add(1);
    }
}

pub(super) struct ExecutionProbe<'a> {
    ledger: &'a Mutex<Option<WorkerCostLedger>>,
    attribution: Attribution,
    started: Option<u64>,
    excluded_nanos: u64,
    diagnostic_preparations: u64,
    witness_callbacks: u64,
}

impl<'a> ExecutionProbe<'a> {
    pub(super) fn start(
        ledger: &'a Mutex<Option<WorkerCostLedger>>,
        attribution: Attribution,
    ) -> Self {
        let enabled = ledger
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .is_some();
        Self {
            ledger,
            attribution,
            started: enabled.then(worker_cost_now),
            excluded_nanos: 0,
            diagnostic_preparations: 0,
            witness_callbacks: 0,
        }
    }

    pub(super) fn exclusion_started(&self) -> Option<u64> {
        self.started.map(|_| worker_cost_now())
    }

    pub(super) fn finish_preparation(&mut self, started: Option<u64>) {
        self.finish_exclusion(started);
        if self.started.is_some() {
            self.diagnostic_preparations += 1;
        }
    }

    pub(super) fn finish_callback(&mut self, started: Option<u64>) {
        self.finish_exclusion(started);
        if self.started.is_some() {
            self.witness_callbacks += 1;
        }
    }

    fn finish_exclusion(&mut self, started: Option<u64>) {
        if let Some(started) = started {
            self.excluded_nanos = self
                .excluded_nanos
                .saturating_add(worker_cost_now().saturating_sub(started));
        }
    }

    pub(super) fn finish(self, status: JobStatus) {
        let Some(started) = self.started else {
            return;
        };
        let gross_nanos = worker_cost_now().saturating_sub(started);
        let mut guard = self
            .ledger
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let Some(ledger) = guard.as_mut() else {
            return;
        };
        let cost = &mut ledger.bucket(self.attribution).execution;
        cost.gross_nanos = cost.gross_nanos.saturating_add(gross_nanos);
        cost.excluded_nanos = cost.excluded_nanos.saturating_add(self.excluded_nanos);
        cost.elapsed_nanos = cost
            .elapsed_nanos
            .saturating_add(gross_nanos.saturating_sub(self.excluded_nanos));
        cost.jobs = cost.jobs.saturating_add(1);
        cost.diagnostic_preparations = cost
            .diagnostic_preparations
            .saturating_add(self.diagnostic_preparations);
        cost.witness_callbacks = cost
            .witness_callbacks
            .saturating_add(self.witness_callbacks);
        match status {
            JobStatus::Delivered => cost.delivered += 1,
            JobStatus::CancelledBeforePlan => cost.cancelled_before_plan += 1,
            JobStatus::CancelledAfterPlan => cost.cancelled_after_plan += 1,
            JobStatus::Failed => cost.failed += 1,
            JobStatus::DroppedFull => cost.dropped_full += 1,
            JobStatus::DroppedDisconnected => cost.dropped_disconnected += 1,
        }
    }
}

impl PlannerInner {
    pub(super) fn enable_worker_cost(&self, profiles: [Option<CpuProfile>; 4]) -> Result<(), ()> {
        if !self
            .workers
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .is_empty()
            || !profiles.iter().any(Option::is_some)
            || profiles.iter().flatten().any(|profile| {
                !matches!(
                    profile.policy,
                    CpuPolicy::UtilityV62 | CpuPolicy::UtilityV70
                ) || (*profile != CpuProfile::RECOVERY_V62_STANDARD
                    && *profile != CpuProfile::HARD_V70)
            })
        {
            return Err(());
        }
        let mut ledger = self
            .worker_cost
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if ledger.is_some() {
            return Err(());
        }
        *ledger = Some(WorkerCostLedger::new(profiles));
        Ok(())
    }

    pub(super) fn take_worker_cost(&self) -> Option<WorkerCostSnapshot> {
        self.worker_cost
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .as_mut()
            .map(WorkerCostLedger::take)
    }

    pub(super) fn snapshot_worker_cost(&self) -> Option<WorkerCostSnapshot> {
        // This rejects a visible partial bucket, but cannot prove that a worker
        // is not between dequeue and execution. Callers must snapshot only at
        // the zero-worker harness's quiescent, sole-thread pump boundaries.
        self.worker_cost
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .as_ref()
            .and_then(WorkerCostLedger::snapshot)
    }

    pub(super) fn disable_worker_cost(&self) -> Option<WorkerCostSnapshot> {
        self.worker_cost
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .take()
            .map(|mut ledger| ledger.take())
    }
}

pub(in crate::game::rooms::cpu) struct ClockStep {
    pub(in crate::game::rooms::cpu) nanos: u64,
    pub(in crate::game::rooms::cpu) hook: Option<Box<dyn FnOnce()>>,
}

thread_local! {
    static TEST_CLOCK: RefCell<VecDeque<ClockStep>> = const { RefCell::new(VecDeque::new()) };
}

pub(in crate::game::rooms::cpu) fn install_worker_cost_clock_for_test(values: &[u64]) -> usize {
    TEST_CLOCK.with(|clock| {
        let mut clock = clock.borrow_mut();
        let remaining = clock.len();
        *clock = values
            .iter()
            .copied()
            .map(|nanos| ClockStep { nanos, hook: None })
            .collect();
        remaining
    })
}

pub(in crate::game::rooms::cpu) fn install_worker_cost_clock_steps_for_test(
    values: Vec<ClockStep>,
) -> usize {
    TEST_CLOCK.with(|clock| {
        let mut clock = clock.borrow_mut();
        let remaining = clock.len();
        *clock = values.into();
        remaining
    })
}

fn worker_cost_now() -> u64 {
    if let Some(mut step) = TEST_CLOCK.with(|clock| clock.borrow_mut().pop_front()) {
        if let Some(hook) = step.hook.take() {
            hook();
        }
        return step.nanos;
    }
    static ORIGIN: OnceLock<Instant> = OnceLock::new();
    let nanos = ORIGIN.get_or_init(Instant::now).elapsed().as_nanos();
    u64::try_from(nanos).unwrap_or(u64::MAX)
}

#[cfg(test)]
#[path = "worker_snapshot_cost_tests.rs"]
mod snapshot_tests;
