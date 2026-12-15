use grenadiers_core::room::{BoardSize, CpuProfile};

use super::{
    CpuDifficulty, EpisodeEvidence, EvaluationCase, MobNavigationPolicy, MobRewardPolicy,
    configuration_for_board, cpu_provenance, generation_seeds, run_with_recording, settings,
};
use crate::game::rooms::replay_v45;

pub(in super::super) fn run_v72(
    case: EvaluationCase,
    tick_cap: usize,
) -> Result<EpisodeEvidence, String> {
    run_v72_for_board(case, tick_cap, BoardSize::FifteenByThirteen)
}

pub(in super::super) fn run_v72_for_board(
    case: EvaluationCase,
    tick_cap: usize,
    board: BoardSize,
) -> Result<EpisodeEvidence, String> {
    let profile = match case.difficulty {
        CpuDifficulty::Hard => CpuProfile::HARD_V72,
        CpuDifficulty::Easy | CpuDifficulty::Standard => case.profile(),
    };
    let shadow = replay_v45::RecordingRosterRuntime::new_for_evaluation(
        configuration_for_board(case.difficulty, board),
        settings(),
        generation_seeds(case.arena_seed),
        [case.simulation_root_seed; 32],
        cpu_provenance(case),
    )
    .map_err(|error| format!("construct Replay45 evaluation fixture: {error:?}"))?;
    run_with_recording(
        case,
        profile,
        tick_cap,
        shadow,
        MobNavigationPolicy::SightEscapeV7,
        MobRewardPolicy::BasicUpgradeV1,
    )
}
