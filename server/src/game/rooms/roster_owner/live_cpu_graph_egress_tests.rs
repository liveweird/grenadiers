use std::cell::RefCell;

use grenadiers_core::{
    cpu::survival::WORK_ALLOWANCE,
    game::{Direction, SeatId, Tick},
    room::{BoardSize, CpuDifficulty},
};

use super::{
    super::roster_runtime::{EvaluationOperation, RosterAction},
    live_cpu_evaluation::{FULL_ROUND_CAP, run, run_for_board, run_v71, run_v71_for_board},
    live_cpu_evaluation_types::{EpisodeEvidence, EvaluationCase, ReferenceScript},
};

type TimedOperation = (Tick, EvaluationOperation);

thread_local! {
    static OPERATIONS: RefCell<Option<Vec<TimedOperation>>> = const { RefCell::new(None) };
}

struct Capture;

impl Drop for Capture {
    fn drop(&mut self) {
        OPERATIONS.with(|operations| *operations.borrow_mut() = None);
    }
}

pub(super) fn observe_operation(tick: Tick, operation: EvaluationOperation) {
    OPERATIONS.with(|operations| {
        if let Some(operations) = operations.borrow_mut().as_mut() {
            operations.push((tick, operation));
        }
    });
}

fn capture(run: impl FnOnce() -> EpisodeEvidence) -> (EpisodeEvidence, Vec<TimedOperation>) {
    OPERATIONS.with(|operations| {
        assert!(operations.borrow_mut().replace(Vec::new()).is_none());
    });
    let guard = Capture;
    let evidence = run();
    let operations = OPERATIONS.with(|operations| operations.borrow_mut().take().unwrap());
    drop(guard);
    (evidence, operations)
}

#[test]
fn hard71_graph_escape_replays_the_focal_round_through_ordinary_dispatch() {
    let case = case(67, 113, ReferenceScript::BombRetreat);
    let (control, archived) = capture(|| run(case, FULL_ROUND_CAP).expect("Replay43 control"));
    let (candidate, actual) =
        capture(|| run_v71(case, FULL_ROUND_CAP).expect("Replay44 candidate"));
    assert_round(&control, 70);
    assert_round(&candidate, 71);
    assert_eq!(control.measurement.deterministic.running_updates, 2161);
    assert_eq!(
        control.measurement.deterministic.round_result.as_deref(),
        Some("Winner(Three)")
    );
    assert!(issued(&archived, Tick(822), SeatId::Two, Direction::North));
    assert_eq!(candidate.measurement.deterministic.running_updates, 1736);
    assert_eq!(
        candidate.measurement.deterministic.round_result.as_deref(),
        Some("Winner(Two)")
    );
    assert_eq!(
        candidate.measurement.deterministic.events.actor_eliminated[SeatId::Two.index()],
        0
    );
    for (tick, direction) in [
        (822, Direction::South),
        (837, Direction::South),
        (852, Direction::South),
        (867, Direction::West),
        (882, Direction::West),
        (897, Direction::West),
        (912, Direction::West),
    ] {
        assert!(
            issued(&actual, Tick(tick), SeatId::Two, direction),
            "missing actual move {direction:?} at {tick}"
        );
    }
}

#[test]
fn hard71_graph_egress_leaves_a_quiet_round_trajectory_exact() {
    let case = case(79, 113, ReferenceScript::BombRetreat);
    let (control, archived) = capture(|| run(case, FULL_ROUND_CAP).expect("Replay43 control"));
    let (candidate, actual) =
        capture(|| run_v71(case, FULL_ROUND_CAP).expect("Replay44 candidate"));
    assert_round(&control, 70);
    assert_round(&candidate, 71);
    assert_eq!(archived, actual);
    assert_eq!(
        control.final_inspection.simulation,
        candidate.final_inspection.simulation
    );
    assert_eq!(
        control.final_inspection.reports,
        candidate.final_inspection.reports
    );
}

#[test]
fn hard71_graph_small_board_rescues_a_different_cpu_seat() {
    let case = case(31, 113, ReferenceScript::FixedIdle);
    let board = BoardSize::ElevenByNine;
    let (control, archived) =
        capture(|| run_for_board(case, FULL_ROUND_CAP, board).expect("Replay43 small board"));
    let (candidate, actual) =
        capture(|| run_v71_for_board(case, FULL_ROUND_CAP, board).expect("Replay44 small board"));
    assert_round(&control, 70);
    assert_round(&candidate, 71);
    assert_eq!(
        control.measurement.deterministic.round_result.as_deref(),
        Some("Winner(One)")
    );
    assert_eq!(
        candidate.measurement.deterministic.round_result.as_deref(),
        Some("Winner(Four)")
    );
    assert!(issued(&archived, Tick(1464), SeatId::Four, Direction::West));
    assert!(issued(&actual, Tick(1464), SeatId::Four, Direction::South));
}

#[test]
fn hard71_graph_does_not_detour_into_a_closing_lane_while_storm_slowed() {
    let case = case(53, 113, ReferenceScript::BombRetreat);
    let board = BoardSize::ElevenByNine;
    let (control, archived) =
        capture(|| run_for_board(case, FULL_ROUND_CAP, board).expect("Replay43 small board"));
    let (candidate, actual) =
        capture(|| run_v71_for_board(case, FULL_ROUND_CAP, board).expect("Replay44 small board"));
    assert_round(&control, 70);
    assert_round(&candidate, 71);
    assert!(issued(
        &archived,
        Tick(846),
        SeatId::Three,
        Direction::South
    ));
    assert_eq!(archived, actual);
    assert_eq!(
        control.final_inspection.simulation,
        candidate.final_inspection.simulation,
    );
}

#[test]
#[ignore = "paired production Hard70 and Hard71 native development replay screen"]
fn hard71_graph_egress_paired_development_screen() {
    for (arena, root, cpu_seeds) in [41, 53, 67, 79]
        .map(|arena| (arena, 113, &[71, 91][..]))
        .into_iter()
        .chain(
            [3, 7, 11, 17, 23, 29, 31, 37]
                .into_iter()
                .flat_map(|arena| [113, 197].map(|root| (arena, root, &[71][..]))),
        )
    {
        for &seed in cpu_seeds {
            for script in [ReferenceScript::FixedIdle, ReferenceScript::BombRetreat] {
                compare_native_pair(EvaluationCase {
                    cpu_seed_set: seed,
                    ..case(arena, root, script)
                });
            }
        }
    }
}

fn compare_native_pair(case: EvaluationCase) {
    let (control, archived) = capture(|| {
        run(case, FULL_ROUND_CAP).unwrap_or_else(|error| panic!("Replay43 {case:?}: {error}"))
    });
    let (candidate, actual) = capture(|| {
        run_v71(case, FULL_ROUND_CAP).unwrap_or_else(|error| panic!("Replay44 {case:?}: {error}"))
    });
    assert_round(&control, 70);
    assert_round(&candidate, 71);
    let old_report = &control.measurement.deterministic;
    let new_report = &candidate.measurement.deterministic;
    let changed = archived != actual;
    let divergent_operation = archived.iter().zip(&actual).find(|(old, new)| old != new);
    println!(
        "GRENADIERS_HARD71_GRAPH_PRODUCTION_PAIR={}",
        serde_json::json!({
            "control": old_report,
            "candidate": new_report,
            "acceptedTraceChanged": changed,
            "divergentOperation": divergent_operation.map(|(old, new)| format!("{old:?} -> {new:?}")),
        })
    );
    if !changed {
        assert_eq!(
            control.final_inspection.simulation, candidate.final_inspection.simulation,
            "{case:?}"
        );
        assert_eq!(
            control.final_inspection.reports, candidate.final_inspection.reports,
            "{case:?}"
        );
    }
    if new_report.round_result.as_deref() == Some("Winner(One)") {
        assert_eq!(old_report.round_result, new_report.round_result, "{case:?}");
    }
}

fn case(arena_seed: u8, simulation_root_seed: u8, script: ReferenceScript) -> EvaluationCase {
    EvaluationCase {
        label: "hard71-graph-egress",
        difficulty: CpuDifficulty::Hard,
        arena_seed,
        simulation_root_seed,
        cpu_seed_set: 71,
        script,
    }
}

fn assert_round(evidence: &EpisodeEvidence, version: u16) {
    let report = &evidence.measurement.deterministic;
    assert_eq!(report.profile_version, version);
    assert!(report.shadow_exact && report.replay_exact && report.terminal && !report.censored);
    assert_eq!(
        report.queue.failed + report.queue.dropped + report.queue.outstanding,
        0
    );
    assert!(report.queue.max_work <= WORK_ALLOWANCE);
}

fn issued(operations: &[TimedOperation], tick: Tick, seat: SeatId, direction: Direction) -> bool {
    operations.iter().any(|&(at, operation)| {
        at == tick
            && matches!(operation, EvaluationOperation::CpuAction {
            seat: owner, action: RosterAction::Movement(Some(actual)), ..
        } if owner == seat && actual == direction)
    })
}
