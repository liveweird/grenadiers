use super::{DeltaError, PhaseControlCost};
use crate::game::rooms::{
    cpu::{SeatWorkerCost, WorkerExecutionCost},
    roster_owner::driver::authentic_cost::{
        PhaseObservationCost, PhaseProjectionCost, PhaseServiceCost, PhaseSubmissionCost,
    },
};

pub(super) fn validate_projection(value: PhaseProjectionCost) -> Result<(), DeltaError> {
    (zero_clean(value.attempts, &[value.elapsed_nanos])
        && value.attempts
            == value
                .succeeded
                .checked_add(value.failed)
                .ok_or(DeltaError::InvalidBalance)?)
    .then_some(())
    .ok_or(DeltaError::InvalidBalance)
}

pub(super) fn validate_submission(value: PhaseSubmissionCost) -> Result<(), DeltaError> {
    (zero_clean(value.attempts, &[value.elapsed_nanos])
        && value.attempts
            == value
                .enqueued
                .checked_add(value.declined)
                .ok_or(DeltaError::InvalidBalance)?)
    .then_some(())
    .ok_or(DeltaError::InvalidBalance)
}

pub(super) fn validate_observation(value: PhaseObservationCost) -> Result<(), DeltaError> {
    let gross = value
        .diagnostic_excluded_nanos
        .checked_add(value.native_admission_excluded_nanos)
        .and_then(|sum| sum.checked_add(value.elapsed_nanos))
        .ok_or(DeltaError::InvalidBalance)?;
    (value.gross_nanos == gross
        && value.native_admission_exclusions <= value.calls
        && zero_clean(
            value.calls,
            &[
                value.gross_nanos,
                value.diagnostic_excluded_nanos,
                value.native_admission_excluded_nanos,
                value.diagnostic_exclusions,
                value.native_admission_exclusions,
            ],
        ))
    .then_some(())
    .ok_or(DeltaError::InvalidBalance)
}

pub(super) fn validate_service(value: PhaseServiceCost) -> Result<(), DeltaError> {
    let gross = value
        .diagnostic_excluded_nanos
        .checked_add(value.native_boundary_excluded_nanos)
        .and_then(|sum| sum.checked_add(value.elapsed_nanos))
        .ok_or(DeltaError::InvalidBalance)?;
    (value.gross_nanos == gross
        && zero_clean(
            value.calls,
            &[
                value.gross_nanos,
                value.diagnostic_excluded_nanos,
                value.native_boundary_excluded_nanos,
                value.diagnostic_exclusions,
                value.output_calls,
                value.input_fence_calls,
                value.manual_id_calls,
            ],
        ))
    .then_some(())
    .ok_or(DeltaError::InvalidBalance)
}

pub(super) fn validate_execution(value: WorkerExecutionCost) -> Result<(), DeltaError> {
    let outcomes = value
        .delivered
        .checked_add(value.cancelled_before_plan)
        .and_then(|sum| sum.checked_add(value.cancelled_after_plan))
        .and_then(|sum| sum.checked_add(value.failed))
        .and_then(|sum| sum.checked_add(value.dropped_full))
        .and_then(|sum| sum.checked_add(value.dropped_disconnected))
        .ok_or(DeltaError::InvalidBalance)?;
    let gross = value
        .elapsed_nanos
        .checked_add(value.excluded_nanos)
        .ok_or(DeltaError::InvalidBalance)?;
    let prepared = value
        .jobs
        .checked_sub(value.cancelled_before_plan)
        .ok_or(DeltaError::InvalidBalance)?;
    let witnessed_limit = prepared
        .checked_sub(value.failed)
        .ok_or(DeltaError::InvalidBalance)?;
    (value.jobs == outcomes
        && value.gross_nanos == gross
        && value.diagnostic_preparations == prepared
        && value.witness_callbacks <= witnessed_limit
        && zero_clean(
            value.jobs,
            &[
                value.gross_nanos,
                value.excluded_nanos,
                value.elapsed_nanos,
                value.diagnostic_preparations,
                value.witness_callbacks,
            ],
        ))
    .then_some(())
    .ok_or(DeltaError::InvalidBalance)
}

pub(super) fn validate_control(value: PhaseControlCost) -> Result<(), DeltaError> {
    let gross = value
        .native_boundary_excluded_nanos
        .checked_add(value.diagnostic_excluded_nanos)
        .and_then(|sum| sum.checked_add(value.elapsed_nanos))
        .ok_or(DeltaError::InvalidBalance)?;
    (value.gross_nanos == gross
        && value.errors <= value.calls
        && value.publication_calls <= value.action_calls
        && value.witness_calls <= value.action_calls
        && zero_clean(
            value.calls,
            &[
                value.gross_nanos,
                value.native_boundary_excluded_nanos,
                value.diagnostic_excluded_nanos,
                value.errors,
                value.action_calls,
                value.publication_calls,
                value.witness_calls,
            ],
        ))
    .then_some(())
    .ok_or(DeltaError::InvalidBalance)
}

pub(super) fn validate_dequeue(elapsed_nanos: u64, jobs: u64) -> Result<(), DeltaError> {
    zero_clean(jobs, &[elapsed_nanos])
        .then_some(())
        .ok_or(DeltaError::InvalidBalance)
}

fn zero_clean(events: u64, residue: &[u64]) -> bool {
    events != 0 || residue.iter().all(|value| *value == 0)
}

pub(super) fn validate_projection_delta(
    current: PhaseProjectionCost,
    previous: PhaseProjectionCost,
) -> Result<(), DeltaError> {
    validate_projection(PhaseProjectionCost {
        elapsed_nanos: difference(current.elapsed_nanos, previous.elapsed_nanos)?,
        attempts: difference(current.attempts, previous.attempts)?,
        succeeded: difference(current.succeeded, previous.succeeded)?,
        failed: difference(current.failed, previous.failed)?,
    })
}

pub(super) fn validate_submission_delta(
    current: PhaseSubmissionCost,
    previous: PhaseSubmissionCost,
) -> Result<(), DeltaError> {
    validate_submission(PhaseSubmissionCost {
        elapsed_nanos: difference(current.elapsed_nanos, previous.elapsed_nanos)?,
        attempts: difference(current.attempts, previous.attempts)?,
        enqueued: difference(current.enqueued, previous.enqueued)?,
        declined: difference(current.declined, previous.declined)?,
    })
}

pub(super) fn validate_observation_delta(
    current: PhaseObservationCost,
    previous: PhaseObservationCost,
) -> Result<(), DeltaError> {
    validate_observation(PhaseObservationCost {
        gross_nanos: difference(current.gross_nanos, previous.gross_nanos)?,
        diagnostic_excluded_nanos: difference(
            current.diagnostic_excluded_nanos,
            previous.diagnostic_excluded_nanos,
        )?,
        native_admission_excluded_nanos: difference(
            current.native_admission_excluded_nanos,
            previous.native_admission_excluded_nanos,
        )?,
        elapsed_nanos: difference(current.elapsed_nanos, previous.elapsed_nanos)?,
        calls: difference(current.calls, previous.calls)?,
        diagnostic_exclusions: difference(
            current.diagnostic_exclusions,
            previous.diagnostic_exclusions,
        )?,
        native_admission_exclusions: difference(
            current.native_admission_exclusions,
            previous.native_admission_exclusions,
        )?,
    })
}

pub(super) fn validate_service_delta(
    current: PhaseServiceCost,
    previous: PhaseServiceCost,
) -> Result<(), DeltaError> {
    validate_service(PhaseServiceCost {
        gross_nanos: difference(current.gross_nanos, previous.gross_nanos)?,
        diagnostic_excluded_nanos: difference(
            current.diagnostic_excluded_nanos,
            previous.diagnostic_excluded_nanos,
        )?,
        native_boundary_excluded_nanos: difference(
            current.native_boundary_excluded_nanos,
            previous.native_boundary_excluded_nanos,
        )?,
        elapsed_nanos: difference(current.elapsed_nanos, previous.elapsed_nanos)?,
        calls: difference(current.calls, previous.calls)?,
        diagnostic_exclusions: difference(
            current.diagnostic_exclusions,
            previous.diagnostic_exclusions,
        )?,
        output_calls: difference(current.output_calls, previous.output_calls)?,
        input_fence_calls: difference(current.input_fence_calls, previous.input_fence_calls)?,
        manual_id_calls: difference(current.manual_id_calls, previous.manual_id_calls)?,
    })
}

pub(super) fn validate_control_delta(
    current: PhaseControlCost,
    previous: PhaseControlCost,
) -> Result<(), DeltaError> {
    validate_control(PhaseControlCost {
        gross_nanos: difference(current.gross_nanos, previous.gross_nanos)?,
        native_boundary_excluded_nanos: difference(
            current.native_boundary_excluded_nanos,
            previous.native_boundary_excluded_nanos,
        )?,
        diagnostic_excluded_nanos: difference(
            current.diagnostic_excluded_nanos,
            previous.diagnostic_excluded_nanos,
        )?,
        elapsed_nanos: difference(current.elapsed_nanos, previous.elapsed_nanos)?,
        calls: difference(current.calls, previous.calls)?,
        errors: difference(current.errors, previous.errors)?,
        action_calls: difference(current.action_calls, previous.action_calls)?,
        publication_calls: difference(current.publication_calls, previous.publication_calls)?,
        witness_calls: difference(current.witness_calls, previous.witness_calls)?,
    })
}

pub(super) fn validate_worker_delta(
    current: SeatWorkerCost,
    previous: SeatWorkerCost,
) -> Result<(), DeltaError> {
    validate_dequeue(
        difference(
            current.dequeue.elapsed_nanos,
            previous.dequeue.elapsed_nanos,
        )?,
        difference(current.dequeue.jobs, previous.dequeue.jobs)?,
    )?;
    validate_execution(WorkerExecutionCost {
        gross_nanos: difference(
            current.execution.gross_nanos,
            previous.execution.gross_nanos,
        )?,
        excluded_nanos: difference(
            current.execution.excluded_nanos,
            previous.execution.excluded_nanos,
        )?,
        elapsed_nanos: difference(
            current.execution.elapsed_nanos,
            previous.execution.elapsed_nanos,
        )?,
        jobs: difference(current.execution.jobs, previous.execution.jobs)?,
        delivered: difference(current.execution.delivered, previous.execution.delivered)?,
        cancelled_before_plan: difference(
            current.execution.cancelled_before_plan,
            previous.execution.cancelled_before_plan,
        )?,
        cancelled_after_plan: difference(
            current.execution.cancelled_after_plan,
            previous.execution.cancelled_after_plan,
        )?,
        failed: difference(current.execution.failed, previous.execution.failed)?,
        dropped_full: difference(
            current.execution.dropped_full,
            previous.execution.dropped_full,
        )?,
        dropped_disconnected: difference(
            current.execution.dropped_disconnected,
            previous.execution.dropped_disconnected,
        )?,
        diagnostic_preparations: difference(
            current.execution.diagnostic_preparations,
            previous.execution.diagnostic_preparations,
        )?,
        witness_callbacks: difference(
            current.execution.witness_callbacks,
            previous.execution.witness_callbacks,
        )?,
    })
}

fn difference(current: u64, previous: u64) -> Result<u64, DeltaError> {
    current
        .checked_sub(previous)
        .ok_or(DeltaError::CounterRegression)
}
