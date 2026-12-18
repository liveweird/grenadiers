use std::cell::RefCell;

use grenadiers_core::{
    cpu::survival::WORK_ALLOWANCE,
    game::{Direction, SeatId, Tick},
    room::{BoardSize, CpuDifficulty},
};

use super::{
    super::roster_runtime::{EvaluationOperation, RosterAction},
    live_cpu_evaluation::{FULL_ROUND_CAP, run_v71_for_board, run_v72, run_v72_for_board},
    live_cpu_evaluation_types::{EpisodeEvidence, EvaluationCase, ReferenceScript},
};

pub(super) type TimedOperation = (Tick, EvaluationOperation);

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

pub(super) fn capture(
    run: impl FnOnce() -> EpisodeEvidence,
) -> (EpisodeEvidence, Vec<TimedOperation>) {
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
fn hard72_stopped_corridor_map41_completes_the_focal_route() {
    let case = case(41, 113, 71, ReferenceScript::BombRetreat);
    let (candidate, actual) = capture(|| run_v72(case, FULL_ROUND_CAP).expect("Replay45 Map41"));
    assert_round(&candidate, 72);
    let report = &candidate.measurement.deterministic;
    assert_eq!(report.running_updates, 896);
    assert_eq!(report.round_result.as_deref(), Some("Winner(Three)"));
    for (tick, direction) in [
        (795, Direction::South),
        (810, Direction::West),
        (825, Direction::West),
    ] {
        assert!(
            issued(&actual, Tick(tick), SeatId::Two, direction),
            "missing Seat Two move {direction:?} at {tick}"
        );
    }
}

#[test]
fn hard72_stopped_corridor_map67_is_exact_against_hard71() {
    assert_focal_parity(67);
}

#[test]
fn hard72_stopped_corridor_map79_is_exact_against_hard71() {
    assert_focal_parity(79);
}

fn assert_focal_parity(arena_seed: u8) {
    let case = case(arena_seed, 113, 71, ReferenceScript::BombRetreat);
    let (control, expected) = capture(|| {
        run_v71_for_board(case, FULL_ROUND_CAP, BoardSize::FifteenByThirteen)
            .expect("Replay44 focal control")
    });
    let (candidate, actual) = capture(|| {
        run_v72_for_board(case, FULL_ROUND_CAP, BoardSize::FifteenByThirteen)
            .expect("Replay45 focal candidate")
    });
    assert_round(&control, 71);
    assert_round(&candidate, 72);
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

#[test]
#[ignore = "paired production Hard71 and Hard72 72-case native replay screen"]
fn hard72_stopped_corridor_paired_production_screen() {
    assert_eq!(for_each_case(compare_native_pair), 72);
}

pub(super) fn for_each_case(mut run: impl FnMut(EvaluationCase, BoardSize)) -> usize {
    let mut pairs = 0;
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
                run(
                    case(arena, root, seed, script),
                    BoardSize::FifteenByThirteen,
                );
                pairs += 1;
            }
        }
    }
    for board in [BoardSize::ThirteenByEleven, BoardSize::ElevenByNine] {
        for arena in [31, 53, 67] {
            for seed in [71, 91] {
                for script in [ReferenceScript::FixedIdle, ReferenceScript::BombRetreat] {
                    run(case(arena, 113, seed, script), board);
                    pairs += 1;
                }
            }
        }
    }
    pairs
}

fn compare_native_pair(case: EvaluationCase, board: BoardSize) {
    let (control, expected) = capture(|| {
        run_v71_for_board(case, FULL_ROUND_CAP, board)
            .unwrap_or_else(|error| panic!("released Hard71 {case:?} {board:?}: {error}"))
    });
    let (candidate, actual) = capture(|| {
        run_v72_for_board(case, FULL_ROUND_CAP, board)
            .unwrap_or_else(|error| panic!("Hard72 {case:?} {board:?}: {error}"))
    });
    assert_round(&control, 71);
    assert_round(&candidate, 72);
    emit_pair(
        "GRENADIERS_HARD72_STOPPED_CORRIDOR_PAIR",
        case,
        board,
        (&control, &expected),
        (&candidate, &actual),
    );
}

pub(super) fn emit_pair(
    name: &str,
    case: EvaluationCase,
    board: BoardSize,
    (control, expected): (&EpisodeEvidence, &[TimedOperation]),
    (candidate, actual): (&EpisodeEvidence, &[TimedOperation]),
) {
    assert_eq!(
        control.measurement.deterministic.round_result,
        candidate.measurement.deterministic.round_result,
        "winner changed for {case:?} {board:?}"
    );
    emit_comparison(name, case, board, (control, expected), (candidate, actual));
}

pub(super) fn emit_comparison(
    name: &str,
    case: EvaluationCase,
    board: BoardSize,
    (control, expected): (&EpisodeEvidence, &[TimedOperation]),
    (candidate, actual): (&EpisodeEvidence, &[TimedOperation]),
) {
    let common_prefix = expected
        .iter()
        .zip(actual)
        .take_while(|(old, new)| old == new)
        .count();
    let divergent_operation = expected.get(common_prefix).zip(actual.get(common_prefix));
    println!(
        "{name}={}",
        serde_json::json!({
            "board": format!("{board:?}"),
            "case": format!("{case:?}"),
            "control": control.measurement.deterministic,
            "candidate": candidate.measurement.deterministic,
            "commonOperationPrefix": common_prefix,
            "divergentOperation": divergent_operation.map(|(old, new)| format!("{old:?} -> {new:?}")),
            "orderedInputsExact": expected == actual,
            "finalSimulationExact": control.final_inspection.simulation == candidate.final_inspection.simulation,
            "finalReportsExact": control.final_inspection.reports == candidate.final_inspection.reports,
        })
    );
    if std::env::var_os("GRENADIERS_CPU_PARITY_TRACE").is_some() {
        println!(
            "GRENADIERS_CPU_PARITY_TRACE={}",
            serde_json::json!({
                "board": format!("{board:?}"),
                "arenaSeed": case.arena_seed,
                "simulationRootSeed": case.simulation_root_seed,
                "cpuSeedSet": case.cpu_seed_set,
                "script": format!("{:?}", case.script),
                "operations": format!("{actual:?}"),
                "simulation": format!("{:?}", candidate.final_inspection.simulation),
                "reports": format!("{:?}", candidate.final_inspection.reports),
            })
        );
    }
}

pub(super) fn case(
    arena_seed: u8,
    simulation_root_seed: u8,
    cpu_seed_set: u8,
    script: ReferenceScript,
) -> EvaluationCase {
    EvaluationCase {
        label: "hard72-stopped-corridor",
        difficulty: CpuDifficulty::Hard,
        arena_seed,
        simulation_root_seed,
        cpu_seed_set,
        script,
    }
}

pub(super) fn assert_round(evidence: &EpisodeEvidence, version: u16) {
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
