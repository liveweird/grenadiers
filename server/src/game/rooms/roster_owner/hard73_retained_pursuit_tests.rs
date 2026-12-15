use grenadiers_core::{
    game::{Direction, SeatId, Tick},
    room::BoardSize,
};

use super::{
    super::roster_runtime::{EvaluationOperation, RosterAction},
    hard72_stopped_corridor_tests::{assert_round, capture, case, emit_pair, for_each_case},
    live_cpu_evaluation::{FULL_ROUND_CAP, run_v72_for_board, run_v73_for_board},
    live_cpu_evaluation_types::{EvaluationCase, ReferenceScript},
};

#[test]
fn hard73_retained_pursuit_resumes_after_the_map41_invalidation() {
    let case = case(41, 113, 71, ReferenceScript::BombRetreat);
    let (control, expected) = capture(|| {
        run_v72_for_board(case, FULL_ROUND_CAP, BoardSize::FifteenByThirteen)
            .expect("Replay45 Map41 control")
    });
    let (candidate, actual) = capture(|| {
        run_v73_for_board(case, FULL_ROUND_CAP, BoardSize::FifteenByThirteen)
            .expect("Replay46 Map41 candidate")
    });
    assert_round(&control, 72);
    assert_round(&candidate, 73);
    let divergence = expected.iter().zip(&actual).find(|(old, new)| old != new);
    assert!(matches!(
        divergence,
        Some((
            (
                Tick(840),
                EvaluationOperation::CpuAction {
                    seat: SeatId::Two,
                    action: RosterAction::Movement(None),
                    ..
                }
            ),
            (
                Tick(840),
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
            Tick(900),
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
    assert_eq!(candidate.running_updates, control.running_updates);
    let focal = SeatId::Two.index();
    assert_eq!(control.mobility[focal].alive_updates, 784);
    assert_eq!(candidate.mobility[focal].alive_updates, 813);
    assert_eq!(control.mobility[focal].cell_transitions, 18);
    assert_eq!(candidate.mobility[focal].cell_transitions, 19);
}

#[test]
fn hard73_retained_pursuit_keeps_both_quiet_controls_exact() {
    for arena in [67, 79] {
        let case = case(arena, 113, 71, ReferenceScript::BombRetreat);
        let (control, expected) = capture(|| {
            run_v72_for_board(case, FULL_ROUND_CAP, BoardSize::FifteenByThirteen)
                .expect("Replay45 control")
        });
        let (candidate, actual) = capture(|| {
            run_v73_for_board(case, FULL_ROUND_CAP, BoardSize::FifteenByThirteen)
                .expect("Replay46 candidate")
        });
        assert_round(&control, 72);
        assert_round(&candidate, 73);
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
#[ignore = "paired production Hard72 and Hard73 72-case native replay screen"]
fn hard73_retained_pursuit_paired_production_screen() {
    assert_eq!(for_each_case(compare_native_pair), 72);
}

fn compare_native_pair(case: EvaluationCase, board: BoardSize) {
    let (control, expected) = capture(|| {
        run_v72_for_board(case, FULL_ROUND_CAP, board)
            .unwrap_or_else(|error| panic!("Hard72 {case:?} {board:?}: {error}"))
    });
    let (candidate, actual) = capture(|| {
        run_v73_for_board(case, FULL_ROUND_CAP, board)
            .unwrap_or_else(|error| panic!("Hard73 {case:?} {board:?}: {error}"))
    });
    assert_round(&control, 72);
    assert_round(&candidate, 73);
    emit_pair(
        "GRENADIERS_HARD73_RETAINED_PURSUIT_PAIR",
        case,
        board,
        (&control, &expected),
        (&candidate, &actual),
    );
}
