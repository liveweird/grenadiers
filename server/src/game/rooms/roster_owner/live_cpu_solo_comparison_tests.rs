use grenadiers_core::{
    cpu::survival::WORK_ALLOWANCE,
    game::{
        EnabledItems, SeatId, SpikePitPhase, StepEventKind, StormCloudConfig, Tick,
        geometry::position_overlaps_cell,
    },
    room::{BoardSize, CpuDifficulty, LairConfig, SpikePitConfig},
};
use serde_json::{Value, json};

use super::{
    super::roster_runtime::{EvaluationOperation, RosterAction},
    hard72_stopped_corridor_tests::{TimedOperation, capture},
    live_cpu_evaluation::{FULL_ROUND_CAP, run_v74_solo_for_board},
    live_cpu_evaluation_types::{EpisodeEvidence, EvaluationCase, ReferenceScript},
};

const PROFILES: [(CpuDifficulty, u16); 3] = [
    (CpuDifficulty::Easy, 68),
    (CpuDifficulty::Standard, 62),
    (CpuDifficulty::Hard, 74),
];

#[test]
fn live_solo_comparison_matched_opening() {
    compare(11, BoardSize::FifteenByThirteen, 120);
}

#[test]
#[ignore = "matched full native Solo rounds on the largest board"]
fn live_solo_comparison_full_fifteen_by_thirteen() {
    for seed in [11, 23] {
        compare(seed, BoardSize::FifteenByThirteen, FULL_ROUND_CAP);
    }
}

#[test]
#[ignore = "matched full native Solo rounds on the medium board"]
fn live_solo_comparison_full_thirteen_by_eleven() {
    for seed in [31, 67] {
        compare(seed, BoardSize::ThirteenByEleven, FULL_ROUND_CAP);
    }
}

#[test]
#[ignore = "matched full native Solo rounds on the smallest board"]
fn live_solo_comparison_full_eleven_by_nine() {
    for seed in [41, 53] {
        compare(seed, BoardSize::ElevenByNine, FULL_ROUND_CAP);
    }
}

fn compare(arena_seed: u8, board: BoardSize, tick_cap: usize) {
    let episodes = PROFILES.map(|(difficulty, profile)| {
        let case = EvaluationCase {
            label: "live-solo-matched-corner-retreat",
            difficulty,
            arena_seed,
            simulation_root_seed: 113,
            cpu_seed_set: 71,
            script: ReferenceScript::CornerRetreat,
        };
        let (evidence, operations) = capture(|| {
            run_v74_solo_for_board(case, tick_cap, board)
                .unwrap_or_else(|error| panic!("{case:?}, {board:?}: {error}"))
        });
        assert_episode(&evidence, profile, board, tick_cap);
        (evidence, operations)
    });
    let shared_until = episodes
        .iter()
        .map(|(evidence, _)| evidence.final_inspection.lifecycle.tick())
        .min()
        .unwrap();
    let (baseline, baseline_operations) = &episodes[0];
    let expected_inputs = human_prefix(baseline_operations, shared_until);
    assert!(
        expected_inputs
            .iter()
            .any(|(_, action)| matches!(action, RosterAction::Bomb(_)))
    );
    assert!(
        expected_inputs
            .iter()
            .any(|(_, action)| matches!(action, RosterAction::Movement(Some(_))))
    );
    for (evidence, operations) in &episodes[1..] {
        assert_eq!(evidence.initial_state, baseline.initial_state);
        assert_eq!(evidence.cpu_seeds, baseline.cpu_seeds);
        assert_eq!(human_prefix(operations, shared_until), expected_inputs);
    }
    let measurements = episodes.each_ref().map(|(evidence, operations)| {
        json!({
            "report": evidence.measurement.deterministic,
            "activeCpuSeedFingerprint": evidence.cpu_seeds[0][0],
            "humanInputs": human_prefix(operations, evidence.final_inspection.lifecycle.tick()).len(),
            "firstBombTicks": evidence.first_bomb_ticks[..2].iter().map(|tick| tick.map(|tick| tick.0)).collect::<Vec<_>>(),
            "terminalEvents": terminal_events(evidence),
        })
    });
    println!(
        "GRENADIERS_LIVE_SOLO_COMPARISON={}",
        json!({
            "board": board.dimensions(), "arenaSeed": arena_seed, "runningCap": tick_cap,
            "sharedAcceptedHumanInputs": expected_inputs.len(),
            "sharedUntilWorldTick": shared_until.0,
            "episodes": measurements,
        })
    );
}

fn assert_episode(evidence: &EpisodeEvidence, profile: u16, board: BoardSize, tick_cap: usize) {
    let report = &evidence.measurement.deterministic;
    let initial = &evidence.initial_state;
    assert_eq!(initial.actors().len(), 2);
    assert_eq!(initial.world().arena().board(), board);
    assert_eq!(initial.rules().enabled_items(), EnabledItems::ALL);
    assert_eq!(
        initial.rules().storm_cloud_config(),
        StormCloudConfig::Single
    );
    assert!(matches!(
        initial.rules().lair_config(),
        LairConfig::Enabled(_)
    ));
    assert!(matches!(
        initial.rules().spike_pit_config(),
        SpikePitConfig::Enabled(_)
    ));
    assert_eq!(report.profile_version, profile);
    assert_eq!(report.physical_round, 1);
    assert!(report.shadow_exact && report.replay_exact);
    assert_eq!(
        (
            report.queue.failed,
            report.queue.dropped,
            report.queue.outstanding
        ),
        (0, 0, 0)
    );
    assert!(report.queue.max_work <= WORK_ALLOWANCE);
    assert!(evidence.first_bomb_ticks[0].is_some());
    assert_eq!(
        evidence.first_bomb_ticks[1].is_some(),
        report.events.bomb_placed[1] > 0
    );
    if tick_cap == FULL_ROUND_CAP {
        assert!(report.terminal && !report.censored, "{report:?}");
        assert!(report.queue.dequeued > 0 && report.queue.delivered > 0);
        assert!(report.accepted_cpu_actions.movement[0] > 0);
        assert!(
            evidence
                .terminal_step
                .as_ref()
                .unwrap()
                .events
                .iter()
                .any(|event| matches!(event.kind, StepEventKind::RoundEnded(_)))
        );
    }
    assert_eq!(report.accepted_cpu_actions.movement[1..], [0, 0]);
    assert_eq!(report.accepted_cpu_actions.bombs[1..], [0, 0]);
}

fn human_prefix(operations: &[TimedOperation], before: Tick) -> Vec<(Tick, RosterAction)> {
    operations
        .iter()
        .filter_map(|&(tick, operation)| match operation {
            EvaluationOperation::HumanAction {
                seat: SeatId::One,
                action,
                ..
            } if tick < before => Some((tick, action)),
            _ => None,
        })
        .collect()
}

fn terminal_events(evidence: &EpisodeEvidence) -> Value {
    let Some(report) = &evidence.terminal_step else {
        return Value::Null;
    };
    let state = &evidence.final_inspection.simulation.as_ref().unwrap().state;
    let cpu_position = state.actors()[SeatId::Two.index()].position();
    let nearest_mob_distance = state
        .mobs()
        .iter()
        .map(|mob| {
            cpu_position
                .x
                .abs_diff(mob.position.x)
                .max(cpu_position.y.abs_diff(mob.position.y))
        })
        .min();
    json!({
        "worldTick": report.tick.0,
        "cpuActiveFlameOverlap": state.world().hazards().iter().any(|(&cell, &expires)| {
            expires > report.tick && position_overlaps_cell(cpu_position, cell)
        }),
        "cpuRaisedSpikeOverlap": state.spike_pits().into_iter().flatten().any(|pit| {
            pit.phase == SpikePitPhase::Raised && position_overlaps_cell(cpu_position, pit.cell)
        }),
        "cpuNearestMobAxisDistance": nearest_mob_distance,
        "eliminatedSeats": report.events.iter().filter_map(|event| match event.kind {
            StepEventKind::ActorEliminated { seat, .. } => Some(format!("{seat:?}")),
            _ => None,
        }).collect::<Vec<_>>(),
        "sameTickDetonationOwners": report.events.iter().filter_map(|event| match &event.kind {
            StepEventKind::BombDetonated(bomb) => Some(bomb.owner.0),
            _ => None,
        }).collect::<Vec<_>>(),
    })
}
