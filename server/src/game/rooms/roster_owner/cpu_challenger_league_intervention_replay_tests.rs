use super::intervention::{MovementSegment, MovementTape};
use super::{Focal, LeagueCase, ReferenceProfile, run, run_with_death_intervention};
use super::{
    intervention::{InterventionStatus, evaluate_test_fork},
    intervention_capture::CapturedOperation,
    intervention_test_support::{authored_death_fork, authored_death_fork_at},
};
use grenadiers_core::{cpu::MovementIntent, game::SeatId};
use grenadiers_core::{game::SpeedLevel, room::RoomSettings};

use super::super::super::super::replay_v43;
use super::runtime::fixture;

const INTERVENTION_REPORT_PREFIX: &str = "GRENADIERS_CPU_DEATH_INTERVENTION=";

#[test]
fn movement_tape_uses_latest_segment_at_each_publication_slot() {
    let tape = MovementTape {
        label: "east-then-stop".to_owned(),
        segments: vec![
            MovementSegment {
                switch_offset: 0,
                movement: MovementIntent::Direction(grenadiers_core::game::Direction::East),
            },
            MovementSegment {
                switch_offset: 60,
                movement: MovementIntent::Stop,
            },
        ],
    };

    assert_eq!(
        tape.movement_at(57),
        Some(MovementIntent::Direction(
            grenadiers_core::game::Direction::East
        ))
    );
    assert_eq!(tape.movement_at(60), Some(MovementIntent::Stop));
}

#[test]
fn capture_is_opt_in_and_preserves_original_execution_facts() {
    let case = selected_map_29_case();
    let ordinary = run(case, 120).expect("ordinary selected case prefix");
    let (captured, probe) =
        run_with_death_intervention(case, 120).expect("captured selected case prefix");

    let mut ordinary = serde_json::to_value(ordinary).unwrap();
    let mut captured = serde_json::to_value(captured).unwrap();
    normalize_report_timings(&mut ordinary);
    normalize_report_timings(&mut captured);
    assert_eq!(ordinary, captured);
    assert_eq!(
        probe.status,
        super::intervention::InterventionStatus::NoFocalDeath
    );
}

fn normalize_report_timings(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(fields) => {
            for (key, value) in fields {
                if matches!(
                    key.as_str(),
                    "controllerTimeNanos"
                        | "timeNanos"
                        | "evaluatorTimeNanos"
                        | "waitMetricStartCaptureTimeNanos"
                ) {
                    *value = serde_json::Value::from(0);
                } else {
                    normalize_report_timings(value);
                }
            }
        }
        serde_json::Value::Array(values) => {
            values.iter_mut().for_each(normalize_report_timings);
        }
        _ => {}
    }
}

#[test]
fn stale_epoch_in_captured_control_is_explicitly_unsupported() {
    let mut fork = authored_death_fork(false);
    let operation = fork
        .operations
        .iter_mut()
        .find_map(|operation| match operation {
            CapturedOperation::Ordinary(
                super::super::super::super::roster_runtime::EvaluationOperation::HumanAction {
                    epoch,
                    ..
                },
            ) => Some(epoch),
            _ => None,
        })
        .expect("authored fork contains a manual request");
    *operation = operation.saturating_add(1);

    let probe = evaluate_test_fork(fork, vec![stop_tape()]);
    assert_eq!(probe.status, InterventionStatus::Unsupported);
    assert!(!probe.control_replay_exact);
    assert!(probe.attempts.is_empty());
    assert!(
        probe
            .diagnostic
            .as_deref()
            .is_some_and(|value| value.contains("recorded human action rejected"))
    );
}

#[test]
fn direct_fork_evaluation_rejects_changed_runtime_rules() {
    let mut fork = authored_death_fork(false);
    let settings = RoomSettings::new(SpeedLevel::Base, 256, 3, 150)
        .unwrap()
        .with_bomb_capacity_drop_multiplier(
            grenadiers_core::room::BombCapacityDropMultiplier::DEFAULT,
        );
    let mut recording = replay_v43::RecordingRosterRuntime::new_for_evaluation(
        fixture::configuration(),
        settings,
        fixture::generation_seeds(39),
        [93; 32],
        Vec::new(),
    )
    .unwrap();
    fixture::start_round(&mut recording).unwrap();
    fork.runtime = recording.runtime().clone();

    let probe = evaluate_test_fork(fork, vec![stop_tape()]);
    assert_eq!(probe.status, InterventionStatus::Unsupported);
    assert!(!probe.control_replay_exact);
    assert!(probe.attempts.is_empty());
    assert_eq!(
        probe.diagnostic.as_deref(),
        Some("death intervention unsupported rules or active mechanics")
    );
}

#[test]
fn opponent_eof_stop_is_admitted_at_the_first_aligned_new_slot() {
    let fork = authored_death_fork(false);
    let checkpoint_tick = fork.checkpoint_tick;
    let original_death_tick = fork.death_tick;
    let probe = evaluate_test_fork(fork, vec![bend_tape()]);
    let eof_tick = probe.declared_eof_stop_admission_tick.unwrap();
    assert!(eof_tick >= original_death_tick);
    assert_eq!((eof_tick - checkpoint_tick) % 3, 0);
}

#[test]
fn opponent_eof_stop_rounds_an_unaligned_death_up_to_the_next_slot() {
    let fork = authored_death_fork_at(false, 13);
    let checkpoint_tick = fork.checkpoint_tick;
    let original_death_tick = fork.death_tick;
    let probe = evaluate_test_fork(fork, vec![bend_tape()]);

    let eof_tick = probe.declared_eof_stop_admission_tick.unwrap();
    assert!(eof_tick > original_death_tick);
    assert!(eof_tick - original_death_tick <= 2);
    assert_eq!((eof_tick - checkpoint_tick) % 3, 0);
}

#[test]
#[ignore = "opt-in selected map-29 bounded death-intervention probe"]
fn selected_map_29_death_intervention_probe() {
    let (report, probe) =
        run_with_death_intervention(selected_map_29_case(), super::LEAGUE_UPDATE_CAP)
            .expect("selected map-29 intervention run");
    assert_eq!(report.arena_seed, 29);
    assert_eq!(report.simulation_seed, 101);
    assert_eq!(report.focal_seat, "one");
    assert_eq!(report.physical_subset_fingerprint, "15be4c82bdf5436c");
    assert_eq!(probe.original_death_tick, Some(9_007));
    println!(
        "{INTERVENTION_REPORT_PREFIX}{}",
        serde_json::to_string(&probe.artifact()).expect("serialize intervention report")
    );
}

fn selected_map_29_case() -> LeagueCase {
    LeagueCase {
        label: "selected-map-29-death-intervention",
        arena_seed: 29,
        simulation_seed: 101,
        focal_seed: 47,
        reference_seed: 31,
        focal: Focal::Search,
        focal_seat: SeatId::One,
        reference: ReferenceProfile::Hard70,
    }
}

fn stop_tape() -> MovementTape {
    MovementTape {
        label: "stop".to_owned(),
        segments: vec![MovementSegment {
            switch_offset: 0,
            movement: MovementIntent::Stop,
        }],
    }
}

fn bend_tape() -> MovementTape {
    MovementTape {
        label: "east-then-north".to_owned(),
        segments: vec![
            MovementSegment {
                switch_offset: 0,
                movement: MovementIntent::Direction(grenadiers_core::game::Direction::East),
            },
            MovementSegment {
                switch_offset: 60,
                movement: MovementIntent::Direction(grenadiers_core::game::Direction::North),
            },
            MovementSegment {
                switch_offset: 120,
                movement: MovementIntent::Stop,
            },
        ],
    }
}
