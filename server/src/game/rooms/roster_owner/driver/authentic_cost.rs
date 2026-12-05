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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::game::rooms::roster_owner) struct AuthenticCostSnapshot {
    pub seats: [SeatSubmissionCost; 4],
    pub projection: [PhaseProjectionCost; 4],
    pub active: [bool; 4],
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
    active: [bool; 4],
}

impl AuthenticCost {
    pub(in crate::game::rooms::roster_owner) fn new() -> Self {
        Self {
            enabled: false,
            seats: [SeatSubmissionCost::default(); 4],
            projection: [PhaseProjectionCost::default(); 4],
            active: [false; 4],
        }
    }

    pub(in crate::game::rooms::roster_owner) fn begin(&self, seat: SeatId) -> Option<Instant> {
        self.begin_with(seat, Instant::now)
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
    }

    fn disable_without_snapshot(&mut self) {
        self.enabled = false;
        self.active = [false; 4];
        self.seats = [SeatSubmissionCost::default(); 4];
        self.projection = [PhaseProjectionCost::default(); 4];
    }

    fn take(&mut self) -> Option<AuthenticCostSnapshot> {
        self.enabled.then(|| {
            let snapshot = AuthenticCostSnapshot {
                seats: self.seats,
                projection: self.projection,
                active: self.active,
            };
            self.seats = [SeatSubmissionCost::default(); 4];
            self.projection = [PhaseProjectionCost::default(); 4];
            snapshot
        })
    }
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
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, time::Duration};

    use super::*;

    #[test]
    fn fixed_ledger_accumulates_exact_elapsed_and_outcomes_by_physical_seat() {
        let mut ledger = AuthenticCost::new();
        ledger.enable([false, false, true, false]);
        let origin = Instant::now();

        let first = ledger.begin_with(SeatId::Three, || origin);
        ledger.finish_with(SeatId::Three, SubmissionKind::Ordinary, first, true, || {
            origin + Duration::from_nanos(17)
        });
        let second = ledger.begin_with(SeatId::Three, || origin + Duration::from_nanos(20));
        ledger.finish_with(
            SeatId::Three,
            SubmissionKind::Ordinary,
            second,
            false,
            || origin + Duration::from_nanos(29),
        );

        assert_eq!(
            ledger.take().unwrap().seats[SeatId::Three.index()].ordinary,
            PhaseSubmissionCost {
                elapsed_nanos: 26,
                attempts: 2,
                enqueued: 1,
                declined: 1,
            }
        );
    }

    #[test]
    fn disabled_or_inactive_ledger_never_calls_the_clock() {
        let mut ledger = AuthenticCost::new();
        let calls = Cell::new(0);
        let started = ledger.begin_with(SeatId::One, || {
            calls.set(calls.get() + 1);
            Instant::now()
        });
        ledger.finish_with(
            SeatId::One,
            SubmissionKind::Ordinary,
            started,
            false,
            || {
                calls.set(calls.get() + 1);
                Instant::now()
            },
        );
        ledger.enable([false, true, false, false]);
        let inactive = ledger.begin_with(SeatId::One, || {
            calls.set(calls.get() + 1);
            Instant::now()
        });

        assert!(started.is_none());
        assert!(inactive.is_none());
        assert_eq!(calls.get(), 0);
    }

    #[test]
    fn take_resets_counts_but_preserves_enablement_and_active_seats() {
        let mut ledger = AuthenticCost::new();
        ledger.enable([false, true, false, true]);
        let origin = Instant::now();
        let started = ledger.begin_with(SeatId::Two, || origin);
        ledger.finish_with(SeatId::Two, SubmissionKind::Refuge, started, true, || {
            origin + Duration::from_nanos(5)
        });
        let projection_started = ledger.begin_with(SeatId::Four, || origin);
        ledger.finish_projection_with(SeatId::Four, projection_started, false, || {
            origin + Duration::from_nanos(7)
        });

        let first = ledger.take().unwrap();
        let second = ledger.take().unwrap();
        assert_eq!(first.active, [false, true, false, true]);
        assert_eq!(first.seats[1].refuge.attempts, 1);
        assert_eq!(first.projection[3].attempts, 1);
        assert_eq!(first.projection[3].failed, 1);
        assert_eq!(second.active, first.active);
        assert_eq!(second.seats, [SeatSubmissionCost::default(); 4]);
        assert_eq!(second.projection, [PhaseProjectionCost::default(); 4]);
    }
}
