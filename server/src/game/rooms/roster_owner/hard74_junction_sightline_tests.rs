use grenadiers_core::{
    game::{Direction, SeatId, Tick},
    room::BoardSize,
};

use super::{
    super::roster_runtime::{EvaluationOperation, RosterAction},
    hard72_stopped_corridor_tests::{
        TimedOperation, assert_round, capture, case, emit_pair, for_each_case,
    },
    live_cpu_evaluation::{FULL_ROUND_CAP, run_v73_for_board, run_v74_for_board},
    live_cpu_evaluation_types::{EpisodeEvidence, EvaluationCase, ReferenceScript},
};

#[test]
fn hard74_junction_sightline_reaches_the_western_map41_turn() {
    let case = case(41, 113, 71, ReferenceScript::BombRetreat);
    let [(control, expected), (candidate, actual)] =
        record_pair(case, BoardSize::FifteenByThirteen);
    let divergence = expected.iter().zip(&actual).find(|(old, new)| old != new);
    assert!(matches!(
        divergence,
        Some((
            (
                Tick(900),
                EvaluationOperation::CpuAction {
                    seat: SeatId::Two,
                    action: RosterAction::Movement(Some(Direction::North)),
                    ..
                }
            ),
            (
                Tick(900),
                EvaluationOperation::CpuAction {
                    seat: SeatId::Two,
                    action: RosterAction::Movement(Some(Direction::West)),
                    ..
                }
            )
        ))
    ));
    assert!(actual.iter().any(|operation| matches!(
        operation,
        (
            Tick(1_002),
            EvaluationOperation::CpuAction {
                seat: SeatId::Two,
                action: RosterAction::Movement(Some(Direction::North)),
                ..
            }
        )
    )));
    let control = &control.measurement.deterministic;
    let candidate = &candidate.measurement.deterministic;
    assert_eq!(control.round_result.as_deref(), Some("Winner(Three)"));
    assert_eq!(candidate.round_result, control.round_result);
    assert_eq!(control.running_updates, 896);
    assert_eq!(candidate.running_updates, 1_323);
    let focal = SeatId::Two.index();
    assert_eq!(control.mobility[focal].alive_updates, 813);
    assert_eq!(candidate.mobility[focal].alive_updates, 1_322);
    assert_eq!(control.mobility[focal].cell_transitions, 19);
    assert_eq!(candidate.mobility[focal].cell_transitions, 30);
}

#[test]
fn hard74_junction_sightline_preserves_the_small_false_junction_and_quiet_controls() {
    for (arena, board) in [
        (53, BoardSize::ThirteenByEleven),
        (67, BoardSize::FifteenByThirteen),
        (79, BoardSize::FifteenByThirteen),
    ] {
        let case = case(arena, 113, 71, ReferenceScript::BombRetreat);
        let [(control, expected), (candidate, actual)] = record_pair(case, board);
        assert_eq!(expected, actual);
        assert_eq!(
            control.final_inspection.simulation,
            candidate.final_inspection.simulation
        );
        assert_eq!(
            control.final_inspection.reports,
            candidate.final_inspection.reports
        );
    }
}

#[test]
#[ignore = "paired production Hard73 and Hard74 72-case native replay screen"]
fn hard74_junction_sightline_paired_production_screen() {
    assert_eq!(for_each_case(compare_native_pair), 72);
}

fn compare_native_pair(case: EvaluationCase, board: BoardSize) {
    let [(control, expected), (candidate, actual)] = record_pair(case, board);
    emit_pair(
        "GRENADIERS_HARD74_JUNCTION_SIGHTLINE_PAIR",
        case,
        board,
        (&control, &expected),
        (&candidate, &actual),
    );
}

fn record_pair(
    case: EvaluationCase,
    board: BoardSize,
) -> [(EpisodeEvidence, Vec<TimedOperation>); 2] {
    let control = capture(|| {
        run_v73_for_board(case, FULL_ROUND_CAP, board)
            .unwrap_or_else(|error| panic!("Hard73 {case:?} {board:?}: {error}"))
    });
    let candidate = capture(|| {
        run_v74_for_board(case, FULL_ROUND_CAP, board)
            .unwrap_or_else(|error| panic!("Hard74 {case:?} {board:?}: {error}"))
    });
    assert_round(&control.0, 73);
    assert_round(&candidate.0, 74);
    [control, candidate]
}
