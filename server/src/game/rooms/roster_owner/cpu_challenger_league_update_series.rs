use serde::Serialize;

const MAX_RUNNING_UPDATES: usize = 10_800;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum ResourcePhase {
    AuthenticProjection,
    AuthenticOrdinarySubmission,
    AuthenticRefugeSubmission,
    AuthenticObservation,
    AuthenticService,
    AuthenticWorkerDequeue,
    AuthenticWorkerExecution,
    LaboratoryProjection,
    LaboratoryDecisionLegacy,
    LaboratoryApply,
    LaboratoryLease,
}

impl ResourcePhase {
    pub(super) const ALL: [Self; 11] = [
        Self::AuthenticProjection,
        Self::AuthenticOrdinarySubmission,
        Self::AuthenticRefugeSubmission,
        Self::AuthenticObservation,
        Self::AuthenticService,
        Self::AuthenticWorkerDequeue,
        Self::AuthenticWorkerExecution,
        Self::LaboratoryProjection,
        Self::LaboratoryDecisionLegacy,
        Self::LaboratoryApply,
        Self::LaboratoryLease,
    ];

    pub(super) const fn count_kind(self) -> CountKind {
        match self {
            Self::AuthenticProjection
            | Self::AuthenticOrdinarySubmission
            | Self::AuthenticRefugeSubmission
            | Self::LaboratoryProjection => CountKind::Attempts,
            Self::AuthenticWorkerDequeue | Self::AuthenticWorkerExecution => CountKind::Jobs,
            Self::LaboratoryDecisionLegacy => CountKind::Decisions,
            Self::AuthenticObservation
            | Self::AuthenticService
            | Self::LaboratoryApply
            | Self::LaboratoryLease => CountKind::Calls,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum CountKind {
    Attempts,
    Calls,
    Jobs,
    Decisions,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct SeriesSummary {
    pub(super) count: u64,
    pub(super) active_updates: u64,
    pub(super) event_count: u64,
    pub(super) total_nanos: u64,
    pub(super) p50_nanos: Option<u64>,
    pub(super) p95_nanos: Option<u64>,
    pub(super) p99_nanos: Option<u64>,
    pub(super) max_nanos: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ResourceSeries {
    pub(super) phase: ResourcePhase,
    pub(super) count_kind: CountKind,
    pub(super) values_nanos: Vec<u64>,
    pub(super) counts: Vec<u64>,
    pub(super) summary: SeriesSummary,
    #[serde(skip)]
    capacity: usize,
}

impl ResourceSeries {
    pub(super) fn new(phase: ResourcePhase, count_kind: CountKind, capacity: usize) -> Self {
        let capacity = capacity.min(MAX_RUNNING_UPDATES);
        Self {
            phase,
            count_kind,
            values_nanos: Vec::with_capacity(capacity),
            counts: Vec::with_capacity(capacity),
            summary: SeriesSummary::default(),
            capacity,
        }
    }

    pub(super) fn append(&mut self, nanos: u64, count: u64) -> Result<(), SeriesError> {
        validate_sample(nanos, count)?;
        if self.values_nanos.len() >= self.capacity || self.counts.len() >= self.capacity {
            return Err(SeriesError::CapacityExceeded);
        }
        self.values_nanos.push(nanos);
        self.counts.push(count);
        Ok(())
    }

    pub(super) fn summarize(&mut self, scratch: &mut Vec<u64>) -> Result<(), SeriesError> {
        if self.values_nanos.len() != self.counts.len() || self.values_nanos.len() > self.capacity {
            return Err(SeriesError::InvalidSeriesLength);
        }

        let mut active_updates = 0_u64;
        let mut event_count = 0_u64;
        let mut total_nanos = 0_u64;
        for (&nanos, &count) in self.values_nanos.iter().zip(&self.counts) {
            validate_sample(nanos, count)?;
            active_updates = active_updates
                .checked_add(u64::from(count > 0))
                .ok_or(SeriesError::ArithmeticOverflow)?;
            event_count = checked_sum(event_count, count)?;
            total_nanos = checked_sum(total_nanos, nanos)?;
        }

        scratch.clear();
        scratch.extend_from_slice(&self.values_nanos);
        scratch.sort_unstable();
        self.summary = SeriesSummary {
            count: u64::try_from(self.values_nanos.len())
                .map_err(|_| SeriesError::ArithmeticOverflow)?,
            active_updates,
            event_count,
            total_nanos,
            p50_nanos: nearest_rank(scratch, 50),
            p95_nanos: nearest_rank(scratch, 95),
            p99_nanos: nearest_rank(scratch, 99),
            max_nanos: scratch.last().copied(),
        };
        Ok(())
    }
}

fn checked_sum(total: u64, value: u64) -> Result<u64, SeriesError> {
    let sum = total
        .checked_add(value)
        .ok_or(SeriesError::ArithmeticOverflow)?;
    if sum == u64::MAX {
        return Err(SeriesError::SaturatedSentinel);
    }
    Ok(sum)
}

fn validate_sample(nanos: u64, count: u64) -> Result<(), SeriesError> {
    if nanos == u64::MAX || count == u64::MAX {
        return Err(SeriesError::SaturatedSentinel);
    }
    if nanos > 0 && count == 0 {
        return Err(SeriesError::TimeWithoutEvents);
    }
    Ok(())
}

fn nearest_rank(sorted: &[u64], percentile: usize) -> Option<u64> {
    if sorted.is_empty() {
        return None;
    }
    let rank = (percentile * sorted.len()).div_ceil(100);
    sorted.get(rank - 1).copied()
}

pub(super) fn checked_delta(current: u64, previous: u64) -> Result<u64, SeriesError> {
    if current == u64::MAX || previous == u64::MAX {
        return Err(SeriesError::SaturatedSentinel);
    }
    current
        .checked_sub(previous)
        .ok_or(SeriesError::CounterRegression)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SeriesError {
    ArithmeticOverflow,
    CapacityExceeded,
    CounterRegression,
    InvalidSeriesLength,
    SaturatedSentinel,
    TimeWithoutEvents,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CollectionOverhead {
    pub(super) initialization_nanos: u64,
    pub(super) sampling_nanos: u64,
    pub(super) aggregation_nanos: u64,
    pub(super) sample_calls: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct UpdateCostSeat {
    pub(super) seat: &'static str,
    pub(super) controller_identity: &'static str,
    pub(super) phases: Vec<ResourceSeries>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct UnattributedWorkerSeries {
    pub(super) dequeue: ResourceSeries,
    pub(super) execution: ResourceSeries,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct UpdateCostReport {
    pub(super) scope: &'static str,
    pub(super) running_updates: u64,
    pub(super) update_index_basis: &'static str,
    pub(super) quantile_method: &'static str,
    pub(super) includes_zero_work_updates: bool,
    pub(super) complete_controller_compute: bool,
    pub(super) memory: &'static str,
    pub(super) resource_acceptance: &'static str,
    pub(super) worker_attribution_complete: bool,
    pub(super) collection_overhead: CollectionOverhead,
    pub(super) seats: Vec<UpdateCostSeat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) unattributed_worker: Option<UnattributedWorkerSeries>,
}

impl UpdateCostReport {
    pub(super) fn new(
        running_updates: u64,
        worker_attribution_complete: bool,
        collection_overhead: CollectionOverhead,
        seats: Vec<UpdateCostSeat>,
        unattributed_worker: Option<UnattributedWorkerSeries>,
    ) -> Self {
        Self {
            scope: "league-update-cost-v1",
            running_updates,
            update_index_basis: "zero-based-running-update-before-step",
            quantile_method: "nearest-rank",
            includes_zero_work_updates: true,
            complete_controller_compute: false,
            memory: "unmeasured",
            resource_acceptance: "pending-threshold",
            worker_attribution_complete,
            collection_overhead,
            seats,
            unattributed_worker,
        }
    }
}
