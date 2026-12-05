use grenadiers_core::game::SeatId;

use super::{
    seat_name,
    update_collector::CollectionError,
    update_collector_snapshot::LabSnapshot,
    update_delta::{self, PhaseSample},
    update_series::{ResourcePhase, ResourceSeries, UnattributedWorkerSeries, UpdateCostSeat},
};
use crate::game::rooms::{
    cpu::{PumpReport, SeatWorkerCost, WorkerCostSnapshot},
    roster_owner::driver::authentic_cost::AuthenticCostSnapshot,
};

#[derive(Clone, Copy)]
pub(super) struct ReconcileSnapshots<'a> {
    pub collected_authentic: Option<AuthenticCostSnapshot>,
    pub running_authentic: Option<AuthenticCostSnapshot>,
    pub setup_worker: Option<WorkerCostSnapshot>,
    pub collected_worker: Option<WorkerCostSnapshot>,
    pub running_worker: Option<WorkerCostSnapshot>,
    pub terminal_worker: Option<WorkerCostSnapshot>,
    pub running_lab: [LabSnapshot; 4],
    pub final_legacy: [(u64, u64); 4],
    pub queue: &'a PumpReport,
}

pub(super) fn reconcile(
    seats: &[UpdateCostSeat],
    unattributed: Option<&UnattributedWorkerSeries>,
    snapshots: ReconcileSnapshots,
    running_updates: u64,
) -> Result<(), CollectionError> {
    for row in seats {
        let seat = parse_seat(row.seat)?;
        for series in &row.phases {
            if series.values_nanos.len() as u64 != running_updates
                || series.counts.len() != series.values_nanos.len()
            {
                return Err(CollectionError::Reconciliation);
            }
            let expected = expected_sample(series.phase, seat, snapshots)?;
            reconcile_series(series, expected)?;
        }
    }
    if let Some(series) = unattributed {
        for series in [&series.dequeue, &series.execution] {
            if series.values_nanos.len() as u64 != running_updates
                || series.counts.len() != series.values_nanos.len()
            {
                return Err(CollectionError::Reconciliation);
            }
        }
        let running = snapshots
            .running_worker
            .ok_or(CollectionError::MissingSnapshot)?
            .unattributed;
        let (dequeue, execution) = update_delta::worker(running, SeatWorkerCost::default())?;
        reconcile_series(&series.dequeue, dequeue)?;
        reconcile_series(&series.execution, execution)?;
    }
    reconcile_final_snapshots(snapshots)?;
    reconcile_worker_queue(snapshots)?;
    Ok(())
}

fn expected_sample(
    phase: ResourcePhase,
    seat: SeatId,
    snapshots: ReconcileSnapshots,
) -> Result<PhaseSample, CollectionError> {
    let index = seat.index();
    let running_authentic = snapshots.running_authentic.unwrap_or_default();
    let running_worker = snapshots.running_worker.unwrap_or_default();
    let running_lab = snapshots.running_lab[index];
    Ok(match phase {
        ResourcePhase::AuthenticProjection => {
            update_delta::projection(running_authentic.projection[index], Default::default())?
        }
        ResourcePhase::AuthenticOrdinarySubmission => {
            update_delta::submission(running_authentic.seats[index].ordinary, Default::default())?
        }
        ResourcePhase::AuthenticRefugeSubmission => {
            update_delta::submission(running_authentic.seats[index].refuge, Default::default())?
        }
        ResourcePhase::AuthenticObservation => {
            update_delta::observation(running_authentic.observation[index], Default::default())?
        }
        ResourcePhase::AuthenticService => {
            update_delta::service(running_authentic.service[index], Default::default())?
        }
        ResourcePhase::AuthenticWorkerDequeue => {
            update_delta::worker(running_worker.seats[index], SeatWorkerCost::default())?.0
        }
        ResourcePhase::AuthenticWorkerExecution => {
            update_delta::worker(running_worker.seats[index], SeatWorkerCost::default())?.1
        }
        ResourcePhase::LaboratoryProjection => {
            update_delta::projection(running_lab.projection, Default::default())?
        }
        ResourcePhase::LaboratoryDecisionLegacy => pair(
            snapshots.final_legacy[index].0,
            0,
            snapshots.final_legacy[index].1,
            0,
        )?,
        ResourcePhase::LaboratoryApply => {
            update_delta::control(running_lab.apply, Default::default())?
        }
        ResourcePhase::LaboratoryLease => {
            update_delta::control(running_lab.lease, Default::default())?
        }
    })
}

fn pair(
    current_nanos: u64,
    previous_nanos: u64,
    current_count: u64,
    previous_count: u64,
) -> Result<PhaseSample, CollectionError> {
    super::update_collector_snapshot::pair(
        current_nanos,
        previous_nanos,
        current_count,
        previous_count,
    )
}

fn reconcile_series(series: &ResourceSeries, expected: PhaseSample) -> Result<(), CollectionError> {
    let nanos = series.values_nanos.iter().try_fold(0_u64, |sum, value| {
        sum.checked_add(*value)
            .filter(|sum| *sum != u64::MAX)
            .ok_or(CollectionError::Reconciliation)
    })?;
    let events = series.counts.iter().try_fold(0_u64, |sum, value| {
        sum.checked_add(*value)
            .filter(|sum| *sum != u64::MAX)
            .ok_or(CollectionError::Reconciliation)
    })?;
    (nanos == expected.elapsed_nanos && events == expected.events)
        .then_some(())
        .ok_or(CollectionError::Reconciliation)
}

fn reconcile_final_snapshots(snapshots: ReconcileSnapshots) -> Result<(), CollectionError> {
    if snapshots.collected_authentic != snapshots.running_authentic
        || snapshots.collected_worker != snapshots.running_worker
    {
        return Err(CollectionError::CoverageChanged);
    }
    Ok(())
}

fn reconcile_worker_queue(snapshots: ReconcileSnapshots) -> Result<(), CollectionError> {
    let Some(setup) = snapshots.setup_worker else {
        return Ok(());
    };
    let running = snapshots
        .running_worker
        .ok_or(CollectionError::MissingSnapshot)?;
    let terminal = snapshots
        .terminal_worker
        .ok_or(CollectionError::MissingSnapshot)?;
    if setup.profiles != running.profiles || setup.profiles != terminal.profiles {
        return Err(CollectionError::CoverageChanged);
    }
    let mut total = SeatWorkerCost::default();
    for phase in setup
        .seats
        .into_iter()
        .chain(running.seats)
        .chain(terminal.seats)
        .chain([
            setup.unattributed,
            running.unattributed,
            terminal.unattributed,
        ])
    {
        update_delta::worker(phase, SeatWorkerCost::default())?;
        add_worker(&mut total, phase)?;
    }
    let queue = snapshots.queue;
    let cancelled = total
        .execution
        .cancelled_before_plan
        .checked_add(total.execution.cancelled_after_plan)
        .ok_or(CollectionError::Reconciliation)?;
    let dropped = total
        .execution
        .dropped_full
        .checked_add(total.execution.dropped_disconnected)
        .ok_or(CollectionError::Reconciliation)?;
    if total.dequeue.jobs != queue.dequeued as u64
        || total.execution.delivered != queue.delivered as u64
        || cancelled != queue.cancelled as u64
        || total.execution.failed != queue.failed as u64
        || dropped != queue.dropped as u64
    {
        return Err(CollectionError::Reconciliation);
    }
    Ok(())
}

fn add_worker(total: &mut SeatWorkerCost, phase: SeatWorkerCost) -> Result<(), CollectionError> {
    macro_rules! add {
        ($target:expr, $value:expr) => {
            $target = $target
                .checked_add($value)
                .filter(|value| *value != u64::MAX)
                .ok_or(CollectionError::Reconciliation)?;
        };
    }
    add!(total.dequeue.jobs, phase.dequeue.jobs);
    add!(total.execution.delivered, phase.execution.delivered);
    add!(
        total.execution.cancelled_before_plan,
        phase.execution.cancelled_before_plan
    );
    add!(
        total.execution.cancelled_after_plan,
        phase.execution.cancelled_after_plan
    );
    add!(total.execution.failed, phase.execution.failed);
    add!(total.execution.dropped_full, phase.execution.dropped_full);
    add!(
        total.execution.dropped_disconnected,
        phase.execution.dropped_disconnected
    );
    Ok(())
}

fn parse_seat(name: &str) -> Result<SeatId, CollectionError> {
    [SeatId::One, SeatId::Two]
        .into_iter()
        .find(|seat| seat_name(*seat) == name)
        .ok_or(CollectionError::CoverageChanged)
}
