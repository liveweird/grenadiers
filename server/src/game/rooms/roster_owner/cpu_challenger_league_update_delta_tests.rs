use super::{
    PhaseControlCost,
    update_delta::{self, DeltaError, PhaseSample},
};
use crate::game::rooms::{
    cpu::{SeatWorkerCost, SuccessfulDequeueCost, WorkerExecutionCost},
    roster_owner::driver::authentic_cost::{
        PhaseObservationCost, PhaseProjectionCost, PhaseServiceCost, PhaseSubmissionCost,
    },
};

fn observation() -> PhaseObservationCost {
    PhaseObservationCost {
        gross_nanos: 100,
        diagnostic_excluded_nanos: 20,
        native_admission_excluded_nanos: 10,
        elapsed_nanos: 70,
        calls: 5,
        diagnostic_exclusions: 3,
        native_admission_exclusions: 2,
    }
}

fn service() -> PhaseServiceCost {
    PhaseServiceCost {
        gross_nanos: 100,
        diagnostic_excluded_nanos: 20,
        native_boundary_excluded_nanos: 10,
        elapsed_nanos: 70,
        calls: 5,
        diagnostic_exclusions: 3,
        output_calls: 4,
        input_fence_calls: 2,
        manual_id_calls: 1,
    }
}

fn control() -> PhaseControlCost {
    PhaseControlCost {
        gross_nanos: 100,
        native_boundary_excluded_nanos: 20,
        diagnostic_excluded_nanos: 10,
        elapsed_nanos: 70,
        calls: 5,
        errors: 1,
        action_calls: 6,
        publication_calls: 2,
        witness_calls: 4,
    }
}

fn worker() -> SeatWorkerCost {
    SeatWorkerCost {
        dequeue: SuccessfulDequeueCost {
            elapsed_nanos: 5,
            jobs: 1,
        },
        execution: WorkerExecutionCost {
            gross_nanos: 17,
            excluded_nanos: 4,
            elapsed_nanos: 13,
            jobs: 1,
            delivered: 1,
            diagnostic_preparations: 1,
            ..WorkerExecutionCost::default()
        },
    }
}

#[test]
fn projection_and_submission_delta_preserve_elapsed_and_attempts() {
    let projection = update_delta::projection(
        PhaseProjectionCost {
            elapsed_nanos: 19,
            attempts: 4,
            succeeded: 3,
            failed: 1,
        },
        PhaseProjectionCost {
            elapsed_nanos: 7,
            attempts: 1,
            succeeded: 1,
            failed: 0,
        },
    );
    let submission = update_delta::submission(
        PhaseSubmissionCost {
            elapsed_nanos: 23,
            attempts: 5,
            enqueued: 4,
            declined: 1,
        },
        PhaseSubmissionCost {
            elapsed_nanos: 11,
            attempts: 2,
            enqueued: 2,
            declined: 0,
        },
    );

    assert_eq!(
        projection,
        Ok(PhaseSample {
            elapsed_nanos: 12,
            events: 3
        })
    );
    assert_eq!(
        submission,
        Ok(PhaseSample {
            elapsed_nanos: 12,
            events: 3
        })
    );
}

#[test]
fn delta_rejects_regression_mismatched_balance_and_saturation() {
    let regression = update_delta::projection(
        PhaseProjectionCost {
            elapsed_nanos: 4,
            attempts: 1,
            succeeded: 1,
            failed: 0,
        },
        PhaseProjectionCost {
            elapsed_nanos: 5,
            attempts: 1,
            succeeded: 1,
            failed: 0,
        },
    );
    let mismatch = update_delta::submission(
        PhaseSubmissionCost {
            elapsed_nanos: 2,
            attempts: 3,
            enqueued: 1,
            declined: 1,
        },
        PhaseSubmissionCost::default(),
    );
    let saturated = update_delta::projection(
        PhaseProjectionCost {
            elapsed_nanos: u64::MAX,
            ..PhaseProjectionCost::default()
        },
        PhaseProjectionCost::default(),
    );

    assert_eq!(regression, Err(DeltaError::CounterRegression));
    assert_eq!(mismatch, Err(DeltaError::InvalidBalance));
    assert_eq!(saturated, Err(DeltaError::SaturatedSnapshot));
}

#[test]
fn worker_delta_keeps_unknown_origin_dequeue_and_execution_separate() {
    let previous = SeatWorkerCost::default();
    let current = worker();

    assert_eq!(
        update_delta::worker(current, previous),
        Ok((
            PhaseSample {
                elapsed_nanos: 5,
                events: 1
            },
            PhaseSample {
                elapsed_nanos: 13,
                events: 1
            },
        ))
    );
}

#[test]
fn exclusive_phase_deltas_preserve_elapsed_and_call_counts() {
    let observation = update_delta::observation(observation(), PhaseObservationCost::default());
    let service = update_delta::service(service(), PhaseServiceCost::default());
    let control = update_delta::control(control(), PhaseControlCost::default());

    let expected = Ok(PhaseSample {
        elapsed_nanos: 70,
        events: 5,
    });
    assert_eq!(observation, expected);
    assert_eq!(service, expected);
    assert_eq!(control, expected);
}

#[test]
fn observation_rejects_every_non_primary_regression() {
    let current = observation();
    let mutations: &[fn(&mut PhaseObservationCost)] = &[
        |v| {
            v.gross_nanos += 1;
            v.elapsed_nanos += 1;
        },
        |v| {
            v.diagnostic_excluded_nanos += 1;
            v.elapsed_nanos -= 1;
        },
        |v| {
            v.native_admission_excluded_nanos += 1;
            v.elapsed_nanos -= 1;
        },
        |v| v.diagnostic_exclusions += 1,
        |v| v.native_admission_exclusions += 1,
    ];
    for mutate in mutations {
        let mut previous = current;
        mutate(&mut previous);
        let result = update_delta::observation(current, previous);
        assert_eq!(result, Err(DeltaError::CounterRegression));
    }
}

#[test]
fn service_rejects_every_non_primary_regression() {
    let current = service();
    let mutations: &[fn(&mut PhaseServiceCost)] = &[
        |v| {
            v.gross_nanos += 1;
            v.elapsed_nanos += 1;
        },
        |v| {
            v.diagnostic_excluded_nanos += 1;
            v.elapsed_nanos -= 1;
        },
        |v| {
            v.native_boundary_excluded_nanos += 1;
            v.elapsed_nanos -= 1;
        },
        |v| v.diagnostic_exclusions += 1,
        |v| v.output_calls += 1,
        |v| v.input_fence_calls += 1,
        |v| v.manual_id_calls += 1,
    ];
    for mutate in mutations {
        let mut previous = current;
        mutate(&mut previous);
        let result = update_delta::service(current, previous);
        assert_eq!(result, Err(DeltaError::CounterRegression));
    }
}

#[test]
fn control_rejects_every_non_primary_regression() {
    let current = control();
    let mutations: &[fn(&mut PhaseControlCost)] = &[
        |v| {
            v.gross_nanos += 1;
            v.elapsed_nanos += 1;
        },
        |v| {
            v.native_boundary_excluded_nanos += 1;
            v.elapsed_nanos -= 1;
        },
        |v| {
            v.diagnostic_excluded_nanos += 1;
            v.elapsed_nanos -= 1;
        },
        |v| v.errors += 1,
        |v| v.action_calls += 1,
        |v| v.publication_calls += 1,
        |v| v.witness_calls += 1,
    ];
    for mutate in mutations {
        let mut previous = current;
        mutate(&mut previous);
        let result = update_delta::control(current, previous);
        assert_eq!(result, Err(DeltaError::CounterRegression));
    }
}

#[test]
fn identical_malformed_absolute_snapshots_cannot_cancel_out() {
    let observation_residue = PhaseObservationCost {
        gross_nanos: 1,
        diagnostic_excluded_nanos: 1,
        ..PhaseObservationCost::default()
    };
    let mut invalid_native_count = observation();
    invalid_native_count.native_admission_exclusions = invalid_native_count.calls + 1;
    let service_residue = PhaseServiceCost {
        gross_nanos: 1,
        elapsed_nanos: 1,
        ..PhaseServiceCost::default()
    };
    let mut invalid_control = control();
    invalid_control.publication_calls = invalid_control.action_calls + 1;
    let mut invalid_witness = control();
    invalid_witness.witness_calls = invalid_witness.action_calls + 1;

    let cases = [
        update_delta::observation(observation_residue, observation_residue),
        update_delta::observation(invalid_native_count, invalid_native_count),
        update_delta::service(service_residue, service_residue),
        update_delta::control(invalid_control, invalid_control),
        update_delta::control(invalid_witness, invalid_witness),
    ];
    for result in cases {
        assert_eq!(result, Err(DeltaError::InvalidBalance));
    }
}

#[test]
fn zero_worker_residue_sentinel_and_checked_sum_overflow_are_rejected() {
    let worker_residue = SeatWorkerCost {
        dequeue: SuccessfulDequeueCost {
            elapsed_nanos: 1,
            jobs: 0,
        },
        ..SeatWorkerCost::default()
    };
    let saturated = PhaseServiceCost {
        elapsed_nanos: u64::MAX,
        ..PhaseServiceCost::default()
    };
    let overflow = PhaseObservationCost {
        gross_nanos: 1,
        diagnostic_excluded_nanos: u64::MAX - 1,
        native_admission_excluded_nanos: 2,
        calls: 1,
        ..PhaseObservationCost::default()
    };
    let projection_residue = PhaseProjectionCost {
        elapsed_nanos: 1,
        ..PhaseProjectionCost::default()
    };
    let submission_residue = PhaseSubmissionCost {
        elapsed_nanos: 1,
        ..PhaseSubmissionCost::default()
    };
    let control_residue = PhaseControlCost {
        gross_nanos: 1,
        elapsed_nanos: 1,
        ..PhaseControlCost::default()
    };
    let worker_execution_residue = SeatWorkerCost {
        execution: WorkerExecutionCost {
            gross_nanos: 1,
            elapsed_nanos: 1,
            ..WorkerExecutionCost::default()
        },
        ..SeatWorkerCost::default()
    };
    let worker = update_delta::worker(worker_residue, worker_residue);
    let saturated = update_delta::service(saturated, PhaseServiceCost::default());
    let overflow = update_delta::observation(overflow, PhaseObservationCost::default());
    let projection = update_delta::projection(projection_residue, projection_residue);
    let submission = update_delta::submission(submission_residue, submission_residue);
    let control = update_delta::control(control_residue, control_residue);
    let execution = update_delta::worker(worker_execution_residue, worker_execution_residue);

    assert_eq!(worker, Err(DeltaError::InvalidBalance));
    assert_eq!(saturated, Err(DeltaError::SaturatedSnapshot));
    assert_eq!(overflow, Err(DeltaError::InvalidBalance));
    assert_eq!(projection, Err(DeltaError::InvalidBalance));
    assert_eq!(submission, Err(DeltaError::InvalidBalance));
    assert_eq!(control, Err(DeltaError::InvalidBalance));
    assert_eq!(execution, Err(DeltaError::InvalidBalance));
}

#[test]
fn worker_rejects_each_absolute_outcome_preparation_and_witness_violation() {
    let mutations: &[fn(&mut SeatWorkerCost)] = &[
        |v| v.execution.gross_nanos += 1,
        |v| {
            v.execution.delivered = 0;
            v.execution.failed = 0;
        },
        |v| v.execution.diagnostic_preparations = 0,
        |v| v.execution.witness_callbacks = 2,
    ];
    for mutate in mutations {
        let mut invalid = worker();
        mutate(&mut invalid);
        let result = update_delta::worker(invalid, invalid);
        assert_eq!(result, Err(DeltaError::InvalidBalance));
    }
}

#[path = "cpu_challenger_league_update_delta_absolute_tests.rs"]
mod absolute_tests;
