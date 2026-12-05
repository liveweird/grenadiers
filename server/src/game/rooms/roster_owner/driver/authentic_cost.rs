use std::time::Instant;

use grenadiers_core::{cpu::Observation, game::SeatId, room::CpuProfile};
use serde::Serialize;

use super::Driver;
use crate::game::rooms::roster_runtime::RosterRuntimeError;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner) struct PhaseSubmissionCost {
    pub elapsed_nanos: u64,
    pub attempts: u64,
    pub enqueued: u64,
    pub declined: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner) struct SeatSubmissionCost {
    pub ordinary: PhaseSubmissionCost,
    pub refuge: PhaseSubmissionCost,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner) struct PhaseProjectionCost {
    pub elapsed_nanos: u64,
    pub attempts: u64,
    pub succeeded: u64,
    pub failed: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner) struct PhaseObservationCost {
    pub gross_nanos: u64,
    pub diagnostic_excluded_nanos: u64,
    pub native_admission_excluded_nanos: u64,
    pub elapsed_nanos: u64,
    pub calls: u64,
    pub diagnostic_exclusions: u64,
    pub native_admission_exclusions: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::game::rooms::roster_owner) struct AuthenticCostSnapshot {
    pub seats: [SeatSubmissionCost; 4],
    pub projection: [PhaseProjectionCost; 4],
    pub observation: [PhaseObservationCost; 4],
    pub active: [bool; 4],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::game::rooms::roster_owner) struct ObservationExclusions {
    pub diagnostic_nanos: u64,
    pub diagnostic_exclusions: u64,
}

struct ActiveObservation {
    seat: SeatId,
    started: Instant,
    native_admission_excluded_nanos: u64,
    native_admission_exclusions: u64,
}

#[derive(Clone, Copy)]
pub(in crate::game::rooms::roster_owner) enum SubmissionKind {
    Ordinary,
    Refuge,
}

pub(in crate::game::rooms::roster_owner) struct AuthenticCost {
    enabled: bool,
    seats: [SeatSubmissionCost; 4],
    projection: [PhaseProjectionCost; 4],
    observation: [PhaseObservationCost; 4],
    active: [bool; 4],
    active_observation: Option<ActiveObservation>,
    observation_clock: fn() -> Instant,
}

impl AuthenticCost {
    pub(in crate::game::rooms::roster_owner) fn new() -> Self {
        Self {
            enabled: false,
            seats: [SeatSubmissionCost::default(); 4],
            projection: [PhaseProjectionCost::default(); 4],
            observation: [PhaseObservationCost::default(); 4],
            active: [false; 4],
            active_observation: None,
            observation_clock: Instant::now,
        }
    }

    pub(in crate::game::rooms::roster_owner) fn begin(&self, seat: SeatId) -> Option<Instant> {
        self.begin_with(seat, Instant::now)
    }

    pub(in crate::game::rooms::roster_owner) fn begin_observation(&mut self, seat: SeatId) -> bool {
        self.begin_observation_with(seat, self.observation_clock)
    }

    fn begin_observation_with(&mut self, seat: SeatId, clock: impl FnOnce() -> Instant) -> bool {
        if !self.enabled || !self.active[seat.index()] {
            return false;
        }
        debug_assert!(self.active_observation.is_none());
        self.active_observation = Some(ActiveObservation {
            seat,
            started: clock(),
            native_admission_excluded_nanos: 0,
            native_admission_exclusions: 0,
        });
        true
    }

    pub(in crate::game::rooms::roster_owner) fn finish_observation(
        &mut self,
        exclusions: ObservationExclusions,
    ) {
        self.finish_observation_with(exclusions, self.observation_clock);
    }

    fn finish_observation_with(
        &mut self,
        exclusions: ObservationExclusions,
        clock: impl FnOnce() -> Instant,
    ) {
        let Some(active) = self.active_observation.take() else {
            return;
        };
        let gross = nanos(clock().saturating_duration_since(active.started).as_nanos());
        let phase = &mut self.observation[active.seat.index()];
        phase.gross_nanos = phase.gross_nanos.saturating_add(gross);
        phase.diagnostic_excluded_nanos = phase
            .diagnostic_excluded_nanos
            .saturating_add(exclusions.diagnostic_nanos);
        phase.native_admission_excluded_nanos = phase
            .native_admission_excluded_nanos
            .saturating_add(active.native_admission_excluded_nanos);
        phase.elapsed_nanos = phase.elapsed_nanos.saturating_add(
            gross.saturating_sub(
                exclusions
                    .diagnostic_nanos
                    .saturating_add(active.native_admission_excluded_nanos),
            ),
        );
        phase.calls = phase.calls.saturating_add(1);
        phase.diagnostic_exclusions = phase
            .diagnostic_exclusions
            .saturating_add(exclusions.diagnostic_exclusions);
        phase.native_admission_exclusions = phase
            .native_admission_exclusions
            .saturating_add(active.native_admission_exclusions);
    }

    pub(in crate::game::rooms::roster_owner) fn begin_native_admission(
        &self,
        seat: SeatId,
    ) -> Option<Instant> {
        self.begin_native_admission_with(seat, self.observation_clock)
    }

    fn begin_native_admission_with(
        &self,
        seat: SeatId,
        clock: impl FnOnce() -> Instant,
    ) -> Option<Instant> {
        self.active_observation
            .as_ref()
            .is_some_and(|active| active.seat == seat)
            .then(clock)
    }

    pub(in crate::game::rooms::roster_owner) fn finish_native_admission(
        &mut self,
        seat: SeatId,
        started: Option<Instant>,
    ) {
        self.finish_native_admission_with(seat, started, self.observation_clock);
    }

    pub(in crate::game::rooms::roster_owner) const fn observation_clock(&self) -> fn() -> Instant {
        self.observation_clock
    }

    #[cfg(test)]
    fn set_observation_clock_for_test(&mut self, clock: fn() -> Instant) {
        self.observation_clock = clock;
    }

    fn finish_native_admission_with(
        &mut self,
        seat: SeatId,
        started: Option<Instant>,
        clock: impl FnOnce() -> Instant,
    ) {
        let Some(started) = started else {
            return;
        };
        let Some(active) = self
            .active_observation
            .as_mut()
            .filter(|active| active.seat == seat)
        else {
            return;
        };
        let elapsed = nanos(clock().saturating_duration_since(started).as_nanos());
        active.native_admission_excluded_nanos = active
            .native_admission_excluded_nanos
            .saturating_add(elapsed);
        active.native_admission_exclusions = active.native_admission_exclusions.saturating_add(1);
    }

    fn begin_with(&self, seat: SeatId, clock: impl FnOnce() -> Instant) -> Option<Instant> {
        (self.enabled && self.active[seat.index()]).then(clock)
    }

    pub(in crate::game::rooms::roster_owner) fn finish(
        &mut self,
        seat: SeatId,
        kind: SubmissionKind,
        started: Option<Instant>,
        enqueued: bool,
    ) {
        self.finish_with(seat, kind, started, enqueued, Instant::now);
    }

    pub(in crate::game::rooms::roster_owner) fn measure_projection<E>(
        &mut self,
        seat: SeatId,
        projection: impl FnOnce() -> Result<Observation, E>,
    ) -> Result<Observation, E> {
        self.measure_projection_with(seat, projection, Instant::now)
    }

    pub(in crate::game::rooms::roster_owner) fn measure_projection_with<E>(
        &mut self,
        seat: SeatId,
        projection: impl FnOnce() -> Result<Observation, E>,
        mut clock: impl FnMut() -> Instant,
    ) -> Result<Observation, E> {
        let started = self.begin_with(seat, &mut clock);
        let result = projection();
        let succeeded = result.is_ok();
        self.finish_projection_with(seat, started, succeeded, clock);
        result
    }

    fn finish_with(
        &mut self,
        seat: SeatId,
        kind: SubmissionKind,
        started: Option<Instant>,
        enqueued: bool,
        clock: impl FnOnce() -> Instant,
    ) {
        let Some(started) = started else {
            return;
        };
        let elapsed = clock().saturating_duration_since(started).as_nanos();
        let phase = match kind {
            SubmissionKind::Ordinary => &mut self.seats[seat.index()].ordinary,
            SubmissionKind::Refuge => &mut self.seats[seat.index()].refuge,
        };
        phase.elapsed_nanos = phase
            .elapsed_nanos
            .saturating_add(elapsed.min(u128::from(u64::MAX)) as u64);
        if enqueued {
            phase.enqueued = phase.enqueued.saturating_add(1);
        } else {
            phase.declined = phase.declined.saturating_add(1);
        }
        phase.attempts = phase.enqueued.saturating_add(phase.declined);
    }

    fn finish_projection_with(
        &mut self,
        seat: SeatId,
        started: Option<Instant>,
        succeeded: bool,
        clock: impl FnOnce() -> Instant,
    ) {
        let Some(started) = started else {
            return;
        };
        let elapsed = clock().saturating_duration_since(started).as_nanos();
        let phase = &mut self.projection[seat.index()];
        phase.elapsed_nanos = phase
            .elapsed_nanos
            .saturating_add(elapsed.min(u128::from(u64::MAX)) as u64);
        if succeeded {
            phase.succeeded = phase.succeeded.saturating_add(1);
        } else {
            phase.failed = phase.failed.saturating_add(1);
        }
        phase.attempts = phase.succeeded.saturating_add(phase.failed);
    }

    fn enable(&mut self, active: [bool; 4]) {
        self.enabled = true;
        self.active = active;
        self.seats = [SeatSubmissionCost::default(); 4];
        self.projection = [PhaseProjectionCost::default(); 4];
        self.observation = [PhaseObservationCost::default(); 4];
        self.active_observation = None;
    }

    fn disable_without_snapshot(&mut self) {
        self.enabled = false;
        self.active = [false; 4];
        self.seats = [SeatSubmissionCost::default(); 4];
        self.projection = [PhaseProjectionCost::default(); 4];
        self.observation = [PhaseObservationCost::default(); 4];
        self.active_observation = None;
    }

    fn take(&mut self) -> Option<AuthenticCostSnapshot> {
        self.enabled.then(|| {
            let snapshot = AuthenticCostSnapshot {
                seats: self.seats,
                projection: self.projection,
                observation: self.observation,
                active: self.active,
            };
            self.seats = [SeatSubmissionCost::default(); 4];
            self.projection = [PhaseProjectionCost::default(); 4];
            self.observation = [PhaseObservationCost::default(); 4];
            snapshot
        })
    }
}

fn nanos(value: u128) -> u64 {
    value.min(u128::from(u64::MAX)) as u64
}

impl Driver {
    pub(in crate::game::rooms::roster_owner) fn enable_authentic_cost_for_experiment(
        &mut self,
    ) -> Result<(), RosterRuntimeError> {
        let mut active = [false; 4];
        for cpu in &self.cpus {
            let seat = cpu.seat();
            if !matches!(
                cpu.profile(),
                CpuProfile::HARD_V70 | CpuProfile::RECOVERY_V62_STANDARD
            ) || active[seat.index()]
            {
                self.authentic_cost.disable_without_snapshot();
                return Err(RosterRuntimeError::UnsupportedConfiguration);
            }
            active[seat.index()] = true;
        }
        if self.cpus.is_empty() {
            self.authentic_cost.disable_without_snapshot();
            return Err(RosterRuntimeError::UnsupportedConfiguration);
        }
        self.authentic_cost.enable(active);
        Ok(())
    }

    pub(in crate::game::rooms::roster_owner) fn take_authentic_cost_for_experiment(
        &mut self,
    ) -> Option<AuthenticCostSnapshot> {
        self.authentic_cost.take()
    }

    pub(in crate::game::rooms::roster_owner) fn disable_authentic_cost_for_experiment(
        &mut self,
    ) -> Option<AuthenticCostSnapshot> {
        let snapshot = self.authentic_cost.take();
        self.authentic_cost.disable_without_snapshot();
        snapshot
    }

    #[cfg(test)]
    pub(in crate::game::rooms::roster_owner) fn set_authentic_observation_clock_for_test(
        &mut self,
        clock: fn() -> Instant,
    ) {
        self.authentic_cost.set_observation_clock_for_test(clock);
    }
}

#[cfg(test)]
#[path = "authentic_cost_observation_tests.rs"]
mod tests;
