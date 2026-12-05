use std::sync::{
    Arc, Mutex,
    atomic::AtomicBool,
    mpsc::{Receiver, SyncSender, TrySendError, sync_channel},
};
use std::thread::{self, JoinHandle};

use grenadiers_core::cpu::{
    CpuRng, Observation,
    forecast::ObservedHazardMemory,
    policy::UtilityMemory,
    routing::ContinuationCertificate,
    survival::{PlantEscapeOrigin, SurvivalPlan, TerminalRefugeHandoff},
};
use grenadiers_core::game::Tick;
use grenadiers_core::room::CpuPolicy;
const WORKERS: usize = 2;
const QUEUE_CAPACITY: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum JobStatus {
    Delivered,
    CancelledBeforePlan,
    CancelledAfterPlan,
    Failed,
    DroppedFull,
    DroppedDisconnected,
}

#[cfg(test)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::game::rooms) struct PumpReport {
    pub(in crate::game::rooms) dequeued: usize,
    pub(in crate::game::rooms) delivered: usize,
    pub(in crate::game::rooms) cancelled: usize,
    pub(in crate::game::rooms) failed: usize,
    pub(in crate::game::rooms) dropped: usize,
    pub(in crate::game::rooms) work: Vec<u32>,
    pub(in crate::game::rooms) planned_intents: Vec<grenadiers_core::cpu::Intent>,
    pub(in crate::game::rooms) planned_intents_by_job: Vec<Option<grenadiers_core::cpu::Intent>>,
    pub(in crate::game::rooms) planner_times: Vec<std::time::Duration>,
}

#[cfg(test)]
pub(in crate::game::rooms) struct PlanningBasis<'a> {
    pub policy: &'a CpuPolicy,
    pub observation: &'a Observation,
    pub memory: &'a UtilityMemory,
    pub hazard_memory: &'a ObservedHazardMemory,
    pub settled_stop_tick: Tick,
    pub rng: &'a CpuRng,
    pub escape_origin: Option<&'a PlantEscapeOrigin>,
}

#[cfg(test)]
pub(in crate::game::rooms) struct PlannedResultWitness<'a> {
    pub basis: PlanningBasis<'a>,
    pub rng_before: &'a CpuRng,
    pub plan: Option<&'a grenadiers_core::cpu::survival::SurvivalPlan>,
    pub has_contact: bool,
    pub work_spent: u32,
    pub rng_draws_before: u64,
    pub rng_draws_after: u64,
}

pub(super) enum WorkerPlan {
    Ordinary {
        plan: Box<SurvivalPlan>,
        contact: Option<grenadiers_core::cpu::MobContactLease>,
    },
    Continuation(Box<ContinuationCertificate>),
    TeleporterStep(Box<grenadiers_core::cpu::survival::TeleporterStepPlan>),
    NoReplacement,
}

pub(super) struct PlanResult {
    pub(super) outcome: WorkerPlan,
    pub(super) basis: Observation,
    pub(super) rng: CpuRng,
    pub(super) escape_origin: Option<PlantEscapeOrigin>,
}

#[cfg(test)]
impl PlanResult {
    pub(super) fn ordinary(&self) -> &SurvivalPlan {
        match &self.outcome {
            WorkerPlan::Ordinary { plan, .. } => plan.as_ref(),
            WorkerPlan::Continuation(_) => panic!("expected ordinary worker result"),
            WorkerPlan::TeleporterStep(_) => panic!("expected ordinary worker result"),
            WorkerPlan::NoReplacement => panic!("expected ordinary worker result"),
        }
    }

    pub(super) fn ordinary_mut(&mut self) -> &mut SurvivalPlan {
        match &mut self.outcome {
            WorkerPlan::Ordinary { plan, .. } => plan.as_mut(),
            WorkerPlan::Continuation(_) => panic!("expected ordinary worker result"),
            WorkerPlan::TeleporterStep(_) => panic!("expected ordinary worker result"),
            WorkerPlan::NoReplacement => panic!("expected ordinary worker result"),
        }
    }
}

pub(super) struct PlanJob {
    #[cfg(all(test, feature = "cpu-experiments"))]
    pub(super) origin: Option<WorkerOrigin>,
    pub(super) policy: CpuPolicy,
    pub(super) observation: Observation,
    pub(super) memory: UtilityMemory,
    pub(super) hazard_memory: ObservedHazardMemory,
    pub(super) settled_stop_tick: Tick,
    pub(super) rng: CpuRng,
    pub(super) escape_origin: Option<PlantEscapeOrigin>,
    pub(super) refuge_handoff: Option<TerminalRefugeHandoff>,
    pub(super) live: Arc<AtomicBool>,
    pub(super) result: SyncSender<PlanResult>,
}

struct PlannerInner {
    sender: Mutex<Option<SyncSender<PlanJob>>>,
    workers: Mutex<Vec<JoinHandle<()>>>,
    _receiver: Arc<Mutex<Receiver<PlanJob>>>,
    #[cfg(test)]
    trace: Arc<Mutex<PumpReport>>,
    #[cfg(all(test, feature = "cpu-experiments"))]
    worker_cost: Mutex<Option<WorkerCostLedger>>,
}

impl Drop for PlannerInner {
    fn drop(&mut self) {
        self.sender.get_mut().ok().and_then(Option::take);
        if let Ok(workers) = self.workers.get_mut() {
            for worker in workers.drain(..) {
                let _ = worker.join();
            }
        }
    }
}

#[derive(Clone)]
pub(in crate::game::rooms) struct CpuPlanner {
    inner: Arc<PlannerInner>,
}

impl CpuPlanner {
    pub(in crate::game::rooms) fn new() -> Result<Self, ()> {
        Self::with_worker_count(WORKERS)
    }

    fn with_worker_count(worker_count: usize) -> Result<Self, ()> {
        let (sender, receiver) = sync_channel(QUEUE_CAPACITY);
        let receiver = Arc::new(Mutex::new(receiver));
        #[cfg(test)]
        let trace = Arc::new(Mutex::new(PumpReport::default()));
        let mut workers = Vec::with_capacity(worker_count);
        for index in 0..worker_count {
            let receiver = Arc::clone(&receiver);
            #[cfg(test)]
            let trace = Arc::clone(&trace);
            let worker = thread::Builder::new()
                .name(format!("grenadiers-cpu-{index}"))
                .spawn(move || {
                    #[cfg(test)]
                    worker_loop(&receiver, &trace);
                    #[cfg(not(test))]
                    worker_loop(&receiver);
                })
                .map_err(|_| ())?;
            workers.push(worker);
        }
        Ok(Self {
            inner: Arc::new(PlannerInner {
                sender: Mutex::new(Some(sender)),
                workers: Mutex::new(workers),
                _receiver: receiver,
                #[cfg(test)]
                trace,
                #[cfg(all(test, feature = "cpu-experiments"))]
                worker_cost: Mutex::new(None),
            }),
        })
    }

    #[cfg(test)]
    pub(in crate::game::rooms) fn without_workers() -> Self {
        Self::with_worker_count(0).expect("zero workers do not spawn")
    }

    pub(super) fn try_submit(&self, job: PlanJob) -> bool {
        let sender = self
            .inner
            .sender
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let Some(sender) = sender.as_ref() else {
            return false;
        };
        match sender.try_send(job) {
            Ok(()) => true,
            Err(TrySendError::Full(_) | TrySendError::Disconnected(_)) => false,
        }
    }

    #[cfg(test)]
    pub(in crate::game::rooms) fn trace_for_test(&self) -> PumpReport {
        self.inner
            .trace
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .clone()
    }

    #[cfg(all(test, feature = "cpu-experiments"))]
    pub(in crate::game::rooms) fn enable_worker_cost_for_experiment(
        &self,
        profiles: [Option<grenadiers_core::room::CpuProfile>; 4],
    ) -> Result<(), ()> {
        self.inner.enable_worker_cost(profiles)
    }

    #[cfg(all(test, feature = "cpu-experiments"))]
    pub(in crate::game::rooms) fn take_worker_cost_for_experiment(
        &self,
    ) -> Option<WorkerCostSnapshot> {
        self.inner.take_worker_cost()
    }

    #[cfg(all(test, feature = "cpu-experiments"))]
    pub(in crate::game::rooms) fn snapshot_worker_cost_for_experiment(
        &self,
    ) -> Option<WorkerCostSnapshot> {
        self.inner.snapshot_worker_cost()
    }

    #[cfg(all(test, feature = "cpu-experiments"))]
    pub(in crate::game::rooms) fn disable_worker_cost_for_experiment(
        &self,
    ) -> Option<WorkerCostSnapshot> {
        self.inner.disable_worker_cost()
    }
}

#[cfg(not(test))]
fn worker_loop(receiver: &Arc<Mutex<Receiver<PlanJob>>>) {
    loop {
        let job = receiver
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .recv();
        let Ok(job) = job else {
            return;
        };
        let _ = execute_job(
            job,
            false,
            #[cfg(all(test, feature = "cpu-experiments"))]
            None,
        );
    }
}

#[cfg(test)]
fn worker_loop(receiver: &Arc<Mutex<Receiver<PlanJob>>>, trace: &Arc<Mutex<PumpReport>>) {
    loop {
        let job = receiver
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .recv();
        let Ok(job) = job else {
            return;
        };
        let result = execute_job(
            job,
            true,
            None,
            #[cfg(all(test, feature = "cpu-experiments"))]
            None,
        );
        record(
            &mut trace.lock().unwrap_or_else(|error| error.into_inner()),
            result,
        );
    }
}

#[cfg(test)]
#[path = "worker_witness.rs"]
mod witness;

#[cfg(test)]
#[path = "worker_pump.rs"]
mod pump;

#[path = "worker_execution.rs"]
mod execution;
use execution::execute_job;

#[cfg(test)]
use execution::record;

#[cfg(all(test, feature = "cpu-experiments"))]
#[path = "worker_cost.rs"]
mod cost;
#[cfg(all(test, feature = "cpu-experiments"))]
use cost::WorkerCostLedger;
#[cfg(all(test, feature = "cpu-experiments"))]
pub(in crate::game::rooms) use cost::WorkerOrigin;
#[cfg(all(test, feature = "cpu-experiments"))]
pub(in crate::game::rooms::cpu) use cost::{
    ClockStep, install_worker_cost_clock_for_test, install_worker_cost_clock_steps_for_test,
};
#[cfg(all(test, feature = "cpu-experiments"))]
pub(in crate::game::rooms) use cost::{
    SeatWorkerCost, SuccessfulDequeueCost, WorkerCostSnapshot, WorkerExecutionCost,
};

#[path = "worker_plan.rs"]
mod plan;
