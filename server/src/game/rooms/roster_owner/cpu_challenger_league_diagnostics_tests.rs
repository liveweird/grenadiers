use grenadiers_core::game::SeatId;

use super::{Focal, LeagueCase, ReferenceProfile, run, run_with_diagnostics};

fn losing_case() -> LeagueCase {
    LeagueCase {
        label: "diagnostic-search-loss",
        arena_seed: 43,
        simulation_seed: 101,
        focal_seed: 47,
        reference_seed: 31,
        focal: Focal::Search,
        focal_seat: SeatId::One,
        reference: ReferenceProfile::Hard70,
    }
}

fn rotated_losing_case() -> LeagueCase {
    LeagueCase {
        focal_seat: SeatId::Two,
        ..losing_case()
    }
}

#[test]
fn diagnostic_capture_is_opt_in_bounded_and_does_not_change_the_outcome() {
    let ordinary = run(losing_case(), 120).expect("ordinary league case");
    let diagnosed = run_with_diagnostics(losing_case(), 120, 8).expect("diagnostic league case");

    assert_eq!(ordinary.round_result, diagnosed.round_result);
    assert_eq!(
        ordinary.physical_subset_fingerprint,
        diagnosed.physical_subset_fingerprint
    );
    assert!(ordinary.decision_diagnostics.is_none());
    assert!(
        !serde_json::to_string(&ordinary)
            .expect("serialize ordinary report")
            .contains("decisionDiagnostics")
    );
    let trace = diagnosed
        .decision_diagnostics
        .as_ref()
        .expect("opt-in trace");
    assert!(!trace.is_empty());
    assert!(trace.len() <= 8);
    assert!(diagnosed.shadow_exact && diagnosed.replay_exact);
    let rows = serde_json::to_value(trace).expect("serialize diagnostic trace");
    for row in rows.as_array().expect("trace rows") {
        let observed = row["observedTick"].as_u64().expect("observation tick");
        let steps = row["evaluatorSteps"].as_array().expect("physical steps");
        assert!(steps.len() <= 3);
        for step in steps {
            let tick = step["tick"].as_u64().expect("physical tick");
            assert!((observed + 1..=observed + 3).contains(&tick));
        }
        for event in row["evaluatorEvents"].as_array().expect("events") {
            assert!(steps.iter().any(|step| step["tick"] == event["tick"]));
        }
    }
}

#[test]
#[ignore = "opt-in selected actual losing-case diagnostic"]
fn selected_map_43_loss_emits_bounded_actual_trace() {
    let report = run_with_diagnostics(losing_case(), super::LEAGUE_UPDATE_CAP, 80)
        .expect("selected diagnostic league case");

    assert!(report.shadow_exact && report.replay_exact);
    assert!(report.terminal && report.round_result.is_some());
    println!(
        "GRENADIERS_CPU_LEAGUE_DIAGNOSTIC={}",
        serde_json::to_string(&report).expect("serialize selected diagnostic")
    );
}

#[test]
#[ignore = "opt-in selected premature-win diagnostic"]
fn selected_map_17_emits_bounded_actual_trace() {
    let case = LeagueCase {
        arena_seed: 17,
        ..losing_case()
    };
    let report = run_with_diagnostics(case, super::LEAGUE_UPDATE_CAP, 80)
        .expect("selected map-17 diagnostic league case");

    assert!(report.shadow_exact && report.replay_exact);
    assert!(report.terminal && report.round_result.is_some());
    println!(
        "GRENADIERS_CPU_LEAGUE_DIAGNOSTIC={}",
        serde_json::to_string(&report).expect("serialize selected map-17 diagnostic")
    );
}

#[test]
#[ignore = "opt-in selected occupied-board late-loss diagnostic"]
fn selected_map_37_rotated_emits_bounded_actual_trace() {
    let case = LeagueCase {
        arena_seed: 37,
        focal_seat: SeatId::Two,
        ..losing_case()
    };
    let report = run_with_diagnostics(case, super::LEAGUE_UPDATE_CAP, 80)
        .expect("selected map-37 diagnostic league case");

    assert!(report.shadow_exact && report.replay_exact);
    assert!(report.terminal && report.round_result.is_some());
    println!(
        "GRENADIERS_CPU_LEAGUE_DIAGNOSTIC={}",
        serde_json::to_string(&report).expect("serialize selected map-37 diagnostic")
    );
}

#[test]
#[ignore = "opt-in rotated actual losing-case diagnostic"]
fn selected_map_43_rotated_loss_emits_bounded_actual_trace() {
    let report = run_with_diagnostics(rotated_losing_case(), super::LEAGUE_UPDATE_CAP, 80)
        .expect("selected rotated diagnostic league case");

    assert!(report.shadow_exact && report.replay_exact);
    assert!(report.terminal && report.round_result.is_some());
    println!(
        "GRENADIERS_CPU_LEAGUE_DIAGNOSTIC={}",
        serde_json::to_string(&report).expect("serialize selected rotated diagnostic")
    );
}
