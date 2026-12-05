use std::sync::Arc;

use grenadiers_core::{
    game::{MobNavigationPolicy, SimulationSeed, StormCloudConfig},
    room::{
        RespawnLairSettings, RespawnLairTuning, RoomSettings, SpikePitSettings, SpikePitTuning,
    },
};

use crate::{
    game::rooms::roster_runtime::{RosterIdentity, RosterRuntime, SpikeRuntimeEnvironment},
    round_seed::RoundSeedSource,
};

pub(super) fn runtime(
    identity: RosterIdentity,
    settings: RoomSettings,
    lairs: bool,
    current_protocol: bool,
) -> RosterRuntime {
    let seeds = || {
        RoundSeedSource::with_entropy(|bytes| {
            bytes.fill(47);
            Ok(())
        })
    };
    let simulation = || Arc::new(|_| Ok(SimulationSeed::new([47; 32])));
    let environment = SpikeRuntimeEnvironment {
        cloud: StormCloudConfig::Disabled,
        lairs: RespawnLairTuning::new(lairs, RespawnLairSettings::DEFAULT),
        spike_pits: SpikePitTuning::new(false, SpikePitSettings::DEFAULT),
        navigation: if current_protocol {
            MobNavigationPolicy::SightEscapeV7
        } else {
            MobNavigationPolicy::TimedEscapeV3
        },
    };
    if current_protocol {
        RosterRuntime::new_spike_v21_opportunity_with_navigation(
            identity,
            settings,
            environment,
            seeds(),
            simulation(),
        )
    } else {
        RosterRuntime::new_spike_v19_with_navigation(
            identity,
            settings,
            environment.cloud,
            environment.lairs,
            environment.spike_pits,
            seeds(),
            simulation(),
            environment.navigation,
        )
    }
    .unwrap()
}
