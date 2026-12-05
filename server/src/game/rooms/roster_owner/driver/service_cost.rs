use std::time::Instant;

use grenadiers_core::game::SeatId;
use serde::Serialize;

use super::{AuthenticCost, nanos};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner) struct PhaseServiceCost {
    pub gross_nanos: u64,
    pub diagnostic_excluded_nanos: u64,
    pub native_boundary_excluded_nanos: u64,
    pub elapsed_nanos: u64,
    pub calls: u64,
    pub diagnostic_exclusions: u64,
    pub output_calls: u64,
    pub input_fence_calls: u64,
    pub manual_id_calls: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::game::rooms::roster_owner::driver) struct ServiceDiagnosticExclusions {
    pub nanos: u64,
    pub exclusions: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::game::rooms::roster_owner::driver) enum NativeServiceKind {
    Output,
    InputFence,
    ManualId,
}

pub(super) struct ActiveService {
    seat: SeatId,
    started: Instant,
    driver_diagnostic_nanos: u64,
    driver_diagnostic_exclusions: u64,
    native_boundary_excluded_nanos: u64,
    output_calls: u64,
    input_fence_calls: u64,
    manual_id_calls: u64,
}

impl AuthenticCost {
    pub(in crate::game::rooms::roster_owner::driver) fn begin_service(
        &mut self,
        seat: SeatId,
    ) -> bool {
        self.begin_service_with(seat, self.observation_clock)
    }

    pub(super) fn begin_service_with(
        &mut self,
        seat: SeatId,
        clock: impl FnOnce() -> Instant,
    ) -> bool {
        if !self.enabled || !self.active[seat.index()] {
            return false;
        }
        debug_assert!(self.active_service.is_none());
        self.active_service = Some(ActiveService {
            seat,
            started: clock(),
            driver_diagnostic_nanos: 0,
            driver_diagnostic_exclusions: 0,
            native_boundary_excluded_nanos: 0,
            output_calls: 0,
            input_fence_calls: 0,
            manual_id_calls: 0,
        });
        true
    }

    pub(in crate::game::rooms::roster_owner::driver) fn finish_service(
        &mut self,
        diagnostics: ServiceDiagnosticExclusions,
    ) {
        self.finish_service_with(diagnostics, self.observation_clock);
    }

    pub(super) fn finish_service_with(
        &mut self,
        diagnostics: ServiceDiagnosticExclusions,
        clock: impl FnOnce() -> Instant,
    ) {
        let Some(active) = self.active_service.take() else {
            return;
        };
        let gross = nanos(clock().saturating_duration_since(active.started).as_nanos());
        let diagnostic_nanos = active
            .driver_diagnostic_nanos
            .saturating_add(diagnostics.nanos);
        let phase = &mut self.service[active.seat.index()];
        phase.gross_nanos = phase.gross_nanos.saturating_add(gross);
        phase.diagnostic_excluded_nanos = phase
            .diagnostic_excluded_nanos
            .saturating_add(diagnostic_nanos);
        phase.native_boundary_excluded_nanos = phase
            .native_boundary_excluded_nanos
            .saturating_add(active.native_boundary_excluded_nanos);
        phase.elapsed_nanos = phase.elapsed_nanos.saturating_add(gross.saturating_sub(
            diagnostic_nanos.saturating_add(active.native_boundary_excluded_nanos),
        ));
        phase.calls = phase.calls.saturating_add(1);
        phase.diagnostic_exclusions = phase.diagnostic_exclusions.saturating_add(
            active
                .driver_diagnostic_exclusions
                .saturating_add(diagnostics.exclusions),
        );
        phase.output_calls = phase.output_calls.saturating_add(active.output_calls);
        phase.input_fence_calls = phase
            .input_fence_calls
            .saturating_add(active.input_fence_calls);
        phase.manual_id_calls = phase.manual_id_calls.saturating_add(active.manual_id_calls);
    }

    pub(in crate::game::rooms::roster_owner::driver) fn begin_native_service(
        &self,
        seat: SeatId,
    ) -> Option<Instant> {
        self.begin_native_service_with(seat, self.observation_clock)
    }

    pub(super) fn begin_native_service_with(
        &self,
        seat: SeatId,
        clock: impl FnOnce() -> Instant,
    ) -> Option<Instant> {
        self.active_service
            .as_ref()
            .is_some_and(|active| active.seat == seat)
            .then(clock)
    }

    pub(in crate::game::rooms::roster_owner::driver) fn finish_native_service(
        &mut self,
        seat: SeatId,
        kind: NativeServiceKind,
        started: Option<Instant>,
    ) {
        self.finish_native_service_with(seat, kind, started, self.observation_clock);
    }

    pub(super) fn finish_native_service_with(
        &mut self,
        seat: SeatId,
        kind: NativeServiceKind,
        started: Option<Instant>,
        clock: impl FnOnce() -> Instant,
    ) {
        let Some(started) = started else {
            return;
        };
        let Some(active) = self
            .active_service
            .as_mut()
            .filter(|active| active.seat == seat)
        else {
            return;
        };
        active.native_boundary_excluded_nanos = active
            .native_boundary_excluded_nanos
            .saturating_add(nanos(clock().saturating_duration_since(started).as_nanos()));
        match kind {
            NativeServiceKind::Output => {
                active.output_calls = active.output_calls.saturating_add(1)
            }
            NativeServiceKind::InputFence => {
                active.input_fence_calls = active.input_fence_calls.saturating_add(1)
            }
            NativeServiceKind::ManualId => {
                active.manual_id_calls = active.manual_id_calls.saturating_add(1)
            }
        }
    }

    pub(in crate::game::rooms::roster_owner::driver) fn begin_service_diagnostic(
        &self,
        seat: SeatId,
    ) -> Option<Instant> {
        self.begin_service_diagnostic_with(seat, self.observation_clock)
    }

    pub(super) fn begin_service_diagnostic_with(
        &self,
        seat: SeatId,
        clock: impl FnOnce() -> Instant,
    ) -> Option<Instant> {
        self.active_service
            .as_ref()
            .is_some_and(|active| active.seat == seat)
            .then(clock)
    }

    pub(in crate::game::rooms::roster_owner::driver) fn finish_service_diagnostic(
        &mut self,
        seat: SeatId,
        started: Option<Instant>,
    ) {
        self.finish_service_diagnostic_with(seat, started, self.observation_clock);
    }

    pub(super) fn finish_service_diagnostic_with(
        &mut self,
        seat: SeatId,
        started: Option<Instant>,
        clock: impl FnOnce() -> Instant,
    ) {
        let Some(started) = started else {
            return;
        };
        let Some(active) = self
            .active_service
            .as_mut()
            .filter(|active| active.seat == seat)
        else {
            return;
        };
        active.driver_diagnostic_nanos = active
            .driver_diagnostic_nanos
            .saturating_add(nanos(clock().saturating_duration_since(started).as_nanos()));
        active.driver_diagnostic_exclusions = active.driver_diagnostic_exclusions.saturating_add(1);
    }
}
