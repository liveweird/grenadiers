mod controller;
mod worker;

#[cfg(test)]
pub(in crate::game::rooms) use controller::Easy68CadenceMetrics;
#[cfg(test)]
pub(in crate::game::rooms) use controller::admission::AdmissionTrace;
pub(super) use controller::{
    AcceptedPlan, ContinuationService, CpuController, TeleporterService, contact::ContactStatus,
};
#[cfg(test)]
pub(in crate::game::rooms) use controller::{ContinuationTrace, RouteTrace};
pub(super) use worker::CpuPlanner;
#[cfg(test)]
pub(in crate::game::rooms) use worker::{PlannedResultWitness, PlanningBasis, PumpReport};
#[cfg(all(test, feature = "cpu-experiments"))]
pub(in crate::game::rooms) use worker::{
    SeatWorkerCost, SuccessfulDequeueCost, WorkerCostSnapshot, WorkerExecutionCost,
};

#[cfg(test)]
mod controller_reliable_tests;
#[cfg(test)]
mod tests;
#[cfg(all(test, feature = "cpu-experiments"))]
mod worker_cost_tests;
#[cfg(test)]
mod worker_teleporter_tests;
#[cfg(test)]
mod worker_v27_tests;
#[cfg(test)]
mod worker_v65_tests;
#[cfg(test)]
mod worker_v66_tests;
#[cfg(test)]
mod worker_v67_tests;
#[cfg(test)]
mod worker_v68_tests;
#[cfg(test)]
mod worker_v69_tests;
#[cfg(test)]
mod worker_v70_tests;
