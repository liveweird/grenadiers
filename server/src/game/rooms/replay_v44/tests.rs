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

fn configuration() -> SpikeRoomConfiguration {
    SpikeRoomConfiguration::new(
        LairRoomConfiguration::new(
            RoomConfiguration::new(
                &[SeatControl::Human, SeatControl::Cpu],
                Some(CpuDifficulty::Hard),
                grenadiers_core::room::BoardSize::FifteenByThirteen,
            )
            .unwrap(),
            StormCloudConfig::Single,
            RespawnLairTuning::DEFAULT.as_legacy(),
        ),
        SpikePitTuning::new(true, SpikePitSettings::new(36, 180).unwrap()),
    )
}

#[test]
fn replay44_closes_mob_graph_identity_without_reopening_replay43() {
    let settings = RoomSettings::DEFAULT
        .with_enabled_items(EnabledItems::ALL)
        .with_bomb_capacity_drop_multiplier(BombCapacityDropMultiplier::DEFAULT);
    let mut recording = RecordingRosterRuntime::new(
        configuration(),
        settings,
        RoundSeedSource::with_entropy(|bytes| {
            bytes.fill(44);
            Ok(())
        }),
        vec![(SeatId::Two, CpuDifficulty::Hard, [44; 32])],
    )
    .unwrap();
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
    assert_eq!(
        recording.runtime().hard_cpu_profile(),
        Some(grenadiers_core::room::CpuProfile::HARD_V71)
    );
    let expected = recording.runtime().replay_inspection();
    assert_eq!(expected.mob_navigation, MobNavigationPolicy::SightEscapeV7);
    assert_eq!(
        expected.mob_reward_policy,
        grenadiers_core::game::MobRewardPolicy::BasicUpgradeV1
    );
    let (_, journal) = recording.into_parts();
    assert_eq!(journal.header.format_version, 44);
    assert_eq!(journal.header.cpu_policy_version, 71);
    verify_exact(&journal, &expected).unwrap();

    let mut old_format = journal.clone();
    old_format.header.format_version = 43;
    assert_eq!(replay(&old_format), Err(ReplayError::InvalidHeader));

    let mut old_policy = journal;
    old_policy.header.cpu_policy_version = 70;
    assert_eq!(replay(&old_policy), Err(ReplayError::InvalidHeader));
}
