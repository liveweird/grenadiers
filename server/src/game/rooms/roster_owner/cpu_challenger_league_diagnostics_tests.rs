use grenadiers_core::{
    cpu::{
        ManualIntent, MovementIntent,
        experimental::{
            CommandPhase, Diagnostics, NoPlan, RenewalDiagnostic, SelectedBombDiagnostic,
            SelectedProgramDiagnostic, SelectionKind,
        },
    },
    game::{CellId, Direction, EntityId, SeatId, Tick},
};

use super::{
    Focal, LeagueCase, ReferenceProfile, diagnostics_format::CoreDiagnostic,
    program::SearchProgramDiagnostics, run, run_with_diagnostics,
};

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
    assert_eq!(ordinary.schedule, diagnosed.schedule);
    assert_eq!(ordinary.human_actions, diagnosed.human_actions);
    assert_eq!(ordinary.cpu_actions, diagnosed.cpu_actions);
    assert_eq!(
        ordinary.sides[usize::from(ordinary.focal_seat == "two")].search_program_diagnostics,
        diagnosed.sides[usize::from(diagnosed.focal_seat == "two")].search_program_diagnostics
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
fn selected_program_adapter_serializes_model_facts_without_physical_claims() {
    let core = Diagnostics {
        selected: Some(selected(SelectionKind::FreshTimedPlant, CommandPhase::Turn)),
        renewal: RenewalDiagnostic::Accepted,
        ..Diagnostics::default()
    };
    let serialized = serde_json::to_value(CoreDiagnostic::from_core(core)).unwrap();

    assert_eq!(
        serialized["selectedProgram"],
        serde_json::json!({
            "kind": "plant",
            "executionTick": 41,
            "movement": "east",
            "manual": "bomb",
            "root": "east",
            "turn": "north",
            "switchAt": 44,
            "endAt": 50,
            "retireAt": 80,
            "bomb": {
                "owner": 7,
                "cell": {"column": 6, "row": 5},
                "range": 3,
                "placedAt": 41,
                "confirmedId": 9,
                "requestedDetonation": 100,
                "expectedDetonation": 90
            },
            "commandPhase": "turn"
        })
    );
    assert_eq!(
        serialized["renewal"],
        serde_json::json!({"status": "accepted", "refusal": null})
    );
    assert!(serialized.get("movementAccepted").is_none());
    assert!(serialized.get("bombPlaced").is_none());
}

#[test]
fn no_selection_and_refused_renewal_are_explicit_without_stale_program_metadata() {
    let core = Diagnostics {
        selected: None,
        renewal: RenewalDiagnostic::Refused(NoPlan::NoCompletedCandidate),
        ..Diagnostics::default()
    };
    let serialized = serde_json::to_value(CoreDiagnostic::from_core(core)).unwrap();

    assert!(serialized["selectedProgram"].is_null());
    assert_eq!(
        serialized["renewal"],
        serde_json::json!({
            "status": "refused",
            "refusal": "noCompletedCandidate"
        })
    );
}

#[test]
fn unbound_plant_preserves_known_fuse_facts_without_inventing_cell_range_or_chain_timing() {
    let mut selected = selected(SelectionKind::FreshTimedPlant, CommandPhase::Root);
    selected.bomb = selected.bomb.map(|bomb| SelectedBombDiagnostic {
        cell: None,
        range: None,
        confirmed_id: None,
        expected_detonation: None,
        ..bomb
    });
    let serialized = serde_json::to_value(CoreDiagnostic::from_core(Diagnostics {
        selected: Some(selected),
        ..Diagnostics::default()
    }))
    .unwrap();
    let bomb = &serialized["selectedProgram"]["bomb"];

    assert_eq!(bomb["owner"], 7);
    assert_eq!(bomb["placedAt"], 41);
    assert_eq!(bomb["requestedDetonation"], 100);
    assert!(bomb["cell"].is_null());
    assert!(bomb["range"].is_null());
    assert!(bomb["confirmedId"].is_null());
    assert!(bomb["expectedDetonation"].is_null());
}

#[test]
fn cumulative_program_counters_cover_each_selection_phase_and_ignore_missing_core() {
    let mut counters = SearchProgramDiagnostics::default();
    for (kind, phase, renewal) in [
        (
            SelectionKind::ProjectedMove,
            CommandPhase::Root,
            RenewalDiagnostic::NotAttempted,
        ),
        (
            SelectionKind::FreshTimedPlant,
            CommandPhase::Turn,
            RenewalDiagnostic::Accepted,
        ),
        (
            SelectionKind::ObservedRecovery,
            CommandPhase::StopTail,
            RenewalDiagnostic::Refused(NoPlan::WorkExhausted),
        ),
        (
            SelectionKind::RetainedEscape,
            CommandPhase::Root,
            RenewalDiagnostic::NotAttempted,
        ),
    ] {
        let mut selected = selected(kind, phase);
        if kind == SelectionKind::RetainedEscape {
            selected.command_phase = None;
        }
        counters.record(Some(Diagnostics {
            selected: Some(selected),
            renewal,
            ..Diagnostics::default()
        }));
    }
    counters.record(None);
    counters.record(Some(Diagnostics {
        selected: None,
        ..Diagnostics::default()
    }));

    assert_eq!(counters.decisions_with_core_diagnostics, 5);
    assert_eq!(counters.selection_move, 1);
    assert_eq!(counters.selection_plant, 1);
    assert_eq!(counters.selection_observed_recovery, 1);
    assert_eq!(counters.selection_retained, 1);
    assert_eq!(counters.no_selection, 1);
    assert_eq!(counters.bound_early_detonation_predictions, 4);
    assert_eq!(counters.renewal_attempted, 2);
    assert_eq!(counters.renewal_accepted, 1);
    assert_eq!(counters.renewal_refused, 1);
    assert_eq!(counters.command_root, 1);
    assert_eq!(counters.command_turn, 1);
    assert_eq!(counters.command_stop_tail, 1);
    assert_eq!(counters.command_unknown, 2);
}

fn selected(kind: SelectionKind, command_phase: CommandPhase) -> SelectedProgramDiagnostic {
    SelectedProgramDiagnostic {
        kind,
        execution_tick: Tick(41),
        movement: MovementIntent::Direction(Direction::East),
        manual: Some(ManualIntent::Bomb),
        root: Some(Direction::East),
        turn: Some(Direction::North),
        switch_at: Some(Tick(44)),
        end_at: Some(Tick(50)),
        retire_at: Some(Tick(80)),
        bomb: Some(SelectedBombDiagnostic {
            owner: EntityId(7),
            cell: Some(CellId::new(6, 5)),
            range: Some(3),
            placed_at: Tick(41),
            confirmed_id: Some(EntityId(9)),
            requested_detonation: Some(Tick(100)),
            expected_detonation: Some(Tick(90)),
        }),
        command_phase: Some(command_phase),
    }
}

#[test]
fn bootstrap_diagnostic_has_no_stale_core_or_cumulative_program_decision() {
    let report = run_with_diagnostics(losing_case(), 3, 80).expect("bootstrap diagnostic");
    let search = &report.sides[usize::from(report.focal_seat == "two")];
    assert_eq!(
        search
            .search_program_diagnostics
            .as_ref()
            .unwrap()
            .decisions_with_core_diagnostics,
        0
    );
    let trace = report.decision_diagnostics.unwrap();
    assert_eq!(trace.len(), 1);
    assert!(serde_json::to_value(&trace[0]).unwrap()["core"].is_null());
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
