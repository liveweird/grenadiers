use grenadiers_core::{
    cpu::Observation,
    game::{EntityId, SeatId, StepEventKind},
};

use super::super::super::super::roster_runtime::{
    EvaluationOperation, RosterRuntime, RosterRuntimeInspection,
};

pub(super) const MAX_CAPTURED_OPERATIONS: usize = 32_768;

pub(super) enum CaptureOutcome {
    NoFocalDeath,
    Unsupported(String),
    Sealed(Box<CapturedFork>),
}

pub(super) struct CaptureResult {
    pub(super) outcome: CaptureOutcome,
    pub(super) capture_time_nanos: u64,
}

pub(super) struct CapturedFork {
    pub(super) runtime: RosterRuntime,
    pub(super) observation: Observation,
    pub(super) operations: Vec<CapturedOperation>,
    pub(super) expected: RosterRuntimeInspection,
    pub(super) focal_seat: SeatId,
    pub(super) reference_seat: SeatId,
    pub(super) focal_actor: EntityId,
    pub(super) checkpoint_update: u64,
    pub(super) checkpoint_tick: u64,
    pub(super) death_update: u64,
    pub(super) death_tick: u64,
}

struct RuntimeCheckpoint {
    running_update: u64,
    physical_tick: u64,
    runtime: RosterRuntime,
    observation: Observation,
}

pub(super) struct CaptureState {
    focal_seat: SeatId,
    reference_seat: SeatId,
    log: CaptureLog,
    checkpoints: Vec<RuntimeCheckpoint>,
    failure: Option<String>,
    sealed: Option<CapturedFork>,
    capture_time_nanos: u64,
}

impl CaptureState {
    pub(super) fn new(focal_seat: SeatId, reference_seat: SeatId) -> Self {
        Self {
            focal_seat,
            reference_seat,
            log: CaptureLog::default(),
            checkpoints: Vec::new(),
            failure: None,
            sealed: None,
            capture_time_nanos: 0,
        }
    }

    pub(super) fn begin_publication_slot(
        &mut self,
        runtime: &RosterRuntime,
        observation: &Observation,
    ) {
        let started = std::time::Instant::now();
        self.begin_publication_slot_inner(runtime, observation);
        self.record_time(started);
    }

    fn begin_publication_slot_inner(&mut self, runtime: &RosterRuntime, observation: &Observation) {
        if self.failure.is_some() || self.sealed.is_some() {
            return;
        }
        let Some(state) = runtime.state_for_test() else {
            self.fail("death intervention checkpoint has no running state");
            return;
        };
        if let Err(error) = super::intervention_scope::validate_supported_state(state) {
            self.fail(error);
            return;
        }
        let running_update = state.running_updates();
        if running_update.is_multiple_of(60) {
            if let Err(error) = self.log.checkpoint(running_update) {
                self.fail(error);
                return;
            }
            self.checkpoints.push(RuntimeCheckpoint {
                running_update,
                physical_tick: state.tick().0,
                runtime: runtime.clone(),
                observation: observation.clone(),
            });
            if self.checkpoints.len() > 2 {
                self.checkpoints.remove(0);
            }
        }
        if let Err(error) = self.log.slot(running_update) {
            self.fail(error);
        }
    }

    pub(super) fn record_operations(&mut self, operations: &[EvaluationOperation]) {
        let started = std::time::Instant::now();
        self.record_operations_inner(operations);
        self.record_time(started);
    }

    fn record_operations_inner(&mut self, operations: &[EvaluationOperation]) {
        if self.failure.is_some() || self.sealed.is_some() {
            return;
        }
        if let Err(error) = self.log.operations(operations.iter().copied()) {
            self.fail(error);
        }
    }

    pub(super) fn seal_after_trace(&mut self, runtime: &RosterRuntime) {
        let started = std::time::Instant::now();
        self.seal_after_trace_inner(runtime);
        self.record_time(started);
    }

    fn seal_after_trace_inner(&mut self, runtime: &RosterRuntime) {
        if self.failure.is_some() || self.sealed.is_some() {
            return;
        }
        let Some((_, report)) = runtime.last_step_trace_for_test() else {
            return;
        };
        if !report.events.iter().any(|event| {
            matches!(event.kind, StepEventKind::ActorEliminated { seat, .. } if seat == self.focal_seat)
        }) {
            return;
        }
        let Some(state) = runtime.state_for_test() else {
            self.fail("death intervention seal has no state");
            return;
        };
        if let Err(error) = super::intervention_scope::validate_supported_state(state) {
            self.fail(error);
            return;
        }
        let death_update = state.running_updates();
        let updates: Vec<_> = self
            .checkpoints
            .iter()
            .map(|checkpoint| checkpoint.running_update)
            .collect();
        let Some(selected) = select_checkpoint_update(&updates, death_update) else {
            self.fail("death intervention death preceded first checkpoint");
            return;
        };
        let checkpoint = self
            .checkpoints
            .iter()
            .find(|checkpoint| checkpoint.running_update == selected)
            .expect("selected retained checkpoint");
        let Some(operations) = self.log.operations_from(selected) else {
            self.fail("death intervention checkpoint operation offset missing");
            return;
        };
        self.sealed = Some(CapturedFork {
            runtime: checkpoint.runtime.clone(),
            observation: checkpoint.observation.clone(),
            operations: operations.to_vec(),
            expected: runtime.replay_inspection(),
            focal_seat: self.focal_seat,
            reference_seat: self.reference_seat,
            focal_actor: state.actors()[self.focal_seat.index()].id(),
            checkpoint_update: checkpoint.running_update,
            checkpoint_tick: checkpoint.physical_tick,
            death_update,
            death_tick: state.tick().0,
        });
    }

    pub(super) fn finish(self) -> CaptureResult {
        let outcome = if let Some(failure) = self.failure {
            CaptureOutcome::Unsupported(failure)
        } else if let Some(fork) = self.sealed {
            CaptureOutcome::Sealed(Box::new(fork))
        } else {
            CaptureOutcome::NoFocalDeath
        };
        CaptureResult {
            outcome,
            capture_time_nanos: self.capture_time_nanos,
        }
    }

    fn fail(&mut self, diagnostic: impl Into<String>) {
        self.failure.get_or_insert_with(|| diagnostic.into());
    }

    fn record_time(&mut self, started: std::time::Instant) {
        self.capture_time_nanos = self
            .capture_time_nanos
            .saturating_add(u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CapturedOperation {
    PublicationSlot { running_update: u64 },
    Ordinary(EvaluationOperation),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CheckpointOffset {
    running_update: u64,
    operation_start: usize,
}

#[derive(Default)]
pub(super) struct CaptureLog {
    checkpoints: Vec<CheckpointOffset>,
    operations: Vec<CapturedOperation>,
    ordinary_operations: usize,
}

impl CaptureLog {
    pub(super) fn checkpoint(&mut self, running_update: u64) -> Result<(), &'static str> {
        if let Some(previous) = self.checkpoints.last()
            && running_update != previous.running_update.saturating_add(60)
        {
            return Err("death intervention checkpoint discontinuity");
        }
        self.checkpoints.push(CheckpointOffset {
            running_update,
            operation_start: self.operations.len(),
        });
        if self.checkpoints.len() > 2 {
            self.checkpoints.remove(0);
            let discarded = self.checkpoints[0].operation_start;
            self.operations.drain(..discarded);
            for checkpoint in &mut self.checkpoints {
                checkpoint.operation_start -= discarded;
            }
            self.ordinary_operations = self
                .operations
                .iter()
                .filter(|operation| matches!(operation, CapturedOperation::Ordinary(_)))
                .count();
        }
        Ok(())
    }

    pub(super) fn slot(&mut self, running_update: u64) -> Result<(), &'static str> {
        if self.checkpoints.is_empty() {
            return Err("death intervention slot preceded first checkpoint");
        }
        self.operations
            .push(CapturedOperation::PublicationSlot { running_update });
        Ok(())
    }

    pub(super) fn operations(
        &mut self,
        operations: impl IntoIterator<Item = EvaluationOperation>,
    ) -> Result<(), &'static str> {
        for operation in operations {
            if self.ordinary_operations == MAX_CAPTURED_OPERATIONS {
                return Err("death intervention operation cap exceeded");
            }
            self.operations.push(CapturedOperation::Ordinary(operation));
            self.ordinary_operations += 1;
        }
        Ok(())
    }

    pub(super) fn operations_from(&self, checkpoint_update: u64) -> Option<&[CapturedOperation]> {
        let checkpoint = self
            .checkpoints
            .iter()
            .find(|checkpoint| checkpoint.running_update == checkpoint_update)?;
        Some(&self.operations[checkpoint.operation_start..])
    }

    pub(super) fn checkpoint_updates(&self) -> [u64; 2] {
        [
            self.checkpoints
                .first()
                .map_or(0, |value| value.running_update),
            self.checkpoints
                .last()
                .map_or(0, |value| value.running_update),
        ]
    }

    pub(super) const fn ordinary_operation_count(&self) -> usize {
        self.ordinary_operations
    }
}

pub(super) fn select_checkpoint_update(checkpoints: &[u64], death_update: u64) -> Option<u64> {
    let maximum = death_update.saturating_sub(60);
    checkpoints
        .iter()
        .rev()
        .copied()
        .find(|update| *update <= maximum)
        .or_else(|| checkpoints.first().copied())
}
