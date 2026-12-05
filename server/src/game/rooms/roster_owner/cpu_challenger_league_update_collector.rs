use std::time::Instant;

use grenadiers_core::game::SeatId;

use super::{
    LaboratoryControlCost, LaboratoryProjectionCost, LeagueCase, seat_name,
    update_collector_snapshot::{
        LabSnapshot, lab_snapshot, laboratory_control_row_exists, laboratory_projection_row_exists,
        laboratory_row_exists, nanos, pair, validate_baseline, validate_current,
    },
    update_delta::{self, DeltaError, PhaseSample},
    update_series::{
        CollectionOverhead, ResourcePhase, ResourceSeries, SeriesError, UnattributedWorkerSeries,
        UpdateCostSeat,
    },
};
use crate::game::rooms::{
    cpu::WorkerCostSnapshot, roster_owner::driver::authentic_cost::AuthenticCostSnapshot,
};

pub(super) struct CollectorInputs<'a> {
    pub authentic: Option<AuthenticCostSnapshot>,
    pub worker: Option<WorkerCostSnapshot>,
    pub laboratory_projection: Option<&'a LaboratoryProjectionCost>,
    pub laboratory_control: Option<&'a LaboratoryControlCost>,
    pub laboratory_decisions: [(u64, u64); 4],
}

pub(super) struct UpdateCostCollector {
    case: LeagueCase,
    pub(super) previous_authentic: Option<AuthenticCostSnapshot>,
    pub(super) previous_worker: Option<WorkerCostSnapshot>,
    pub(super) previous_lab: [LabSnapshot; 4],
    pub(super) seats: Vec<UpdateCostSeat>,
    pub(super) unattributed_worker: Option<UnattributedWorkerSeries>,
    pub(super) overhead: CollectionOverhead,
    pub(super) error: Option<CollectionError>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CollectionError {
    MissingSnapshot,
    CoverageChanged,
    Delta(DeltaError),
    Series(SeriesError),
    RunningUpdateMismatch,
    Reconciliation,
}

impl From<DeltaError> for CollectionError {
    fn from(value: DeltaError) -> Self {
        Self::Delta(value)
    }
}

impl From<SeriesError> for CollectionError {
    fn from(value: SeriesError) -> Self {
        Self::Series(value)
    }
}

impl UpdateCostCollector {
    pub(super) fn new(
        case: LeagueCase,
        update_cap: u64,
        inputs: CollectorInputs<'_>,
    ) -> Result<Self, CollectionError> {
        Self::new_started(Instant::now(), case, update_cap, inputs)
    }

    pub(super) fn new_started(
        started: Instant,
        case: LeagueCase,
        update_cap: u64,
        inputs: CollectorInputs<'_>,
    ) -> Result<Self, CollectionError> {
        validate_baseline(case, &inputs)?;
        let capacity = usize::try_from(update_cap.min(super::LEAGUE_UPDATE_CAP)).unwrap_or(10_800);
        let lab = lab_snapshot(&inputs);
        let mut seats = Vec::new();
        for seat in [SeatId::One, SeatId::Two] {
            let index = seat.index();
            let native = inputs
                .authentic
                .is_some_and(|snapshot| snapshot.active[index]);
            let worker = inputs
                .worker
                .is_some_and(|snapshot| snapshot.profiles[index].is_some());
            let laboratory =
                lab[index] != LabSnapshot::default() || laboratory_row_exists(&inputs, seat);
            if !(native || worker || laboratory) {
                continue;
            }
            let mut phases = Vec::new();
            for phase in ResourcePhase::ALL {
                let applicable = match phase {
                    ResourcePhase::AuthenticProjection
                    | ResourcePhase::AuthenticOrdinarySubmission
                    | ResourcePhase::AuthenticRefugeSubmission
                    | ResourcePhase::AuthenticObservation
                    | ResourcePhase::AuthenticService => native,
                    ResourcePhase::AuthenticWorkerDequeue
                    | ResourcePhase::AuthenticWorkerExecution => worker,
                    ResourcePhase::LaboratoryProjection => {
                        laboratory_projection_row_exists(&inputs, seat)
                    }
                    ResourcePhase::LaboratoryDecisionLegacy
                    | ResourcePhase::LaboratoryApply
                    | ResourcePhase::LaboratoryLease => {
                        laboratory_control_row_exists(&inputs, seat)
                    }
                };
                if applicable {
                    phases.push(ResourceSeries::new(phase, phase.count_kind(), capacity));
                }
            }
            let mut identities = [case.reference.identity(); 2];
            identities[case.focal_seat.index()] = case.focal.identity();
            seats.push(UpdateCostSeat {
                seat: seat_name(seat),
                controller_identity: identities[index],
                phases,
            });
        }
        let native_applicable = inputs
            .worker
            .is_some_and(|snapshot| snapshot.profiles.iter().any(Option::is_some));
        let unattributed_worker = native_applicable.then(|| UnattributedWorkerSeries {
            dequeue: ResourceSeries::new(
                ResourcePhase::AuthenticWorkerDequeue,
                ResourcePhase::AuthenticWorkerDequeue.count_kind(),
                capacity,
            ),
            execution: ResourceSeries::new(
                ResourcePhase::AuthenticWorkerExecution,
                ResourcePhase::AuthenticWorkerExecution.count_kind(),
                capacity,
            ),
        });
        Ok(Self {
            case,
            previous_authentic: inputs.authentic,
            previous_worker: inputs.worker,
            previous_lab: lab,
            seats,
            unattributed_worker,
            overhead: CollectionOverhead {
                initialization_nanos: nanos(started.elapsed().as_nanos())?,
                ..CollectionOverhead::default()
            },
            error: None,
        })
    }

    pub(super) fn sample(&mut self, inputs: CollectorInputs<'_>) {
        self.sample_started(Instant::now(), inputs);
    }

    pub(super) fn sample_started(&mut self, started: Instant, inputs: CollectorInputs<'_>) {
        if self.error.is_none()
            && let Err(error) = self.try_sample(&inputs)
        {
            self.error = Some(error);
        }
        let overhead = nanos(started.elapsed().as_nanos()).and_then(|elapsed| {
            self.overhead.sampling_nanos = self
                .overhead
                .sampling_nanos
                .checked_add(elapsed)
                .filter(|value| *value != u64::MAX)
                .ok_or(CollectionError::Series(SeriesError::ArithmeticOverflow))?;
            self.overhead.sample_calls = self
                .overhead
                .sample_calls
                .checked_add(1)
                .filter(|value| *value != u64::MAX)
                .ok_or(CollectionError::Series(SeriesError::ArithmeticOverflow))?;
            Ok(())
        });
        if self.error.is_none() {
            self.error = overhead.err();
        }
    }

    fn try_sample(&mut self, inputs: &CollectorInputs<'_>) -> Result<(), CollectionError> {
        validate_current(self.case, inputs)?;
        let lab = lab_snapshot(inputs);
        if self.previous_authentic.map(|value| value.active)
            != inputs.authentic.map(|value| value.active)
            || self.previous_worker.map(|value| value.profiles)
                != inputs.worker.map(|value| value.profiles)
        {
            return Err(CollectionError::CoverageChanged);
        }
        for seat in [SeatId::One, SeatId::Two] {
            let index = seat.index();
            if let (Some(current), Some(previous)) = (inputs.authentic, self.previous_authentic)
                && current.active[index]
            {
                self.append(
                    seat,
                    ResourcePhase::AuthenticProjection,
                    update_delta::projection(
                        current.projection[index],
                        previous.projection[index],
                    )?,
                )?;
                self.append(
                    seat,
                    ResourcePhase::AuthenticOrdinarySubmission,
                    update_delta::submission(
                        current.seats[index].ordinary,
                        previous.seats[index].ordinary,
                    )?,
                )?;
                self.append(
                    seat,
                    ResourcePhase::AuthenticRefugeSubmission,
                    update_delta::submission(
                        current.seats[index].refuge,
                        previous.seats[index].refuge,
                    )?,
                )?;
                self.append(
                    seat,
                    ResourcePhase::AuthenticObservation,
                    update_delta::observation(
                        current.observation[index],
                        previous.observation[index],
                    )?,
                )?;
                self.append(
                    seat,
                    ResourcePhase::AuthenticService,
                    update_delta::service(current.service[index], previous.service[index])?,
                )?;
            }
            if let (Some(current), Some(previous)) = (inputs.worker, self.previous_worker)
                && current.profiles[index].is_some()
            {
                let (dequeue, execution) =
                    update_delta::worker(current.seats[index], previous.seats[index])?;
                self.append(seat, ResourcePhase::AuthenticWorkerDequeue, dequeue)?;
                self.append(seat, ResourcePhase::AuthenticWorkerExecution, execution)?;
            }
            self.append_lab(seat, lab[index], self.previous_lab[index])?;
        }
        if let (Some(series), Some(current), Some(previous)) = (
            self.unattributed_worker.as_mut(),
            inputs.worker,
            self.previous_worker,
        ) {
            let (dequeue, execution) =
                update_delta::worker(current.unattributed, previous.unattributed)?;
            series
                .dequeue
                .append(dequeue.elapsed_nanos, dequeue.events)?;
            series
                .execution
                .append(execution.elapsed_nanos, execution.events)?;
        }
        self.previous_authentic = inputs.authentic;
        self.previous_worker = inputs.worker;
        self.previous_lab = lab;
        Ok(())
    }

    fn append_lab(
        &mut self,
        seat: SeatId,
        current: LabSnapshot,
        previous: LabSnapshot,
    ) -> Result<(), CollectionError> {
        self.append_optional(
            seat,
            ResourcePhase::LaboratoryProjection,
            update_delta::projection(current.projection, previous.projection)?,
        )?;
        self.append_optional(
            seat,
            ResourcePhase::LaboratoryDecisionLegacy,
            pair(
                current.decision_nanos,
                previous.decision_nanos,
                current.decisions,
                previous.decisions,
            )?,
        )?;
        self.append_optional(
            seat,
            ResourcePhase::LaboratoryApply,
            update_delta::control(current.apply, previous.apply)?,
        )?;
        self.append_optional(
            seat,
            ResourcePhase::LaboratoryLease,
            update_delta::control(current.lease, previous.lease)?,
        )?;
        Ok(())
    }

    fn append(
        &mut self,
        seat: SeatId,
        phase: ResourcePhase,
        sample: PhaseSample,
    ) -> Result<(), CollectionError> {
        let row = self
            .seats
            .iter_mut()
            .find(|row| row.seat == seat_name(seat))
            .ok_or(CollectionError::MissingSnapshot)?;
        let series = row
            .phases
            .iter_mut()
            .find(|series| series.phase == phase)
            .ok_or(CollectionError::MissingSnapshot)?;
        series.append(sample.elapsed_nanos, sample.events)?;
        Ok(())
    }

    fn append_optional(
        &mut self,
        seat: SeatId,
        phase: ResourcePhase,
        sample: PhaseSample,
    ) -> Result<(), CollectionError> {
        if self
            .seats
            .iter()
            .find(|row| row.seat == seat_name(seat))
            .is_some_and(|row| row.phases.iter().any(|series| series.phase == phase))
        {
            self.append(seat, phase, sample)?;
        }
        Ok(())
    }
}
