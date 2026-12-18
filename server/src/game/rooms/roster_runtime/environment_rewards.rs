use std::sync::Arc;

use super::{
    SpikeRuntimeEnvironment,
    error::RosterRuntimeError,
    runtime::{RosterRuntime, SimulationSeedDerivation},
    types::RosterIdentity,
};
use crate::round_seed::RoundSeedSource;
use grenadiers_core::room::RoomSettings;

impl RosterRuntime {
    pub(in crate::game::rooms) fn new_spike_v21_rewards_with_navigation(
        identity: RosterIdentity,
        settings: RoomSettings,
        environment: SpikeRuntimeEnvironment,
        seeds: RoundSeedSource,
        simulation_seed: Arc<SimulationSeedDerivation>,
    ) -> Result<Self, RosterRuntimeError> {
        let mut runtime = Self::new_spike_v21_opportunity_with_navigation(
            identity,
            settings,
            environment,
            seeds,
            simulation_seed,
        )?;
        runtime.mob_reward_policy = grenadiers_core::game::MobRewardPolicy::BasicUpgradeV1;
        Ok(runtime)
    }

    pub(in crate::game::rooms) fn new_spike_v21_mob_graph_with_navigation(
        identity: RosterIdentity,
        settings: RoomSettings,
        environment: SpikeRuntimeEnvironment,
        seeds: RoundSeedSource,
        simulation_seed: Arc<SimulationSeedDerivation>,
    ) -> Result<Self, RosterRuntimeError> {
        let mut runtime = Self::new_spike_v21_rewards_with_navigation(
            identity,
            settings,
            environment,
            seeds,
            simulation_seed,
        )?;
        runtime.cpu_family = super::cpu_family::CpuPolicyFamily::MobGraphHardV71;
        Ok(runtime)
    }

    pub(in crate::game::rooms) fn new_spike_v21_one_turn_corridor_with_navigation(
        identity: RosterIdentity,
        settings: RoomSettings,
        environment: SpikeRuntimeEnvironment,
        seeds: RoundSeedSource,
        simulation_seed: Arc<SimulationSeedDerivation>,
    ) -> Result<Self, RosterRuntimeError> {
        let mut runtime = Self::new_spike_v21_mob_graph_with_navigation(
            identity,
            settings,
            environment,
            seeds,
            simulation_seed,
        )?;
        runtime.cpu_family = super::cpu_family::CpuPolicyFamily::OneTurnCorridorHardV72;
        Ok(runtime)
    }

    pub(in crate::game::rooms) fn new_spike_v21_retained_pursuit_with_navigation(
        identity: RosterIdentity,
        settings: RoomSettings,
        environment: SpikeRuntimeEnvironment,
        seeds: RoundSeedSource,
        simulation_seed: Arc<SimulationSeedDerivation>,
    ) -> Result<Self, RosterRuntimeError> {
        let mut runtime = Self::new_spike_v21_one_turn_corridor_with_navigation(
            identity,
            settings,
            environment,
            seeds,
            simulation_seed,
        )?;
        runtime.cpu_family = super::cpu_family::CpuPolicyFamily::RetainedPursuitHardV73;
        Ok(runtime)
    }

    pub(in crate::game::rooms) fn new_spike_v21_junction_sightline_with_navigation(
        identity: RosterIdentity,
        settings: RoomSettings,
        environment: SpikeRuntimeEnvironment,
        seeds: RoundSeedSource,
        simulation_seed: Arc<SimulationSeedDerivation>,
    ) -> Result<Self, RosterRuntimeError> {
        let mut runtime = Self::new_spike_v21_retained_pursuit_with_navigation(
            identity,
            settings,
            environment,
            seeds,
            simulation_seed,
        )?;
        runtime.cpu_family = super::cpu_family::CpuPolicyFamily::JunctionSightlineHardV74;
        Ok(runtime)
    }

    pub(in crate::game::rooms) fn new_spike_v21_prebirth_farm_with_navigation(
        identity: RosterIdentity,
        settings: RoomSettings,
        environment: SpikeRuntimeEnvironment,
        seeds: RoundSeedSource,
        simulation_seed: Arc<SimulationSeedDerivation>,
    ) -> Result<Self, RosterRuntimeError> {
        let mut runtime = Self::new_spike_v21_junction_sightline_with_navigation(
            identity,
            settings,
            environment,
            seeds,
            simulation_seed,
        )?;
        runtime.cpu_family = super::cpu_family::CpuPolicyFamily::PrebirthFarmHardV75;
        Ok(runtime)
    }
}
