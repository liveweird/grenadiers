use std::time::Instant;

use super::CpuController;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::game::rooms) struct ObservationDiagnosticCost {
    pub nanos: u64,
    pub exclusions: u64,
}

pub(super) struct ObservationDiagnosticProbe {
    active: bool,
    clock: fn() -> Instant,
    cost: ObservationDiagnosticCost,
}

impl ObservationDiagnosticProbe {
    pub(super) fn new() -> Self {
        Self {
            active: false,
            clock: Instant::now,
            cost: ObservationDiagnosticCost::default(),
        }
    }

    pub(super) fn activate(&mut self, active: bool, clock: fn() -> Instant) {
        self.active = active;
        self.clock = clock;
        self.cost = ObservationDiagnosticCost::default();
    }

    pub(super) fn begin(&self) -> Option<Instant> {
        self.active.then(|| (self.clock)())
    }

    pub(super) fn finish(&mut self, started: Option<Instant>) {
        let Some(started) = started else {
            return;
        };
        let elapsed = (self.clock)().saturating_duration_since(started).as_nanos();
        self.cost.nanos = self
            .cost
            .nanos
            .saturating_add(elapsed.min(u128::from(u64::MAX)) as u64);
        self.cost.exclusions = self.cost.exclusions.saturating_add(1);
    }

    pub(super) fn take(&mut self) -> ObservationDiagnosticCost {
        self.active = false;
        std::mem::take(&mut self.cost)
    }
}

impl CpuController {
    pub(in crate::game::rooms) fn begin_observation_diagnostics(
        &mut self,
        active: bool,
        clock: fn() -> Instant,
    ) {
        self.observation_diagnostics.activate(active, clock);
    }

    pub(in crate::game::rooms) fn take_observation_diagnostics(
        &mut self,
    ) -> ObservationDiagnosticCost {
        self.observation_diagnostics.take()
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, time::Duration};

    use super::*;

    thread_local! {
        static TIMES: RefCell<Vec<Instant>> = const { RefCell::new(Vec::new()) };
    }

    fn fake_now() -> Instant {
        TIMES.with(|times| times.borrow_mut().remove(0))
    }

    #[test]
    fn probe_uses_injected_clock_and_disabled_probe_reads_no_clock() {
        let mut probe = ObservationDiagnosticProbe::new();
        probe.activate(false, fake_now);
        let disabled = probe.begin();
        probe.finish(disabled);
        let origin = Instant::now();
        TIMES.with(|times| {
            *times.borrow_mut() = vec![origin, origin + Duration::from_nanos(11)];
        });
        probe.activate(true, fake_now);
        let started = probe.begin();
        probe.finish(started);
        let cost = probe.take();
        assert_eq!(cost.nanos, 11);
        assert_eq!(cost.exclusions, 1);
        TIMES.with(|times| assert!(times.borrow().is_empty()));
    }
}
