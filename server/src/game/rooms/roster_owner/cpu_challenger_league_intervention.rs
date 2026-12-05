use grenadiers_core::cpu::MovementIntent;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct MovementSegment {
    pub(super) switch_offset: u16,
    pub(super) movement: MovementIntent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct MovementTape {
    pub(super) label: String,
    pub(super) segments: Vec<MovementSegment>,
}

impl MovementTape {
    pub(super) fn movement_at(&self, offset: u64) -> Option<MovementIntent> {
        self.segments
            .iter()
            .rev()
            .find(|segment| u64::from(segment.switch_offset) <= offset)
            .map(|segment| segment.movement)
    }

    pub(super) fn validate(&self) -> Result<(), &'static str> {
        if self.segments.is_empty() || self.segments.len() > 3 {
            return Err("movement tape must contain one to three segments");
        }
        if self.segments[0].switch_offset != 0 {
            return Err("movement tape must begin at checkpoint offset zero");
        }
        if self
            .segments
            .windows(2)
            .any(|pair| pair[0].switch_offset >= pair[1].switch_offset)
        {
            return Err("movement tape segments must be strictly ordered");
        }
        if self
            .segments
            .iter()
            .any(|segment| segment.switch_offset > 120 || segment.switch_offset % 3 != 0)
        {
            return Err("movement tape switches must be cadence-aligned and at most 120");
        }
        if self.segments.last().map(|segment| segment.movement) != Some(MovementIntent::Stop) {
            return Err("movement tape must end with Stop");
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum InterventionStatus {
    NoFocalDeath,
    Unsupported,
    NoRescue,
    Rescue,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AttemptOutcome {
    Rescue,
    FocalDied,
    LateHazard,
    Unsupported,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct InterventionAttempt {
    pub(super) tape: MovementTape,
    pub(super) outcome: AttemptOutcome,
    pub(super) terminal_result: Option<String>,
    pub(super) endpoint_tick: u64,
    pub(super) endpoint_x: i32,
    pub(super) endpoint_y: i32,
    pub(super) focal_alive: bool,
    pub(super) physical_moved_updates: u16,
    pub(super) eof_stop_admission_tick: Option<u64>,
    pub(super) diagnostic: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SuccessfulEndpoint {
    pub(super) tick: u64,
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) physical_moved_updates: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DeathInterventionReport {
    pub(super) status: InterventionStatus,
    pub(super) checkpoint_tick: Option<u64>,
    pub(super) checkpoint_lead_updates: Option<u64>,
    pub(super) original_death_tick: Option<u64>,
    pub(super) control_replay_exact: bool,
    pub(super) validation_end_tick: Option<u64>,
    pub(super) actual_endpoint_tick: Option<u64>,
    pub(super) declared_eof_stop_admission_tick: Option<u64>,
    pub(super) capture_time_nanos: u64,
    pub(super) replay_time_nanos: u64,
    pub(super) generated_attempts: usize,
    pub(super) completed_attempts: usize,
    pub(super) unsupported_attempts: usize,
    pub(super) attempts: Vec<InterventionAttempt>,
    pub(super) successful_tape: Option<MovementTape>,
    pub(super) successful_endpoint: Option<SuccessfulEndpoint>,
    pub(super) diagnostic: Option<String>,
}

impl DeathInterventionReport {
    pub(super) fn unsupported(diagnostic: impl Into<String>) -> Self {
        Self {
            status: InterventionStatus::Unsupported,
            checkpoint_tick: None,
            checkpoint_lead_updates: None,
            original_death_tick: None,
            control_replay_exact: false,
            validation_end_tick: None,
            actual_endpoint_tick: None,
            declared_eof_stop_admission_tick: None,
            capture_time_nanos: 0,
            replay_time_nanos: 0,
            generated_attempts: 0,
            completed_attempts: 0,
            unsupported_attempts: 0,
            attempts: Vec::new(),
            successful_tape: None,
            successful_endpoint: None,
            diagnostic: Some(diagnostic.into()),
        }
    }

    pub(super) fn artifact(&self) -> serde_json::Value {
        serde_json::json!({
            "status": status_name(self.status),
            "checkpointTick": self.checkpoint_tick,
            "checkpointLeadUpdates": self.checkpoint_lead_updates,
            "originalDeathTick": self.original_death_tick,
            "controlReplayExact": self.control_replay_exact,
            "validationEndTick": self.validation_end_tick,
            "actualEndpointTick": self.actual_endpoint_tick,
            "declaredEofStopAdmissionTick": self.declared_eof_stop_admission_tick,
            "captureTimeNanos": self.capture_time_nanos,
            "replayTimeNanos": self.replay_time_nanos,
            "generatedAttempts": self.generated_attempts,
            "completedAttempts": self.completed_attempts,
            "unsupportedAttempts": self.unsupported_attempts,
            "attempts": self.attempts.iter().map(attempt_artifact).collect::<Vec<_>>(),
            "successfulTape": self.successful_tape.as_ref().map(tape_artifact),
            "successfulEndpoint": self.successful_endpoint.map(|endpoint| serde_json::json!({
                "tick": endpoint.tick,
                "x": endpoint.x,
                "y": endpoint.y,
                "focalAlive": true,
                "physicalMovedUpdates": endpoint.physical_moved_updates,
            })),
            "diagnostic": self.diagnostic.as_deref(),
        })
    }
}

fn attempt_artifact(attempt: &InterventionAttempt) -> serde_json::Value {
    serde_json::json!({
        "tape": tape_artifact(&attempt.tape),
        "outcome": outcome_name(attempt.outcome),
        "terminalResult": attempt.terminal_result.as_deref(),
        "endpointTick": attempt.endpoint_tick,
        "endpointX": attempt.endpoint_x,
        "endpointY": attempt.endpoint_y,
        "focalAlive": attempt.focal_alive,
        "physicalMovedUpdates": attempt.physical_moved_updates,
        "eofStopAdmissionTick": attempt.eof_stop_admission_tick,
        "diagnostic": attempt.diagnostic.as_deref(),
    })
}

fn tape_artifact(tape: &MovementTape) -> serde_json::Value {
    serde_json::json!({
        "label": tape.label.as_str(),
        "segments": tape.segments.iter().map(|segment| serde_json::json!({
            "switchOffset": segment.switch_offset,
            "movement": movement_name(segment.movement),
        })).collect::<Vec<_>>(),
    })
}

const fn movement_name(movement: MovementIntent) -> &'static str {
    match movement {
        MovementIntent::Stop => "stop",
        MovementIntent::Direction(grenadiers_core::game::Direction::North) => "north",
        MovementIntent::Direction(grenadiers_core::game::Direction::East) => "east",
        MovementIntent::Direction(grenadiers_core::game::Direction::South) => "south",
        MovementIntent::Direction(grenadiers_core::game::Direction::West) => "west",
    }
}

const fn status_name(status: InterventionStatus) -> &'static str {
    match status {
        InterventionStatus::NoFocalDeath => "noFocalDeath",
        InterventionStatus::Unsupported => "unsupported",
        InterventionStatus::NoRescue => "noRescue",
        InterventionStatus::Rescue => "rescue",
    }
}

const fn outcome_name(outcome: AttemptOutcome) -> &'static str {
    match outcome {
        AttemptOutcome::Rescue => "rescue",
        AttemptOutcome::FocalDied => "focalDied",
        AttemptOutcome::LateHazard => "lateHazard",
        AttemptOutcome::Unsupported => "unsupported",
    }
}

pub(super) fn evaluate_capture(
    capture: super::intervention_capture::CaptureResult,
) -> DeathInterventionReport {
    let capture_time_nanos = capture.capture_time_nanos;
    let mut report = match capture.outcome {
        super::intervention_capture::CaptureOutcome::NoFocalDeath => {
            let mut report = DeathInterventionReport::unsupported(
                "focal was not eliminated within the original case bound",
            );
            report.status = InterventionStatus::NoFocalDeath;
            report
        }
        super::intervention_capture::CaptureOutcome::Unsupported(diagnostic) => {
            DeathInterventionReport::unsupported(diagnostic)
        }
        super::intervention_capture::CaptureOutcome::Sealed(fork) => {
            let started = std::time::Instant::now();
            let tapes = super::intervention_tapes::generate_intervention_tapes(&fork.observation);
            let mut report = evaluate_fork(*fork, tapes);
            report.replay_time_nanos =
                u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX);
            report
        }
    };
    report.capture_time_nanos = capture_time_nanos;
    report
}

#[cfg(test)]
pub(super) fn evaluate_test_fork(
    fork: super::intervention_capture::CapturedFork,
    tapes: Vec<MovementTape>,
) -> DeathInterventionReport {
    let started = std::time::Instant::now();
    let mut report = evaluate_fork(fork, tapes);
    report.replay_time_nanos = u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX);
    report
}

fn evaluate_fork(
    fork: super::intervention_capture::CapturedFork,
    tapes: Vec<MovementTape>,
) -> DeathInterventionReport {
    let lead = fork.death_update.saturating_sub(fork.checkpoint_update);
    let validation_end_tick = fork.checkpoint_tick.checked_add(360);
    let mut report = DeathInterventionReport {
        status: InterventionStatus::NoRescue,
        checkpoint_tick: Some(fork.checkpoint_tick),
        checkpoint_lead_updates: Some(lead),
        original_death_tick: Some(fork.death_tick),
        control_replay_exact: false,
        validation_end_tick,
        actual_endpoint_tick: Some(fork.death_tick),
        declared_eof_stop_admission_tick: None,
        capture_time_nanos: 0,
        replay_time_nanos: 0,
        generated_attempts: tapes.len(),
        completed_attempts: 0,
        unsupported_attempts: 0,
        attempts: Vec::new(),
        successful_tape: None,
        successful_endpoint: None,
        diagnostic: None,
    };
    if validation_end_tick.is_none() {
        report.status = InterventionStatus::Unsupported;
        report.diagnostic = Some("death intervention validation tick overflow".to_owned());
        return report;
    }
    if let Err(diagnostic) = super::intervention_scope::validate_fork_scope(&fork) {
        report.status = InterventionStatus::Unsupported;
        report.diagnostic = Some(diagnostic);
        return report;
    }
    if tapes.is_empty() || tapes.len() > 21 {
        report.status = InterventionStatus::Unsupported;
        report.diagnostic =
            Some("death intervention tape family must contain 1 to 21 tapes".to_owned());
        return report;
    }
    for (index, tape) in tapes.iter().enumerate() {
        if let Err(diagnostic) = tape.validate() {
            report.status = InterventionStatus::Unsupported;
            report.diagnostic = Some(format!(
                "invalid intervention tape {}: {diagnostic}",
                tape.label
            ));
            return report;
        }
        if tapes[..index]
            .iter()
            .any(|previous| previous.segments == tape.segments)
        {
            report.status = InterventionStatus::Unsupported;
            report.diagnostic =
                Some("death intervention tape family contains duplicates".to_owned());
            return report;
        }
    }
    if let Err(diagnostic) = super::intervention_replay::replay_control(&fork) {
        report.status = InterventionStatus::Unsupported;
        report.diagnostic = Some(diagnostic);
        return report;
    }
    report.control_replay_exact = true;

    for tape in tapes {
        let attempt = super::intervention_replay::run_tape(&fork, tape);
        report.actual_endpoint_tick = Some(attempt.endpoint_tick);
        if report.declared_eof_stop_admission_tick.is_none() {
            report.declared_eof_stop_admission_tick = attempt.eof_stop_admission_tick;
        }
        if attempt.outcome == AttemptOutcome::Unsupported {
            report.unsupported_attempts += 1;
        } else {
            report.completed_attempts += 1;
        }
        let rescued = attempt.outcome == AttemptOutcome::Rescue;
        if rescued {
            report.successful_tape = Some(attempt.tape.clone());
            report.successful_endpoint = Some(SuccessfulEndpoint {
                tick: attempt.endpoint_tick,
                x: attempt.endpoint_x,
                y: attempt.endpoint_y,
                physical_moved_updates: attempt.physical_moved_updates,
            });
        }
        report.attempts.push(attempt);
        if rescued {
            report.status = InterventionStatus::Rescue;
            return report;
        }
    }
    if report.unsupported_attempts > 0 {
        report.status = InterventionStatus::Unsupported;
        report.diagnostic =
            Some("one or more bounded intervention attempts were unsupported".to_owned());
    }
    report
}
