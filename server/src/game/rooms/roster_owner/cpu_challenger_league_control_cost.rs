use std::time::Instant;

use serde::Serialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct PhaseControlCost {
    pub gross_nanos: u64,
    pub native_boundary_excluded_nanos: u64,
    pub diagnostic_excluded_nanos: u64,
    pub elapsed_nanos: u64,
    pub calls: u64,
    pub errors: u64,
    pub action_calls: u64,
    pub publication_calls: u64,
    pub witness_calls: u64,
}

#[derive(Clone, Copy)]
pub(super) enum NativeControlKind {
    Action,
    Publication,
}

pub(super) struct ControlScope<'a> {
    phase: &'a mut PhaseControlCost,
    clock: fn() -> Instant,
    started: Instant,
    native_nanos: u64,
    diagnostic_nanos: u64,
    action_calls: u64,
    publication_calls: u64,
    witness_calls: u64,
}

impl<'a> ControlScope<'a> {
    pub(super) fn new(phase: &'a mut PhaseControlCost, clock: fn() -> Instant) -> Self {
        Self {
            phase,
            clock,
            started: clock(),
            native_nanos: 0,
            diagnostic_nanos: 0,
            action_calls: 0,
            publication_calls: 0,
            witness_calls: 0,
        }
    }

    pub(super) fn measure_native<T>(
        &mut self,
        kind: NativeControlKind,
        operation: impl FnOnce() -> T,
    ) -> T {
        let started = (self.clock)();
        let result = operation();
        self.native_nanos = self
            .native_nanos
            .saturating_add(elapsed(self.clock, started));
        match kind {
            NativeControlKind::Action => self.action_calls = self.action_calls.saturating_add(1),
            NativeControlKind::Publication => {
                self.publication_calls = self.publication_calls.saturating_add(1)
            }
        }
        result
    }

    pub(super) fn measure_diagnostic<T>(&mut self, operation: impl FnOnce() -> T) -> T {
        let started = (self.clock)();
        let result = operation();
        self.diagnostic_nanos = self
            .diagnostic_nanos
            .saturating_add(elapsed(self.clock, started));
        self.witness_calls = self.witness_calls.saturating_add(1);
        result
    }

    pub(super) fn finish(self, error: bool) {
        let gross = elapsed(self.clock, self.started);
        self.phase.gross_nanos = self.phase.gross_nanos.saturating_add(gross);
        self.phase.native_boundary_excluded_nanos = self
            .phase
            .native_boundary_excluded_nanos
            .saturating_add(self.native_nanos);
        self.phase.diagnostic_excluded_nanos = self
            .phase
            .diagnostic_excluded_nanos
            .saturating_add(self.diagnostic_nanos);
        self.phase.elapsed_nanos = self.phase.elapsed_nanos.saturating_add(
            gross.saturating_sub(self.native_nanos.saturating_add(self.diagnostic_nanos)),
        );
        self.phase.calls = self.phase.calls.saturating_add(1);
        self.phase.errors = self.phase.errors.saturating_add(u64::from(error));
        self.phase.action_calls = self.phase.action_calls.saturating_add(self.action_calls);
        self.phase.publication_calls = self
            .phase
            .publication_calls
            .saturating_add(self.publication_calls);
        self.phase.witness_calls = self.phase.witness_calls.saturating_add(self.witness_calls);
    }
}

pub(super) fn measure_native<T>(
    scope: &mut Option<ControlScope<'_>>,
    kind: NativeControlKind,
    operation: impl FnOnce() -> T,
) -> T {
    match scope {
        Some(scope) => scope.measure_native(kind, operation),
        None => operation(),
    }
}

pub(super) fn measure_diagnostic<T>(
    scope: &mut Option<ControlScope<'_>>,
    operation: impl FnOnce() -> T,
) -> T {
    match scope {
        Some(scope) => scope.measure_diagnostic(operation),
        None => operation(),
    }
}

fn elapsed(clock: fn() -> Instant, started: Instant) -> u64 {
    u64::try_from(clock().saturating_duration_since(started).as_nanos()).unwrap_or(u64::MAX)
}
