use grenadiers_core::{cpu::MovementIntent, game::Tick};

use super::{
    AcceptedAdmission,
    search::{DEVELOPMENT_CASES, SMOKE_CASES, SearchController, queue_overlap, run_search},
};

#[test]
fn search_bootstraps_with_a_real_admitted_stop_before_planning() {
    let report = run_search(SMOKE_CASES[0], 1).unwrap();
    assert_eq!(report.search.bootstrap_stops, 1);
    assert_eq!(report.search.planning_decisions, 0);
    assert_eq!(report.episode.actions.movement_proposed, 1);
    assert_eq!(report.episode.actions.movement_admitted, 1);
    assert_eq!(report.search.history_records_ingested, 0);
}

#[test]
fn search_moves_after_the_bootstrap_admission_is_observed() {
    let report = run_search(SMOKE_CASES[0], 12).unwrap();
    assert_eq!(report.search.bootstrap_stops, 1);
    assert!(report.search.history_records_ingested >= 1, "{report:?}");
    assert!(report.search.planning_decisions >= 1, "{report:?}");
    assert!(report.episode.actions.movement_proposed >= 2, "{report:?}");
    assert!(report.search.planning_work_spent <= 65_536 * report.search.planning_decisions);
    assert!(report.search.max_history_work_spent <= 8_192);
    assert!(report.search.max_planning_work_spent <= 65_536);
    assert_eq!(
        report.search.combined_work_spent,
        report.search.history_work_spent + report.search.planning_work_spent
    );
}

#[test]
fn search_physically_plants_then_progresses_and_replays_exactly() {
    let report = run_search(SMOKE_CASES[7], 480).unwrap();
    assert!(
        report.episode.actions.bombs_physically_placed > 0,
        "{report:?}"
    );
    assert!(report.episode.actions.bombs_detonated > 0, "{report:?}");
    assert!(
        report.search.post_plant_planning_decisions > 0,
        "{report:?}"
    );
    assert!(report.episode.shadow_exact && report.episode.replay_exact);
}

#[test]
fn cpu_challenger_search_smoke() {
    let mut reports = Vec::new();
    for case in SMOKE_CASES {
        let report = run_search(case, 480).unwrap();
        assert_eq!(report.episode.experiment_identity, "experiment-search-v1");
        assert!(report.episode.shadow_exact && report.episode.replay_exact);
        assert!(!report.episode.non_exempt_stall_metrics_available);
        assert_eq!(report.episode.observation_interval_updates, 3);
        assert_eq!(report.episode.input_delay_updates, 1);
        assert!(report.episode.opponent_queue.delivered > 0, "{report:?}");
        assert!(report.search.bootstrap_stops == 1, "{report:?}");
        println!(
            "GRENADIERS_CPU_SEARCH_REPORT={}",
            serde_json::to_string(&report).unwrap()
        );
        reports.push(report);
    }
    assert_eq!(
        reports[0],
        run_search(SMOKE_CASES[0], 480).unwrap(),
        "the frozen case must be deterministic"
    );
}

#[test]
#[ignore = "opt-in development measurement: 16 full physical episodes"]
fn cpu_challenger_search_development() {
    for case in DEVELOPMENT_CASES {
        let report = run_search(case, 10_800).unwrap();
        assert!(report.episode.shadow_exact && report.episode.replay_exact);
        println!(
            "GRENADIERS_CPU_SEARCH_REPORT={}",
            serde_json::to_string(&report).unwrap()
        );
    }
}

#[test]
fn controller_identity_is_a_sidecar_and_never_claims_hard70() {
    let controller = SearchController::default();
    assert_eq!(controller.identity_for_test(), "experiment-search-v1");
}

#[test]
fn admission_overlap_preserves_two_valid_equal_tick_records() {
    let stop = AcceptedAdmission {
        execution_tick: Tick(181),
        movement: Some(MovementIntent::Stop),
        bomb_accepted: false,
    };
    let moving = AcceptedAdmission {
        movement: Some(MovementIntent::Direction(
            grenadiers_core::game::Direction::East,
        )),
        ..stop
    };
    assert_eq!(queue_overlap(&[stop], &[stop, moving]), Some(1));
    assert_eq!(queue_overlap(&[stop, moving], &[stop, moving]), Some(2));
}

#[test]
fn capacity_rollover_keeps_a_new_equal_tick_stop_in_chronological_order() {
    let admission = |tick, movement| AcceptedAdmission {
        execution_tick: Tick(tick),
        movement: Some(movement),
        bomb_accepted: false,
    };
    let previous = (1..=32)
        .map(|tick| {
            admission(
                tick,
                MovementIntent::Direction(grenadiers_core::game::Direction::East),
            )
        })
        .collect::<Vec<_>>();
    let mut accepted = super::AcceptedHistory::new(grenadiers_core::game::SeatId::One);
    for record in &previous {
        accepted.record_admission(record.execution_tick, record.movement, false);
    }
    accepted.record_admission(Tick(32), Some(MovementIntent::Stop), false);
    let current = accepted.admissions().iter().copied().collect::<Vec<_>>();

    let overlap = queue_overlap(&previous, &current).unwrap();
    assert_eq!(overlap, 31);
    assert_eq!(current[overlap..], [admission(32, MovementIntent::Stop)]);
    assert!(
        current
            .windows(2)
            .all(|pair| { pair[0].execution_tick <= pair[1].execution_tick })
    );
}

#[test]
fn real_episode_plans_through_capacity_rollover_with_a_confirmed_stop_basis() {
    let report = run_search(SMOKE_CASES[7], 480).unwrap();
    assert!(report.search.history_records_ingested > 32, "{report:?}");
    assert!(report.search.basis_stops > 0, "{report:?}");
    assert!(
        report.search.post_plant_planning_decisions > 32,
        "{report:?}"
    );
    assert_eq!(report.search.admission_queue_resets, 0, "{report:?}");
    assert_eq!(report.search.chronology_resets, 0, "{report:?}");
    assert!(report.episode.shadow_exact && report.episode.replay_exact);
}

#[test]
fn seed17_retains_a_bounded_public_repeated_stall_trace() {
    let report = run_search(DEVELOPMENT_CASES[2], 10_800).unwrap();
    assert!(!report.repeated_stall_traces.is_empty(), "{report:?}");
    assert!(report.repeated_stall_traces.len() <= 4);
    for trace in &report.repeated_stall_traces {
        println!(
            "GRENADIERS_CPU_SEARCH_STALL_TRACE={}",
            serde_json::to_string(trace).unwrap()
        );
    }
    let first = &report.repeated_stall_traces[0];
    assert!(first.completed_candidates > 0);
    assert!(!first.visible_blocks.is_empty());
    assert!(!first.local_rows.is_empty());
    assert!(report.episode.shadow_exact && report.episode.replay_exact);
}
