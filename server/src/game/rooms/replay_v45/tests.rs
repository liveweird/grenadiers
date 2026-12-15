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
fn replay45_closes_one_turn_corridor_identity_without_reopening_replay44() {
    let settings = RoomSettings::DEFAULT
        .with_enabled_items(EnabledItems::ALL)
        .with_bomb_capacity_drop_multiplier(BombCapacityDropMultiplier::DEFAULT);
    let mut recording = RecordingRosterRuntime::new(
        configuration(),
        settings,
        RoundSeedSource::with_entropy(|bytes| {
            bytes.fill(45);
            Ok(())
        }),
        vec![(SeatId::Two, CpuDifficulty::Hard, [45; 32])],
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
        Some(grenadiers_core::room::CpuProfile::HARD_V72)
    );
    let expected = recording.runtime().replay_inspection();
    assert_eq!(expected.mob_navigation, MobNavigationPolicy::SightEscapeV7);
    assert_eq!(
        expected.mob_reward_policy,
        grenadiers_core::game::MobRewardPolicy::BasicUpgradeV1
    );
    let (_, journal) = recording.into_parts();
    assert_eq!(journal.header.format_version, 45);
    assert_eq!(journal.header.cpu_policy_version, 72);
    verify_exact(&journal, &expected).unwrap();

    let mut newer_format = journal.clone();
    newer_format.header.format_version = 46;
    assert_eq!(replay(&newer_format), Err(ReplayError::InvalidHeader));

    let mut newer_policy = journal.clone();
    newer_policy.header.cpu_policy_version = 73;
    newer_policy.body.header.cpu_policy_version = 73;
    assert_eq!(replay(&newer_policy), Err(ReplayError::InvalidHeader));

    let mut old_format = journal.clone();
    old_format.header.format_version = 44;
    assert_eq!(replay(&old_format), Err(ReplayError::InvalidHeader));

    let mut old_policy = journal.clone();
    old_policy.header.cpu_policy_version = 71;
    assert_eq!(replay(&old_policy), Err(ReplayError::InvalidHeader));

    let mut wrong_provenance = journal;
    wrong_provenance.header.cpus[0].policy_version = 71;
    wrong_provenance.body.header.cpus[0].policy_version = 71;
    assert_eq!(replay(&wrong_provenance), Err(ReplayError::InvalidHeader));
}
