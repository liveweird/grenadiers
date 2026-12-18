use grenadiers_core::{
    cpu::{
        BombKnowledge, MovementIntent, ObservedActor, WorkBudget,
        forecast::{ForecastLimits, TickWindow, forecast},
        routing::{PulseRequest, RouteMode, certify_lair_pulse},
        survival::{
            MAX_PLAN_AGE_TICKS, TeleporterRecoveryChoice, WORK_ALLOWANCE,
            plan_hard_junction_sightline_v74_with_origin, select_teleporter_recovery_v50,
        },
    },
    game::{CellId, Direction, EntityId, SeatId, Terrain, Tick},
    room::{BoardSize, CpuDifficulty, CpuPolicy},
};
use serde_json::json;

use super::{
    super::roster_runtime::EvaluationOperation,
    hard72_stopped_corridor_tests::{TimedOperation, capture},
    live_cpu_evaluation::{FULL_ROUND_CAP, run_v74_solo_for_board},
    live_cpu_evaluation_types::{EpisodeEvidence, EvaluationCase, ReferenceScript},
    live_cpu_solo_pursuit_capture::{self, PursuitCapture},
};

const ARENA: u8 = 23;
const BOARD: BoardSize = BoardSize::FifteenByThirteen;

#[test]
#[ignore = "native Map 23 pursuit and worker decision trace"]
fn live_solo_map23_matched_pursuit_trace() {
    let episodes = [
        (CpuDifficulty::Hard, 74, 748),
        (CpuDifficulty::Standard, 62, 3503),
    ]
    .map(|(difficulty, version, updates)| {
        let run = || {
            run_v74_solo_for_board(case(difficulty), FULL_ROUND_CAP, BOARD)
                .unwrap_or_else(|error| panic!("{difficulty:?}: {error}"))
        };
        let (control, baseline) = capture(run);
        let ((actual, inputs), observed) = live_cpu_solo_pursuit_capture::capture(|| capture(run));
        assert_ordinary(&actual, version, updates);
        assert_eq!(baseline, inputs);
        assert_eq!(control.initial_state, actual.initial_state);
        assert_eq!(control.final_inspection, actual.final_inspection);
        assert_eq!(
            control.measurement.deterministic,
            actual.measurement.deterministic
        );
        if difficulty == CpuDifficulty::Hard {
            diagnose_reversals(&observed);
        }
        let actions = inputs
            .iter()
            .filter_map(|(tick, action)| match action {
                EvaluationOperation::CpuAction {
                    seat: SeatId::Two,
                    action,
                    ..
                } => Some(json!({"drainedAt":tick.0,"action":format!("{action:?}")})),
                _ => None,
            })
            .collect::<Vec<_>>();
        println!(
            "GRENADIERS_LIVE_SOLO_MAP23_PURSUIT={}",
            json!({
                "difficulty":format!("{difficulty:?}"),
                "report":actual.measurement.deterministic,
                "board":observed.board,"actions":actions,"steps":observed.steps,"jobs":observed.jobs,
            })
        );
        (actual, inputs)
    });
    let (hard, hard_inputs) = &episodes[0];
    let (standard, standard_inputs) = &episodes[1];
    let cutoff = hard.final_inspection.lifecycle.tick();
    assert_eq!(cutoff, Tick(928));
    assert_eq!(hard.initial_state, standard.initial_state);
    assert_eq!(hard.cpu_seeds, standard.cpu_seeds);
    assert!(human_prefix(hard_inputs, cutoff).eq(human_prefix(standard_inputs, cutoff)));
}

fn diagnose_reversals(observed: &PursuitCapture) {
    for tick in [837, 858, 879, 900] {
        let (basis, job) = observed
            .bases
            .iter()
            .zip(&observed.jobs)
            .find(|(basis, _)| basis.observation.parts().tick == Tick(tick))
            .expect("captured reversal basis");
        assert_eq!(basis.policy, CpuPolicy::UtilityV74);
        assert!(basis.escape_origin.is_none());
        let actor = basis
            .observation
            .parts()
            .actors
            .iter()
            .find_map(|actor| match actor {
                ObservedActor::Visible(actor) if actor.seat == SeatId::Two => Some(actor),
                _ => None,
            })
            .expect("visible CPU actor");
        let pursuer = basis
            .observation
            .respawn_lairs()
            .unwrap()
            .mobs()
            .iter()
            .find(|mob| mob.id == EntityId(7))
            .expect("visible pursuing mob");
        assert_eq!(actor.heading, Direction::South);
        assert_eq!(pursuer.heading, Direction::South);
        assert!(!pursuer.frozen);
        assert_eq!(actor.position.x, pursuer.position.x);
        let separation = actor.position.y - pursuer.position.y;
        assert!(separation > 0);
        let parts = basis.observation.parts();
        let actor_cell = actor.position.cell().unwrap();
        let pursuer_cell = pursuer.position.cell().unwrap();
        let BombKnowledge::Visible(bombs) = &parts.bombs else {
            panic!("expected visible bombs at reversal {tick}");
        };
        for row in pursuer_cell.row..=actor_cell.row {
            let cell = CellId::new(actor_cell.column, row);
            assert_eq!(
                parts.arena.terrain[parts.arena.index(cell).unwrap()],
                Terrain::Floor
            );
            assert!(!parts.arena.blocks.contains(&cell));
            assert!(!parts.oil.iter().any(|oil| oil.cell == cell));
            assert!(!bombs.iter().any(|bomb| bomb.cell == cell));
        }
        let mut rng = basis.rng_before.clone();
        let mut work = WorkBudget::new(WORK_ALLOWANCE);
        let planned = plan_hard_junction_sightline_v74_with_origin(
            &basis.observation,
            &basis.memory,
            &basis.hazard_memory,
            basis.settled_stop_tick,
            basis.escape_origin.as_ref(),
            &mut rng,
            &mut work,
        )
        .expect("ordinary Hard74 plan");
        let TeleporterRecoveryChoice::Ordinary(planned) = select_teleporter_recovery_v50(
            &basis.observation,
            &basis.hazard_memory,
            basis.settled_stop_tick,
            &basis.memory,
            basis.escape_origin.as_ref(),
            planned,
            &mut work,
        ) else {
            panic!("expected ordinary reversal at {tick}");
        };
        assert_eq!(job["plan"], format!("{:?}", Some(&planned.survival)));
        assert_eq!(job["work"], work.spent());
        assert_eq!(job["rng"]["after"], rng.draws());
        assert_eq!(
            planned.survival.control.intent.movement,
            MovementIntent::Direction(Direction::North)
        );
        assert_eq!(planned.survival.control.hold_ticks, 1);
        assert!(planned.contact.is_some());
        let mut trial = WorkBudget::new(work.remaining().min(16_384));
        let end = tick + MAX_PLAN_AGE_TICKS + 2;
        let request = PulseRequest {
            movement: MovementIntent::Direction(Direction::South),
            hold_ticks: 12,
            start_window: TickWindow {
                start: Tick(tick + 1),
                end: Tick(end),
            },
            stopped_safe_until: Tick(end + 12 + 9),
            mode: RouteMode::CertifiedOnly,
            settled_stop_tick: basis.settled_stop_tick,
        };
        let hazards = forecast(
            &basis.observation,
            &basis.hazard_memory,
            None,
            ForecastLimits::default(),
            &mut trial,
        )
        .expect("paid alternative forecast");
        let (lease, _) = certify_lair_pulse(&basis.observation, &hazards, request, &mut trial)
            .expect("certified twelve-update alternative away from the pursuer");
        assert_eq!(lease.hold_ticks(), request.hold_ticks);
        assert!(lease.pose_after(request.hold_ticks).min().y - pursuer.position.y > separation);
        println!(
            "GRENADIERS_LIVE_SOLO_MAP23_REVERSAL={}",
            json!({
                "basis_tick": tick, "ordinary_work": work.spent(), "alternative_work": trial.spent(),
                "remaining_work": work.remaining(), "request": format!("{request:?}"),
                "pulse_contact_proof": format!("Certified {:?}", lease.pose_after(request.hold_ticks)),
            })
        );
    }
}

fn case(difficulty: CpuDifficulty) -> EvaluationCase {
    EvaluationCase {
        label: "live-solo-map23-pursuit",
        difficulty,
        arena_seed: ARENA,
        simulation_root_seed: 113,
        cpu_seed_set: 71,
        script: ReferenceScript::CornerRetreat,
    }
}

fn assert_ordinary(evidence: &EpisodeEvidence, version: u16, updates: u64) {
    let report = &evidence.measurement.deterministic;
    assert_eq!(report.profile_version, version);
    assert_eq!(report.running_updates, updates);
    assert_eq!(report.round_result.as_deref(), Some("Winner(One)"));
    assert!(report.shadow_exact && report.replay_exact && report.terminal && !report.censored);
    assert_eq!(
        (
            report.queue.failed,
            report.queue.dropped,
            report.queue.outstanding
        ),
        (0, 0, 0)
    );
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
