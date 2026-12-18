use grenadiers_core::{
    game::{Direction, SeatId, Tick},
    room::{BoardSize, CpuDifficulty},
};

use super::{
    super::roster_runtime::{EvaluationOperation, RosterAction},
    hard72_stopped_corridor_tests::{
        TimedOperation, assert_round, capture, emit_comparison, for_each_case,
    },
    live_cpu_evaluation::{
        FULL_ROUND_CAP, run_v74_for_board, run_v74_solo_for_board, run_v75_for_board,
        run_v75_solo_for_board,
    },
    live_cpu_evaluation_types::{EpisodeEvidence, EvaluationCase, ReferenceScript},
};

#[test]
fn hard75_prebirth_farm_reaches_a_different_map23_approach() {
    let (control, candidate) = solo_pair(23, BoardSize::FifteenByThirteen, CpuDifficulty::Hard);
    let previous = cpu_actions(&control.1).collect::<Vec<_>>();
    let current = cpu_actions(&candidate.1).collect::<Vec<_>>();
    assert_eq!(previous[..77], current[..77]);
    assert_eq!(
        previous[77],
        (Tick(690), RosterAction::Movement(Some(Direction::South)))
    );
    assert_eq!(
        current[77],
        (Tick(690), RosterAction::Movement(Some(Direction::North)))
    );
    let old = &control.0.measurement.deterministic;
    let new = &candidate.0.measurement.deterministic;
    assert_eq!((old.running_updates, new.running_updates), (748, 863));
    assert_eq!(old.round_result.as_deref(), Some("Winner(One)"));
    assert_eq!(new.round_result, old.round_result);
    assert_eq!(
        (
            old.mobility[1].cell_transitions,
            new.mobility[1].cell_transitions
        ),
        (17, 22)
    );
    assert_eq!(
        (
            old.mobility[1].distinct_cells,
            new.mobility[1].distinct_cells
        ),
        (12, 18)
    );
    assert_eq!(
        old.accepted_cpu_actions.bombs,
        new.accepted_cpu_actions.bombs
    );
}

#[test]
#[ignore = "paired production Hard74 and Hard75 six-arena Solo screen"]
fn hard75_prebirth_farm_solo_screen() {
    for (board, arenas) in [
        (BoardSize::FifteenByThirteen, [11, 23]),
        (BoardSize::ThirteenByEleven, [31, 67]),
        (BoardSize::ElevenByNine, [41, 53]),
    ] {
        for arena in arenas {
            for difficulty in [
                CpuDifficulty::Easy,
                CpuDifficulty::Standard,
                CpuDifficulty::Hard,
            ] {
                let (control, candidate) = solo_pair(arena, board, difficulty);
                if difficulty != CpuDifficulty::Hard {
                    assert_eq!(control.1, candidate.1);
                    assert_eq!(
                        control.0.measurement.deterministic,
                        candidate.0.measurement.deterministic
                    );
                }
                emit_comparison(
                    "GRENADIERS_HARD75_PREBIRTH_SOLO_PAIR",
                    solo_case(arena, difficulty),
                    board,
                    (&control.0, &control.1),
                    (&candidate.0, &candidate.1),
                );
            }
        }
    }
}

#[test]
#[ignore = "paired production Hard74 and Hard75 72-case native replay screen"]
fn hard75_prebirth_farm_paired_production_screen() {
    assert_eq!(
        for_each_case(|case, board| {
            let control = capture(|| run_v74_for_board(case, FULL_ROUND_CAP, board).unwrap());
            let candidate = capture(|| run_v75_for_board(case, FULL_ROUND_CAP, board).unwrap());
            assert_round(&control.0, 74);
            assert_round(&candidate.0, 75);
            assert_eq!(control.0.initial_state, candidate.0.initial_state);
            assert_eq!(control.0.cpu_seeds, candidate.0.cpu_seeds);
            emit_comparison(
                "GRENADIERS_HARD75_PREBIRTH_PAIR",
                case,
                board,
                (&control.0, &control.1),
                (&candidate.0, &candidate.1),
            );
        }),
        72
    );
}

fn solo_pair(
    arena: u8,
    board: BoardSize,
    difficulty: CpuDifficulty,
) -> (
    (EpisodeEvidence, Vec<TimedOperation>),
    (EpisodeEvidence, Vec<TimedOperation>),
) {
    let case = solo_case(arena, difficulty);
    let control = capture(|| run_v74_solo_for_board(case, FULL_ROUND_CAP, board).unwrap());
    let candidate = capture(|| run_v75_solo_for_board(case, FULL_ROUND_CAP, board).unwrap());
    let versions = match difficulty {
        CpuDifficulty::Easy => (68, 68),
        CpuDifficulty::Standard => (62, 62),
        CpuDifficulty::Hard => (74, 75),
    };
    assert_round(&control.0, versions.0);
    assert_round(&candidate.0, versions.1);
    assert_eq!(control.0.initial_state, candidate.0.initial_state);
    assert_eq!(control.0.cpu_seeds, candidate.0.cpu_seeds);
    let cutoff = control
        .0
        .final_inspection
        .lifecycle
        .tick()
        .min(candidate.0.final_inspection.lifecycle.tick());
    assert!(human_prefix(&control.1, cutoff).eq(human_prefix(&candidate.1, cutoff)));
    (control, candidate)
}

fn solo_case(arena: u8, difficulty: CpuDifficulty) -> EvaluationCase {
    EvaluationCase {
        label: "live-solo-matched-corner-retreat",
        difficulty,
        arena_seed: arena,
        simulation_root_seed: 113,
        cpu_seed_set: 71,
        script: ReferenceScript::CornerRetreat,
    }
}

fn cpu_actions(inputs: &[TimedOperation]) -> impl Iterator<Item = (Tick, RosterAction)> + '_ {
    inputs.iter().filter_map(|(tick, action)| match action {
        EvaluationOperation::CpuAction {
            seat: SeatId::Two,
            action,
            ..
        } => Some((*tick, *action)),
        _ => None,
    })
}

fn human_prefix(inputs: &[TimedOperation], before: Tick) -> impl Iterator<Item = &TimedOperation> {
    inputs.iter().filter(move |(tick, action)| {
        *tick < before
            && matches!(
                action,
                EvaluationOperation::HumanAction {
                    seat: SeatId::One,
                    ..
                }
            )
    })
}
