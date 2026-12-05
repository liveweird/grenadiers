use super::super::{
    PhaseControlCost,
    update_delta::{self, DeltaError},
};
use crate::game::rooms::{
    cpu::{SeatWorkerCost, SuccessfulDequeueCost, WorkerExecutionCost},
    roster_owner::driver::authentic_cost::{
        PhaseObservationCost, PhaseProjectionCost, PhaseServiceCost,
    },
};

#[test]
fn malformed_previous_snapshots_are_validated_before_delta_subtraction() {
    let bad_projection = PhaseProjectionCost {
        elapsed_nanos: 1,
        ..PhaseProjectionCost::default()
    };
    let good_projection = PhaseProjectionCost {
        elapsed_nanos: 2,
        attempts: 1,
        succeeded: 1,
        failed: 0,
    };
    let bad_observation = PhaseObservationCost {
        gross_nanos: 1,
        diagnostic_excluded_nanos: 1,
        ..PhaseObservationCost::default()
    };
    let good_observation = PhaseObservationCost {
        gross_nanos: 4,
        diagnostic_excluded_nanos: 1,
        native_admission_excluded_nanos: 1,
        elapsed_nanos: 2,
        calls: 1,
        diagnostic_exclusions: 1,
        native_admission_exclusions: 1,
    };
    let bad_service = PhaseServiceCost {
        gross_nanos: 1,
        elapsed_nanos: 1,
        ..PhaseServiceCost::default()
    };
    let good_service = PhaseServiceCost {
        gross_nanos: 2,
        elapsed_nanos: 2,
        calls: 1,
        ..PhaseServiceCost::default()
    };
    let bad_control = PhaseControlCost {
        gross_nanos: 1,
        elapsed_nanos: 1,
        ..PhaseControlCost::default()
    };
    let good_control = PhaseControlCost {
        gross_nanos: 2,
        elapsed_nanos: 2,
        calls: 1,
        ..PhaseControlCost::default()
    };
    let bad_worker = SeatWorkerCost {
        dequeue: SuccessfulDequeueCost {
            elapsed_nanos: 1,
            jobs: 0,
        },
        ..SeatWorkerCost::default()
    };
    let good_worker = SeatWorkerCost {
        dequeue: SuccessfulDequeueCost {
            elapsed_nanos: 2,
            jobs: 1,
        },
        execution: WorkerExecutionCost {
            gross_nanos: 2,
            elapsed_nanos: 2,
            jobs: 1,
            delivered: 1,
            diagnostic_preparations: 1,
            ..WorkerExecutionCost::default()
        },
    };

    let projection = update_delta::projection(good_projection, bad_projection);
    let observation = update_delta::observation(good_observation, bad_observation);
    let service = update_delta::service(good_service, bad_service);
    let control = update_delta::control(good_control, bad_control);
    let worker = update_delta::worker(good_worker, bad_worker);

    assert_eq!(projection, Err(DeltaError::InvalidBalance));
    assert_eq!(observation, Err(DeltaError::InvalidBalance));
    assert_eq!(service, Err(DeltaError::InvalidBalance));
    assert_eq!(control, Err(DeltaError::InvalidBalance));
    assert_eq!(worker, Err(DeltaError::InvalidBalance));
}

#[test]
fn individually_valid_snapshots_cannot_hide_invalid_zero_event_deltas() {
    let previous_projection = PhaseProjectionCost {
        elapsed_nanos: 1,
        attempts: 1,
        succeeded: 1,
        failed: 0,
    };
    let mut current_projection = previous_projection;
    current_projection.elapsed_nanos += 1;

    let previous_observation = PhaseObservationCost {
        gross_nanos: 2,
        elapsed_nanos: 2,
        calls: 2,
        ..PhaseObservationCost::default()
    };
    let mut current_observation = previous_observation;
    current_observation.native_admission_exclusions = 1;

    let previous_service = PhaseServiceCost {
        gross_nanos: 2,
        elapsed_nanos: 2,
        calls: 2,
        ..PhaseServiceCost::default()
    };
    let mut current_service = previous_service;
    current_service.output_calls = 1;

    let previous_control = PhaseControlCost {
        calls: 2,
        action_calls: 1,
        ..PhaseControlCost::default()
    };
    let mut current_control = previous_control;
    current_control.publication_calls = 1;

    let previous_worker = good_worker();
    let mut current_worker = previous_worker;
    current_worker.execution.gross_nanos += 1;
    current_worker.execution.elapsed_nanos += 1;

    let projection = update_delta::projection(current_projection, previous_projection);
    let observation = update_delta::observation(current_observation, previous_observation);
    let service = update_delta::service(current_service, previous_service);
    let control = update_delta::control(current_control, previous_control);
    let worker = update_delta::worker(current_worker, previous_worker);

    assert_eq!(projection, Err(DeltaError::InvalidBalance));
    assert_eq!(observation, Err(DeltaError::InvalidBalance));
    assert_eq!(service, Err(DeltaError::InvalidBalance));
    assert_eq!(control, Err(DeltaError::InvalidBalance));
    assert_eq!(worker, Err(DeltaError::InvalidBalance));
}

fn good_worker() -> SeatWorkerCost {
    SeatWorkerCost {
        dequeue: SuccessfulDequeueCost {
            elapsed_nanos: 2,
            jobs: 1,
        },
        execution: WorkerExecutionCost {
            gross_nanos: 2,
            elapsed_nanos: 2,
            jobs: 1,
            delivered: 1,
            diagnostic_preparations: 1,
            ..WorkerExecutionCost::default()
        },
    }
}
