use std::collections::BTreeSet;

use grenadiers_core::game::SeatId;

use super::{Focal, LeagueCase, ReferenceProfile, wait_metrics::WaitMetricCollector};

fn case(label: &'static str) -> LeagueCase {
    LeagueCase {
        label,
        arena_seed: 31,
        simulation_seed: 47,
        focal_seed: 59,
        reference_seed: 61,
        focal: Focal::Hard70,
        focal_seat: SeatId::One,
        reference: ReferenceProfile::Hard70,
    }
}

#[test]
fn enabled_metrics_partition_every_running_update_and_use_constant_storage() {
    let report = super::runtime::run(case("finite-wait-metrics-smoke"), 9, None, true)
        .expect("finite wait metrics league");

    assert!(report.finite_wait_metrics_available);
    assert!(!report.non_exempt_stall_metrics_available);
    let serialized = serde_json::to_value(&report).expect("serialize enabled metrics");
    let keys = serialized["sides"][0]["finiteWaitMetrics"]
        .as_object()
        .expect("finite wait metric object")
        .keys()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    assert_eq!(
        keys,
        BTreeSet::from([
            "controllableUpdates",
            "currentNonExemptStationarySpan",
            "deadAtStartUpdates",
            "evaluatorClassifications",
            "evaluatorTimeNanos",
            "frozenAtStartUpdates",
            "knownDirectionalUpdates",
            "longestNonExemptStationarySpan",
            "nonExemptStationaryUpdates",
            "sources",
            "unknownStationaryUpdates",
            "unknownWaitUpdates",
            "witnessedStationaryUpdates",
            "witnessedWaitUpdates",
        ])
    );
    let source_keys = serialized["sides"][0]["finiteWaitMetrics"]["sources"]
        .as_object()
        .expect("finite wait source object")
        .keys()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    assert_eq!(
        source_keys,
        BTreeSet::from([
            "certifiedPulse",
            "certifiedRoute",
            "continuationGrant",
            "searchRetainedTail",
        ])
    );
    for side in &report.sides {
        let metrics = side
            .finite_wait_metrics
            .as_ref()
            .expect("enabled per-side metrics");
        assert_eq!(metrics.evaluator_classifications, report.running_updates);
        assert_eq!(
            metrics.controllable_updates
                + metrics.dead_at_start_updates
                + metrics.frozen_at_start_updates,
            report.running_updates
        );
        assert_eq!(
            metrics.witnessed_wait_updates
                + metrics.known_directional_updates
                + metrics.unknown_wait_updates,
            metrics.controllable_updates
        );
        assert_eq!(
            metrics.sources.search_retained_tail
                + metrics.sources.certified_route
                + metrics.sources.certified_pulse
                + metrics.sources.continuation_grant,
            metrics.witnessed_wait_updates
        );
        assert!(
            metrics.current_non_exempt_stationary_span
                <= metrics.longest_non_exempt_stationary_span
        );
        assert!(
            metrics.longest_non_exempt_stationary_span <= metrics.non_exempt_stationary_updates
        );
    }
    assert!(std::mem::size_of::<WaitMetricCollector>() < 1_024);
}

#[test]
fn metrics_on_and_off_preserve_actions_work_rng_physics_and_replay() {
    let enabled = super::runtime::run(case("finite-wait-metrics-parity"), 9, None, true)
        .expect("enabled metrics league");
    let disabled = super::runtime::run(case("finite-wait-metrics-parity"), 9, None, false)
        .expect("disabled metrics league");

    assert!(enabled.finite_wait_metrics_available);
    assert!(!disabled.finite_wait_metrics_available);
    assert!(disabled.wait_metric_cost_coverage.is_none());
    assert!(disabled.wait_metric_start_capture_time_nanos.is_none());
    assert!(
        disabled
            .sides
            .iter()
            .all(|side| side.finite_wait_metrics.is_none())
    );
    assert_eq!(enabled.human_actions, disabled.human_actions);
    assert_eq!(enabled.cpu_actions, disabled.cpu_actions);
    assert_eq!(enabled.running_updates, disabled.running_updates);
    assert_eq!(enabled.round_result, disabled.round_result);
    assert_eq!(
        enabled.physical_subset_fingerprint,
        disabled.physical_subset_fingerprint
    );
    assert_eq!(enabled.shadow_exact, disabled.shadow_exact);
    assert_eq!(enabled.replay_exact, disabled.replay_exact);
    for (enabled, disabled) in enabled.sides.iter().zip(&disabled.sides) {
        assert_eq!(enabled.movement_admitted, disabled.movement_admitted);
        assert_eq!(enabled.bombs_admitted, disabled.bombs_admitted);
        assert_eq!(enabled.rejected_actions, disabled.rejected_actions);
        assert_eq!(enabled.controller_work, disabled.controller_work);
        assert_eq!(
            enabled.planner_jobs_dequeued,
            disabled.planner_jobs_dequeued
        );
        assert_eq!(enabled.rng_draws, disabled.rng_draws);
        assert_eq!(enabled.alive_updates, disabled.alive_updates);
        assert_eq!(
            enabled.raw_stationary_updates,
            disabled.raw_stationary_updates
        );
    }
    let disabled_json = serde_json::to_value(disabled).expect("serialize disabled metrics");
    assert!(disabled_json.get("waitMetricCostCoverage").is_none());
    assert!(
        disabled_json
            .get("waitMetricStartCaptureTimeNanos")
            .is_none()
    );
    assert!(
        disabled_json["sides"]
            .as_array()
            .expect("serialized sides")
            .iter()
            .all(|side| side.get("finiteWaitMetrics").is_none())
    );
}
