use grenadiers_core::{
    cpu::MovementIntent,
    game::{CellId, Direction, Position, SpeedLevel},
};

use super::{
    intervention::{
        AttemptOutcome, InterventionStatus, MovementSegment, MovementTape, evaluate_test_fork,
    },
    intervention_tapes::generate_intervention_tapes,
    intervention_test_support::{authored_death_fork, authored_terminal_fork, observation},
};

#[test]
fn generated_family_is_accepted_by_the_intervention_tape_boundary() {
    let observed = observation(Position::center(CellId::new(7, 7)), SpeedLevel::Base);
    let tapes = generate_intervention_tapes(&observed);

    assert!(!tapes.is_empty());
    for tape in tapes {
        assert_eq!(tape.validate(), Ok(()), "generated tape {}", tape.label);
    }
}

#[test]
fn preserved_and_capacity_blocked_manuals_remain_valid_native_attempts() {
    let stopped = evaluate_test_fork(
        authored_death_fork(false),
        vec![tape("stop", MovementIntent::Stop)],
    );
    assert_eq!(stopped.status, InterventionStatus::NoRescue);
    assert!(stopped.control_replay_exact);
    assert_eq!(stopped.attempts[0].outcome, AttemptOutcome::FocalDied);

    let bend = bend_tape();
    let escaped = evaluate_test_fork(authored_death_fork(false), vec![bend.clone()]);
    assert_eq!(escaped.status, InterventionStatus::Rescue);
    assert_eq!(escaped.successful_tape, Some(bend));
    assert_eq!(escaped.attempts[0].outcome, AttemptOutcome::Rescue);
    assert_eq!(escaped.completed_attempts, 1);
    assert_eq!(escaped.unsupported_attempts, 0);
}

#[test]
fn alive_at_original_death_but_dead_before_horizon_is_not_a_rescue() {
    let report = evaluate_test_fork(authored_death_fork(true), vec![bend_tape()]);

    assert_eq!(report.status, InterventionStatus::NoRescue);
    assert!(report.control_replay_exact);
    assert_eq!(report.attempts[0].outcome, AttemptOutcome::FocalDied);
    assert!(report.attempts[0].endpoint_tick > report.original_death_tick.unwrap());
}

#[test]
fn focal_alive_natural_win_before_control_death_is_a_rescue() {
    let report = evaluate_test_fork(authored_terminal_fork(), vec![terminal_tape()]);

    assert_eq!(report.status, InterventionStatus::Rescue);
    assert!(report.control_replay_exact);
    assert_eq!(report.attempts[0].outcome, AttemptOutcome::Rescue);
    assert!(report.attempts[0].terminal_result.is_some());
    let endpoint = report.attempts[0].endpoint_tick;
    let original = report.original_death_tick.unwrap();
    assert!(
        endpoint < original,
        "terminal endpoint {endpoint} must precede control death {original}"
    );
}

#[test]
fn focal_natural_death_before_control_death_is_not_unsupported() {
    let report = evaluate_test_fork(
        authored_terminal_fork(),
        vec![tape("terminal-stop", MovementIntent::Stop)],
    );

    assert_eq!(report.status, InterventionStatus::NoRescue);
    assert!(report.control_replay_exact);
    assert_eq!(report.attempts[0].outcome, AttemptOutcome::FocalDied);
    assert!(report.attempts[0].terminal_result.is_some());
    assert!(report.attempts[0].endpoint_tick < report.original_death_tick.unwrap());
}

fn terminal_tape() -> MovementTape {
    MovementTape {
        label: "north-then-east".to_owned(),
        segments: vec![
            MovementSegment {
                switch_offset: 0,
                movement: MovementIntent::Direction(Direction::North),
            },
            MovementSegment {
                switch_offset: 60,
                movement: MovementIntent::Direction(Direction::East),
            },
            MovementSegment {
                switch_offset: 120,
                movement: MovementIntent::Stop,
            },
        ],
    }
}

fn bend_tape() -> MovementTape {
    MovementTape {
        label: "east-then-north".to_owned(),
        segments: vec![
            MovementSegment {
                switch_offset: 0,
                movement: MovementIntent::Direction(Direction::East),
            },
            MovementSegment {
                switch_offset: 60,
                movement: MovementIntent::Direction(Direction::North),
            },
            MovementSegment {
                switch_offset: 120,
                movement: MovementIntent::Stop,
            },
        ],
    }
}

fn tape(label: &str, movement: MovementIntent) -> MovementTape {
    MovementTape {
        label: label.to_owned(),
        segments: vec![
            MovementSegment {
                switch_offset: 0,
                movement,
            },
            MovementSegment {
                switch_offset: 60,
                movement: MovementIntent::Stop,
            },
        ],
    }
}
