use grenadiers_core::{
    game::{EnabledItems, MobNavigationPolicy, SeatId, StormCloudConfig},
    room::{
        BombCapacityDropMultiplier, CpuDifficulty, LairRoomConfiguration, RespawnLairTuning,
        RoomConfiguration, RoomSettings, SeatControl, SpikePitSettings, SpikePitTuning,
        SpikeRoomConfiguration,
    },
};

use super::*;
use crate::round_seed::RoundSeedSource;

fn configuration(difficulty: Option<CpuDifficulty>) -> SpikeRoomConfiguration {
    let controllers = if difficulty.is_some() {
        vec![SeatControl::Human, SeatControl::Cpu]
    } else {
        vec![SeatControl::Human, SeatControl::Human]
    };
    SpikeRoomConfiguration::new(
        LairRoomConfiguration::new(
            RoomConfiguration::new(
                &controllers,
                difficulty,
                grenadiers_core::room::BoardSize::FifteenByThirteen,
            )
            .unwrap(),
            StormCloudConfig::Single,
            RespawnLairTuning::DEFAULT.as_legacy(),
        ),
        SpikePitTuning::new(true, SpikePitSettings::new(36, 180).unwrap()),
    )
}

fn recorder(difficulty: Option<CpuDifficulty>) -> RecordingRosterRuntime {
    let cpus = difficulty
        .map(|difficulty| vec![(SeatId::Two, difficulty, [40; 32])])
        .unwrap_or_default();
    RecordingRosterRuntime::new(
        configuration(difficulty),
        RoomSettings::DEFAULT
            .with_enabled_items(EnabledItems::ALL)
            .with_bomb_capacity_drop_multiplier(BombCapacityDropMultiplier::DEFAULT),
        RoundSeedSource::with_entropy(|bytes| {
            bytes.fill(40);
            Ok(())
        }),
        cpus,
    )
    .unwrap()
}

fn start(recording: &mut RecordingRosterRuntime) {
    recording.admit(SeatId::One, false).unwrap();
    recording
        .human_action(
            SeatId::One,
            1,
            ReplayAction::Ready {
                ready: true,
                settings_revision: 1,
            },
        )
        .unwrap();
    for _ in 0..grenadiers_core::room::COUNTDOWN_TICKS + 3 {
        recording.settle([None; 4]).unwrap();
    }
}

#[test]
fn replay43_closes_sight_patrol_navigation_and_current_cpu_profiles() {
    for (difficulty, policy) in [
        (CpuDifficulty::Easy, 68),
        (CpuDifficulty::Standard, 62),
        (CpuDifficulty::Hard, 70),
    ] {
        let mut recording = recorder(Some(difficulty));
        start(&mut recording);
        let expected = recording.runtime().replay_inspection();
        assert_eq!(expected.mob_navigation, MobNavigationPolicy::SightEscapeV7);
        assert_eq!(
            expected.mob_reward_policy,
            grenadiers_core::game::MobRewardPolicy::BasicUpgradeV1
        );
        let (_, journal) = recording.into_parts();
        assert_eq!(journal.header.format_version, 43);
        assert_eq!(journal.header.mob_navigation_version, 7);
        assert_eq!(journal.header.mob_reward_version, 1);
        let mut wrong_rewards = journal.clone();
        wrong_rewards.header.mob_reward_version = 0;
        assert_eq!(replay(&wrong_rewards), Err(ReplayError::InvalidHeader));
        assert_eq!(journal.header.cpu_policy_version, policy);
        verify_exact(&journal, &expected).unwrap();

        let mut old_navigation = journal.clone();
        old_navigation.header.mob_navigation_version = 6;
        assert_eq!(replay(&old_navigation), Err(ReplayError::InvalidHeader));

        let mut old_format = journal.clone();
        old_format.header.format_version = 42;
        assert_eq!(replay(&old_format), Err(ReplayError::InvalidHeader));

        let mut replay44_format = journal.clone();
        replay44_format.header.format_version = 44;
        assert_eq!(replay(&replay44_format), Err(ReplayError::InvalidHeader));

        let mut hard71_policy = journal.clone();
        hard71_policy.header.cpu_policy_version = 71;
        assert_eq!(replay(&hard71_policy), Err(ReplayError::InvalidHeader));
    }
}

fn assert_sight_policy(recording: &RecordingRosterRuntime) {
    let inspection = recording.runtime().replay_inspection();
    assert_eq!(
        inspection.mob_navigation,
        MobNavigationPolicy::SightEscapeV7
    );
    assert_eq!(
        inspection.mob_reward_policy,
        grenadiers_core::game::MobRewardPolicy::BasicUpgradeV1
    );
    if let Some(simulation) = inspection.simulation {
        assert_eq!(
            simulation.state.rules().mob_reward_policy(),
            grenadiers_core::game::MobRewardPolicy::BasicUpgradeV1
        );
        assert_eq!(
            simulation.state.rules().mob_navigation_policy(),
            MobNavigationPolicy::SightEscapeV7
        );
    }
}

fn settle(recording: &mut RecordingRosterRuntime, ticks: u64) {
    for _ in 0..ticks {
        recording.settle([None; 4]).unwrap();
    }
}

#[test]
fn replay43_preserves_sight_navigation_through_settings_rounds_and_rematch() {
    let mut recording = recorder(None);
    recording.admit(SeatId::One, false).unwrap();
    recording
        .human_action(
            SeatId::One,
            1,
            ReplayAction::UpdateSpikeSettings {
                settings_revision: 1,
                settings: RoomSettings::DEFAULT
                    .with_enabled_items(EnabledItems::ALL)
                    .with_bomb_capacity_drop_multiplier(
                        BombCapacityDropMultiplier::new(10).unwrap(),
                    ),
                cloud: StormCloudConfig::Single,
                tuning: RespawnLairTuning::DEFAULT,
                spike_pits: SpikePitTuning::new(true, SpikePitSettings::new(36, 180).unwrap()),
            },
        )
        .unwrap();
    assert_sight_policy(&recording);
    recording.admit(SeatId::Two, false).unwrap();
    for seat in SeatId::DUEL {
        recording
            .human_action(
                seat,
                1,
                ReplayAction::Ready {
                    ready: true,
                    settings_revision: 2,
                },
            )
            .unwrap();
    }
    settle(&mut recording, grenadiers_core::room::COUNTDOWN_TICKS + 3);
    assert_sight_policy(&recording);
    recording
        .human_action(SeatId::One, 1, ReplayAction::Bomb(1))
        .unwrap();
    settle(
        &mut recording,
        180 + grenadiers_core::room::series::RESULT_HOLD_TICKS
            + grenadiers_core::room::COUNTDOWN_TICKS
            + 3,
    );
    let epoch = recording
        .runtime()
        .replay_inspection()
        .simulation
        .as_ref()
        .unwrap()
        .epoch;
    assert_eq!(
        epoch, 2,
        "the bomb must end the first round and naturally start another"
    );
    assert_sight_policy(&recording);
    recording
        .interrupt(grenadiers_core::room::InterruptReason::ServerStopped)
        .unwrap();
    settle(
        &mut recording,
        grenadiers_core::room::series::RESULT_HOLD_TICKS,
    );
    for seat in SeatId::DUEL {
        recording
            .human_action(seat, epoch, ReplayAction::Rematch(true))
            .unwrap();
    }
    for seat in SeatId::DUEL {
        recording
            .human_action(
                seat,
                epoch + 1,
                ReplayAction::Ready {
                    ready: true,
                    settings_revision: 2,
                },
            )
            .unwrap();
    }
    settle(&mut recording, grenadiers_core::room::COUNTDOWN_TICKS + 3);
    assert_sight_policy(&recording);
    let expected = recording.runtime().replay_inspection();
    assert_eq!(expected.simulation.as_ref().unwrap().epoch, epoch + 1);
    let (_, journal) = recording.into_parts();
    verify_exact(&journal, &expected).unwrap();
}

#[test]
fn replay42_evaluation_keeps_navigation6_with_mob_rewards() {
    let archived = super::super::replay_v42::RecordingRosterRuntime::new_for_evaluation(
        configuration(None),
        RoomSettings::DEFAULT
            .with_enabled_items(EnabledItems::ALL)
            .with_bomb_capacity_drop_multiplier(BombCapacityDropMultiplier::DEFAULT),
        RoundSeedSource::with_entropy(|bytes| {
            bytes.fill(42);
            Ok(())
        }),
        [113; 32],
        Vec::new(),
    )
    .unwrap();
    let expected = archived.runtime().replay_inspection();
    assert_eq!(expected.mob_navigation, MobNavigationPolicy::SightEscapeV6);
    assert_eq!(
        expected.mob_reward_policy,
        grenadiers_core::game::MobRewardPolicy::BasicUpgradeV1
    );
    let (_, journal) = archived.into_parts();
    super::super::replay_v42::verify_exact(&journal, &expected).unwrap();
}

#[test]
fn rewarded_running_resume_encodes_the_prepared_personal_admission() {
    let mut recording = recorder(None);
    recording.admit(SeatId::One, false).unwrap();
    recording.admit(SeatId::Two, false).unwrap();
    for seat in SeatId::DUEL {
        recording
            .human_action(
                seat,
                1,
                ReplayAction::Ready {
                    ready: true,
                    settings_revision: 1,
                },
            )
            .unwrap();
    }
    settle(&mut recording, grenadiers_core::room::COUNTDOWN_TICKS + 2);
    assert_sight_policy(&recording);
    let (mut runtime, _) = recording.into_parts();
    let prepared = runtime.prepare_resume(SeatId::One).unwrap();
    let encoded = prepared
        .encode(
            grenadiers_core::protocol::Counter::new(9).unwrap(),
            grenadiers_core::protocol::v14::ResumeToken::new("8".repeat(64)).unwrap(),
        )
        .unwrap();
    let frame: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    assert_eq!(frame["type"], "admitted");
    assert_eq!(frame["room"]["rulesVersion"], 10);
    assert!(frame["state"]["actors"].is_array());
    runtime.commit_admission(prepared);
    assert_eq!(
        runtime.replay_inspection().mob_reward_policy,
        grenadiers_core::game::MobRewardPolicy::BasicUpgradeV1
    );
}
