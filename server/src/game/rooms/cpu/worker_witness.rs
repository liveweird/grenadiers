use super::{CpuPlanner, PlannedResultWitness, PumpReport, QUEUE_CAPACITY, execute_job, record};

impl CpuPlanner {
    pub(in crate::game::rooms) fn pump_for_test_witnessing(
        &self,
        limit: usize,
        mut inspect: impl FnMut(PlannedResultWitness<'_>),
    ) -> PumpReport {
        self.assert_zero_workers();
        let mut report = PumpReport::default();
        for _ in 0..limit.min(QUEUE_CAPACITY) {
            let Some(job) = self.try_dequeue_for_test() else {
                break;
            };
            record(
                &mut report,
                execute_job(
                    job,
                    true,
                    Some(&mut inspect),
                    #[cfg(all(test, feature = "cpu-experiments"))]
                    Some(&self.inner.worker_cost),
                ),
            );
        }
        report
    }
}
