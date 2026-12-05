use super::PhaseControlCost;
use crate::game::rooms::{
    cpu::SeatWorkerCost,
    roster_owner::driver::authentic_cost::{
        PhaseObservationCost, PhaseProjectionCost, PhaseServiceCost, PhaseSubmissionCost,
    },
};

#[path = "cpu_challenger_league_update_delta_balance.rs"]
mod balance;
use balance::{
    validate_control, validate_control_delta, validate_dequeue, validate_execution,
    validate_observation, validate_observation_delta, validate_projection,
    validate_projection_delta, validate_service, validate_service_delta, validate_submission,
    validate_submission_delta, validate_worker_delta,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct PhaseSample {
    pub elapsed_nanos: u64,
    pub events: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DeltaError {
    CounterRegression,
    SaturatedSnapshot,
    InvalidBalance,
}

pub(super) fn projection(
    current: PhaseProjectionCost,
    previous: PhaseProjectionCost,
) -> Result<PhaseSample, DeltaError> {
    checked_all(&[
        (current.elapsed_nanos, previous.elapsed_nanos),
        (current.attempts, previous.attempts),
        (current.succeeded, previous.succeeded),
        (current.failed, previous.failed),
    ])?;
    validate_projection(current)?;
    validate_projection(previous)?;
    validate_projection_delta(current, previous)?;
    sample(
        current.elapsed_nanos,
        previous.elapsed_nanos,
        current.attempts,
        previous.attempts,
    )
}

pub(super) fn submission(
    current: PhaseSubmissionCost,
    previous: PhaseSubmissionCost,
) -> Result<PhaseSample, DeltaError> {
    checked_all(&[
        (current.elapsed_nanos, previous.elapsed_nanos),
        (current.attempts, previous.attempts),
        (current.enqueued, previous.enqueued),
        (current.declined, previous.declined),
    ])?;
    validate_submission(current)?;
    validate_submission(previous)?;
    validate_submission_delta(current, previous)?;
    sample(
        current.elapsed_nanos,
        previous.elapsed_nanos,
        current.attempts,
        previous.attempts,
    )
}

pub(super) fn observation(
    current: PhaseObservationCost,
    previous: PhaseObservationCost,
) -> Result<PhaseSample, DeltaError> {
    checked_all(&[
        (current.gross_nanos, previous.gross_nanos),
        (
            current.diagnostic_excluded_nanos,
            previous.diagnostic_excluded_nanos,
        ),
        (
            current.native_admission_excluded_nanos,
            previous.native_admission_excluded_nanos,
        ),
        (
            current.diagnostic_exclusions,
            previous.diagnostic_exclusions,
        ),
        (
            current.native_admission_exclusions,
            previous.native_admission_exclusions,
        ),
        (current.elapsed_nanos, previous.elapsed_nanos),
        (current.calls, previous.calls),
    ])?;
    validate_observation(current)?;
    validate_observation(previous)?;
    validate_observation_delta(current, previous)?;
    sample(
        current.elapsed_nanos,
        previous.elapsed_nanos,
        current.calls,
        previous.calls,
    )
}

pub(super) fn service(
    current: PhaseServiceCost,
    previous: PhaseServiceCost,
) -> Result<PhaseSample, DeltaError> {
    checked_all(&[
        (current.gross_nanos, previous.gross_nanos),
        (
            current.diagnostic_excluded_nanos,
            previous.diagnostic_excluded_nanos,
        ),
        (
            current.native_boundary_excluded_nanos,
            previous.native_boundary_excluded_nanos,
        ),
        (
            current.diagnostic_exclusions,
            previous.diagnostic_exclusions,
        ),
        (current.output_calls, previous.output_calls),
        (current.input_fence_calls, previous.input_fence_calls),
        (current.manual_id_calls, previous.manual_id_calls),
        (current.elapsed_nanos, previous.elapsed_nanos),
        (current.calls, previous.calls),
    ])?;
    validate_service(current)?;
    validate_service(previous)?;
    validate_service_delta(current, previous)?;
    sample(
        current.elapsed_nanos,
        previous.elapsed_nanos,
        current.calls,
        previous.calls,
    )
}

pub(super) fn worker(
    current: SeatWorkerCost,
    previous: SeatWorkerCost,
) -> Result<(PhaseSample, PhaseSample), DeltaError> {
    checked_all(&[
        (
            current.dequeue.elapsed_nanos,
            previous.dequeue.elapsed_nanos,
        ),
        (current.dequeue.jobs, previous.dequeue.jobs),
        (
            current.execution.gross_nanos,
            previous.execution.gross_nanos,
        ),
        (
            current.execution.excluded_nanos,
            previous.execution.excluded_nanos,
        ),
        (current.execution.delivered, previous.execution.delivered),
        (
            current.execution.cancelled_before_plan,
            previous.execution.cancelled_before_plan,
        ),
        (
            current.execution.cancelled_after_plan,
            previous.execution.cancelled_after_plan,
        ),
        (current.execution.failed, previous.execution.failed),
        (
            current.execution.dropped_full,
            previous.execution.dropped_full,
        ),
        (
            current.execution.dropped_disconnected,
            previous.execution.dropped_disconnected,
        ),
        (
            current.execution.diagnostic_preparations,
            previous.execution.diagnostic_preparations,
        ),
        (
            current.execution.witness_callbacks,
            previous.execution.witness_callbacks,
        ),
        (
            current.execution.elapsed_nanos,
            previous.execution.elapsed_nanos,
        ),
        (current.execution.jobs, previous.execution.jobs),
    ])?;
    validate_dequeue(current.dequeue.elapsed_nanos, current.dequeue.jobs)?;
    validate_dequeue(previous.dequeue.elapsed_nanos, previous.dequeue.jobs)?;
    validate_execution(current.execution)?;
    validate_execution(previous.execution)?;
    if current.dequeue.jobs != current.execution.jobs
        || previous.dequeue.jobs != previous.execution.jobs
    {
        return Err(DeltaError::InvalidBalance);
    }
    validate_worker_delta(current, previous)?;
    let dequeue = sample(
        current.dequeue.elapsed_nanos,
        previous.dequeue.elapsed_nanos,
        current.dequeue.jobs,
        previous.dequeue.jobs,
    )?;
    let execution = sample(
        current.execution.elapsed_nanos,
        previous.execution.elapsed_nanos,
        current.execution.jobs,
        previous.execution.jobs,
    )?;
    Ok((dequeue, execution))
}

pub(super) fn control(
    current: PhaseControlCost,
    previous: PhaseControlCost,
) -> Result<PhaseSample, DeltaError> {
    checked_all(&[
        (current.gross_nanos, previous.gross_nanos),
        (
            current.native_boundary_excluded_nanos,
            previous.native_boundary_excluded_nanos,
        ),
        (
            current.diagnostic_excluded_nanos,
            previous.diagnostic_excluded_nanos,
        ),
        (current.errors, previous.errors),
        (current.action_calls, previous.action_calls),
        (current.publication_calls, previous.publication_calls),
        (current.witness_calls, previous.witness_calls),
        (current.elapsed_nanos, previous.elapsed_nanos),
        (current.calls, previous.calls),
    ])?;
    validate_control(current)?;
    validate_control(previous)?;
    validate_control_delta(current, previous)?;
    sample(
        current.elapsed_nanos,
        previous.elapsed_nanos,
        current.calls,
        previous.calls,
    )
}

fn sample(
    current_nanos: u64,
    previous_nanos: u64,
    current_events: u64,
    previous_events: u64,
) -> Result<PhaseSample, DeltaError> {
    Ok(PhaseSample {
        elapsed_nanos: checked(current_nanos, previous_nanos)?,
        events: checked(current_events, previous_events)?,
    })
}

fn checked(current: u64, previous: u64) -> Result<u64, DeltaError> {
    if current == u64::MAX || previous == u64::MAX {
        return Err(DeltaError::SaturatedSnapshot);
    }
    current
        .checked_sub(previous)
        .ok_or(DeltaError::CounterRegression)
}

fn checked_all(fields: &[(u64, u64)]) -> Result<(), DeltaError> {
    for &(current, previous) in fields {
        checked(current, previous)?;
    }
    Ok(())
}
