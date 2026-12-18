use grenadiers_core::room::{BoardSize, CpuProfile, SpikeRoomConfiguration};

use super::{
    CpuDifficulty, EpisodeEvidence, EvaluationCase, MobNavigationPolicy, MobRewardPolicy,
    configuration_for_board, cpu_provenance_for, generation_seeds, run_with_recording, settings,
    solo_configuration_for_board,
};
use crate::game::rooms::replay_v48;

pub(in super::super) fn run_v75_for_board(
    case: EvaluationCase,
    tick_cap: usize,
    board: BoardSize,
) -> Result<EpisodeEvidence, String> {
    run_v75_with_configuration(
        case,
        tick_cap,
        configuration_for_board(case.difficulty, board),
    )
}

pub(in super::super) fn run_v75_solo_for_board(
    case: EvaluationCase,
    tick_cap: usize,
    board: BoardSize,
) -> Result<EpisodeEvidence, String> {
    run_v75_with_configuration(
        case,
        tick_cap,
        solo_configuration_for_board(case.difficulty, board),
    )
}

fn run_v75_with_configuration(
    case: EvaluationCase,
    tick_cap: usize,
    configuration: SpikeRoomConfiguration,
) -> Result<EpisodeEvidence, String> {
    let profile = match case.difficulty {
        CpuDifficulty::Hard => CpuProfile::HARD_V75,
        CpuDifficulty::Easy | CpuDifficulty::Standard => case.profile(),
    };
    let cpu_seats = configuration.base().base().cpu_seats().collect::<Vec<_>>();
    let shadow = replay_v48::RecordingRosterRuntime::new_for_evaluation(
        configuration,
        settings(),
        generation_seeds(case.arena_seed),
        [case.simulation_root_seed; 32],
        cpu_provenance_for(case, cpu_seats),
    )
    .map_err(|error| format!("construct Replay48 evaluation fixture: {error:?}"))?;
    run_with_recording(
        case,
        profile,
        tick_cap,
        shadow,
        MobNavigationPolicy::SightEscapeV7,
        MobRewardPolicy::BasicUpgradeV1,
    )
}
