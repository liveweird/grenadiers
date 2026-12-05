use super::update_series::{
    CollectionOverhead, CountKind, ResourcePhase, ResourceSeries, SeriesError, SeriesSummary,
    UnattributedWorkerSeries, UpdateCostReport, UpdateCostSeat, checked_delta,
};

fn summarized(values: &[(u64, u64)]) -> Result<ResourceSeries, SeriesError> {
    let mut series = ResourceSeries::new(
        ResourcePhase::LaboratoryApply,
        CountKind::Calls,
        values.len(),
    );
    for &(nanos, count) in values {
        series.append(nanos, count)?;
    }
    series.summarize(&mut Vec::new())?;
    Ok(series)
}

#[test]
fn empty_series_has_zero_totals_and_null_distribution() {
    let series = summarized(&[]).unwrap();

    assert_eq!(series.summary, SeriesSummary::default());
}

#[test]
fn singleton_uses_its_only_value_for_every_quantile() {
    let series = summarized(&[(7, 2)]).unwrap();

    assert_eq!(series.summary.count, 1);
    assert_eq!(series.summary.active_updates, 1);
    assert_eq!(series.summary.event_count, 2);
    assert_eq!(series.summary.total_nanos, 7);
    assert_eq!(series.summary.p50_nanos, Some(7));
    assert_eq!(series.summary.p95_nanos, Some(7));
    assert_eq!(series.summary.p99_nanos, Some(7));
    assert_eq!(series.summary.max_nanos, Some(7));
}

#[test]
fn zero_work_updates_remain_in_the_raw_series_and_distribution() {
    let series = summarized(&[(0, 0), (7, 1)]).unwrap();

    assert_eq!(series.values_nanos, vec![0, 7]);
    assert_eq!(series.counts, vec![0, 1]);
    assert_eq!(series.summary.count, 2);
    assert_eq!(series.summary.active_updates, 1);
    assert_eq!(series.summary.event_count, 1);
    assert_eq!(series.summary.total_nanos, 7);
    assert_eq!(series.summary.p50_nanos, Some(0));
    assert_eq!(series.summary.p95_nanos, Some(7));
    assert_eq!(series.summary.p99_nanos, Some(7));
    assert_eq!(series.summary.max_nanos, Some(7));
}

#[test]
fn all_zero_updates_are_counted_but_not_active() {
    let series = summarized(&[(0, 0), (0, 0), (0, 0)]).unwrap();

    assert_eq!(series.summary.count, 3);
    assert_eq!(series.summary.active_updates, 0);
    assert_eq!(series.summary.p50_nanos, Some(0));
    assert_eq!(series.summary.p95_nanos, Some(0));
    assert_eq!(series.summary.max_nanos, Some(0));
}

#[test]
fn zero_elapsed_events_still_make_an_update_active() {
    let series = summarized(&[(0, 1), (0, 0)]).unwrap();

    assert_eq!(series.summary.count, 2);
    assert_eq!(series.summary.active_updates, 1);
    assert_eq!(series.summary.event_count, 1);
    assert_eq!(series.summary.total_nanos, 0);
}

#[test]
fn nearest_rank_preserves_ties_and_uses_the_lower_middle_for_even_samples() {
    let tied = summarized(&[(5, 1), (1, 1), (5, 1), (9, 1)]).unwrap();
    let even = summarized(&[(40, 1), (10, 1), (30, 1), (20, 1)]).unwrap();

    assert_eq!(tied.summary.p50_nanos, Some(5));
    assert_eq!(even.summary.p50_nanos, Some(20));
}

#[test]
fn nearest_rank_selects_distinct_p95_and_p99_buckets() {
    let values = (1..=100).map(|value| (value, 1)).collect::<Vec<_>>();
    let series = summarized(&values).unwrap();

    assert_eq!(series.summary.p95_nanos, Some(95));
    assert_eq!(series.summary.p99_nanos, Some(99));
}

#[test]
fn summary_rejects_counter_and_elapsed_total_overflow() {
    let count_overflow = summarized(&[(0, u64::MAX - 1), (0, 2)]);
    let elapsed_overflow = summarized(&[(u64::MAX - 1, 1), (2, 1)]);

    assert_eq!(count_overflow, Err(SeriesError::ArithmeticOverflow));
    assert_eq!(elapsed_overflow, Err(SeriesError::ArithmeticOverflow));
}

#[test]
fn summary_rejects_counter_and_elapsed_totals_that_reach_the_sentinel() {
    let count_sentinel = summarized(&[(0, u64::MAX - 1), (0, 1)]);
    let elapsed_sentinel = summarized(&[(u64::MAX - 1, 1), (1, 1)]);

    assert_eq!(count_sentinel, Err(SeriesError::SaturatedSentinel));
    assert_eq!(elapsed_sentinel, Err(SeriesError::SaturatedSentinel));
}

#[test]
fn append_rejects_invalid_samples_sentinels_and_capacity_overrun() {
    let mut series = ResourceSeries::new(ResourcePhase::LaboratoryApply, CountKind::Calls, 1);

    assert_eq!(series.append(1, 0), Err(SeriesError::TimeWithoutEvents));
    assert_eq!(
        series.append(u64::MAX, 1),
        Err(SeriesError::SaturatedSentinel)
    );
    assert_eq!(
        series.append(0, u64::MAX),
        Err(SeriesError::SaturatedSentinel)
    );
    assert_eq!(series.append(0, 0), Ok(()));
    assert_eq!(series.append(0, 0), Err(SeriesError::CapacityExceeded));
}

#[test]
fn constructor_clamps_capacity_to_the_running_update_limit() {
    let mut series = ResourceSeries::new(ResourcePhase::LaboratoryApply, CountKind::Calls, 10_801);
    for _ in 0..10_800 {
        series.append(0, 0).unwrap();
    }

    assert_eq!(series.values_nanos.len(), 10_800);
    assert_eq!(series.counts.len(), 10_800);
    assert_eq!(series.append(0, 0), Err(SeriesError::CapacityExceeded));
}

#[test]
fn checked_delta_rejects_regression_and_saturated_snapshots() {
    assert_eq!(checked_delta(9, 4), Ok(5));
    assert_eq!(checked_delta(4, 9), Err(SeriesError::CounterRegression));
    assert_eq!(
        checked_delta(u64::MAX, 9),
        Err(SeriesError::SaturatedSentinel)
    );
}

#[test]
fn report_schema_and_phase_order_are_stable() {
    let mut scratch = Vec::new();
    let phases = ResourcePhase::ALL
        .into_iter()
        .map(|phase| {
            let mut series = ResourceSeries::new(phase, phase.count_kind(), 1);
            series.append(0, 0).unwrap();
            series.summarize(&mut scratch).unwrap();
            series
        })
        .collect::<Vec<_>>();
    let mut dequeue =
        ResourceSeries::new(ResourcePhase::AuthenticWorkerDequeue, CountKind::Jobs, 1);
    dequeue.append(0, 0).unwrap();
    dequeue.summarize(&mut scratch).unwrap();
    let mut execution =
        ResourceSeries::new(ResourcePhase::AuthenticWorkerExecution, CountKind::Jobs, 1);
    execution.append(0, 0).unwrap();
    execution.summarize(&mut scratch).unwrap();
    let worker = UnattributedWorkerSeries { dequeue, execution };
    let report = UpdateCostReport::new(
        1,
        false,
        CollectionOverhead::default(),
        vec![UpdateCostSeat {
            seat: "one",
            controller_identity: "hard-v70-authentic-driver",
            phases,
        }],
        Some(worker),
    );

    let value = serde_json::to_value(report).unwrap();
    assert_eq!(value["scope"], "league-update-cost-v1");
    assert_eq!(
        value["updateIndexBasis"],
        "zero-based-running-update-before-step"
    );
    assert_eq!(value["quantileMethod"], "nearest-rank");
    assert_eq!(value["includesZeroWorkUpdates"], true);
    assert_eq!(value["completeControllerCompute"], false);
    assert_eq!(value["memory"], "unmeasured");
    assert_eq!(value["resourceAcceptance"], "pending-threshold");
    assert_eq!(value["workerAttributionComplete"], false);
    assert_eq!(value["runningUpdates"], 1);
    assert_eq!(
        value["collectionOverhead"],
        serde_json::json!({
            "initializationNanos": 0,
            "samplingNanos": 0,
            "aggregationNanos": 0,
            "sampleCalls": 0,
        })
    );
    assert_eq!(
        value["seats"][0]["phases"][0],
        serde_json::json!({
            "phase": "authenticProjection",
            "countKind": "attempts",
            "valuesNanos": [0],
            "counts": [0],
            "summary": {
                "count": 1,
                "activeUpdates": 0,
                "eventCount": 0,
                "totalNanos": 0,
                "p50Nanos": 0,
                "p95Nanos": 0,
                "p99Nanos": 0,
                "maxNanos": 0,
            },
        })
    );
    assert_eq!(
        value["seats"][0]["phases"]
            .as_array()
            .unwrap()
            .iter()
            .map(|phase| phase["phase"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec![
            "authenticProjection",
            "authenticOrdinarySubmission",
            "authenticRefugeSubmission",
            "authenticObservation",
            "authenticService",
            "authenticWorkerDequeue",
            "authenticWorkerExecution",
            "laboratoryProjection",
            "laboratoryDecisionLegacy",
            "laboratoryApply",
            "laboratoryLease",
        ]
    );
    assert_eq!(
        value["seats"][0]["phases"]
            .as_array()
            .unwrap()
            .iter()
            .map(|phase| phase["countKind"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec![
            "attempts",
            "attempts",
            "attempts",
            "calls",
            "calls",
            "jobs",
            "jobs",
            "attempts",
            "decisions",
            "calls",
            "calls",
        ]
    );
    assert_eq!(value["unattributedWorker"]["dequeue"]["countKind"], "jobs");
}

#[test]
fn absent_unattributed_worker_is_omitted_instead_of_zero_filled() {
    let report = UpdateCostReport::new(0, true, CollectionOverhead::default(), Vec::new(), None);

    let value = serde_json::to_value(report).unwrap();
    assert!(value.get("unattributedWorker").is_none());
}
