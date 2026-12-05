#[cfg(all(test, feature = "cpu-experiments"))]
use super::cost::DequeueProbe;
use super::{CpuPlanner, PlanJob, PlanningBasis, PumpReport, QUEUE_CAPACITY, execute_job, record};

impl CpuPlanner {
    pub(in crate::game::rooms) fn pump_for_test(&self, limit: usize) -> PumpReport {
        self.pump_for_test_inspecting(limit, |_| {})
    }

    pub(in crate::game::rooms) fn pump_for_test_inspecting(
        &self,
        limit: usize,
        mut inspect: impl FnMut(PlanningBasis<'_>),
    ) -> PumpReport {
        self.assert_zero_workers();
        let mut report = PumpReport::default();
        for _ in 0..limit.min(QUEUE_CAPACITY) {
            let Some(job) = self.try_dequeue_for_test() else {
                break;
            };
            inspect(PlanningBasis {
                policy: &job.policy,
                observation: &job.observation,
                memory: &job.memory,
                hazard_memory: &job.hazard_memory,
                settled_stop_tick: job.settled_stop_tick,
                rng: &job.rng,
                escape_origin: job.escape_origin.as_ref(),
            });
            record(
                &mut report,
                execute_job(
                    job,
                    true,
                    None,
                    #[cfg(all(test, feature = "cpu-experiments"))]
                    Some(&self.inner.worker_cost),
                ),
            );
        }
        report
    }

    pub(super) fn assert_zero_workers(&self) {
        assert!(
            self.inner
                .workers
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .is_empty(),
            "only a zero-worker planner may be pumped"
        );
    }

    pub(super) fn try_dequeue_for_test(&self) -> Option<PlanJob> {
        #[cfg(all(test, feature = "cpu-experiments"))]
        let probe = DequeueProbe::start(&self.inner.worker_cost);
        let guard = self
            .inner
            ._receiver
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let result = guard.try_recv();
        drop(guard);
        let job = result.ok()?;
        #[cfg(all(test, feature = "cpu-experiments"))]
        probe.successful(&job);
        Some(job)
    }
}
