use grenadiers_core::{
    game::{
        BlastKind, BombTrigger, EffectKind, EnabledItems, MobNavigationPolicy, MobRewardPolicy,
        PunchActivationPolicy, SpikePitLayoutPolicy, State, StormCloudConfig,
    },
    room::{BombCapacityDropMultiplier, LairConfig, RoomSettings, SpikePitConfig},
};

use super::intervention_capture::CapturedFork;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct SupportedScopeFacts {
    pub(super) actor_count: usize,
    pub(super) rules_version: u16,
    pub(super) tick_rate: u16,
    pub(super) fuse_ticks: u64,
    pub(super) flame_ticks: u64,
    pub(super) settings: Option<RoomSettings>,
    pub(super) clouds: StormCloudConfig,
    pub(super) lairs: LairConfig,
    pub(super) spike_pits: SpikePitConfig,
    navigation: MobNavigationPolicy,
    reward: MobRewardPolicy,
    punch: PunchActivationPolicy,
    spike_layout: SpikePitLayoutPolicy,
    pub(super) active_actor_mechanic: bool,
    pub(super) active_dynamic_hazard: bool,
    pub(super) active_bombs_supported: bool,
}

impl SupportedScopeFacts {
    pub(super) fn from_state(state: &State) -> Self {
        let rules = *state.rules();
        let active_bombs_supported = state.world().bombs().values().all(|bomb| {
            matches!(bomb.trigger(), BombTrigger::Timed { detonates_at }
                if detonates_at.0.checked_sub(bomb.placed_at().0) == Some(180))
                && bomb.blast() == BlastKind::Standard
                && bomb.motion().is_none()
                && !bomb.has_been_kicked()
                && !bomb.has_been_punched()
        });
        let effect_kinds = [
            EffectKind::Shield,
            EffectKind::Stopwatch,
            EffectKind::InvisibilityCloak,
            EffectKind::GoldenFlame,
            EffectKind::ShortFuse,
            EffectKind::Diarrhea,
            EffectKind::SlowFoot,
            EffectKind::ShortFlame,
            EffectKind::LongFuse,
            EffectKind::ReverseControls,
            EffectKind::InvisibleBombs,
        ];
        let active_actor_mechanic = state.actors().iter().any(|actor| {
            actor.inventory().equipment().is_some()
                || actor.inventory().weapon().is_some()
                || actor.storm_slow_active(state.tick())
                || effect_kinds
                    .iter()
                    .any(|kind| actor.effects().active(*kind, state.tick()))
        });
        Self {
            actor_count: state.actors().len(),
            rules_version: rules.version(),
            tick_rate: rules.tick_rate(),
            fuse_ticks: rules.bomb_fuse_ticks(),
            flame_ticks: rules.flame_ticks(),
            settings: rules.room_settings(),
            clouds: rules.storm_cloud_config(),
            lairs: rules.lair_config(),
            spike_pits: rules.spike_pit_config(),
            navigation: rules.mob_navigation_policy(),
            reward: rules.mob_reward_policy(),
            punch: rules.punch_activation_policy(),
            spike_layout: rules.spike_pit_layout_policy(),
            active_actor_mechanic,
            active_dynamic_hazard: state.storm_cloud().is_some()
                || !state.mobs().is_empty()
                || state.spike_pits().is_some()
                || !state.public_view().oil_barrels.is_empty(),
            active_bombs_supported,
        }
    }

    pub(super) fn validate(&self) -> Result<(), String> {
        let expected_settings = RoomSettings::DEFAULT
            .with_enabled_items(EnabledItems::EMPTY)
            .with_bomb_capacity_drop_multiplier(BombCapacityDropMultiplier::DEFAULT);
        if self.actor_count != 2
            || self.rules_version != 10
            || self.tick_rate != 60
            || self.fuse_ticks != 180
            || self.flame_ticks != 30
            || self.settings != Some(expected_settings)
            || self.clouds != StormCloudConfig::Disabled
            || self.lairs != LairConfig::Disabled
            || self.spike_pits != SpikePitConfig::Disabled
            || self.navigation != MobNavigationPolicy::SightEscapeV7
            || self.reward != MobRewardPolicy::BasicUpgradeV1
            || self.punch != PunchActivationPolicy::ContactV2
            || self.spike_layout != SpikePitLayoutPolicy::LairClearanceV2
            || self.active_actor_mechanic
            || self.active_dynamic_hazard
            || !self.active_bombs_supported
        {
            return Err("death intervention unsupported rules or active mechanics".to_owned());
        }
        Ok(())
    }
}

pub(super) fn validate_supported_state(state: &State) -> Result<(), String> {
    SupportedScopeFacts::from_state(state).validate()
}

pub(super) fn validate_fork_scope(fork: &CapturedFork) -> Result<(), String> {
    let checkpoint = fork
        .runtime
        .state_for_test()
        .ok_or_else(|| "death intervention checkpoint has no running state".to_owned())?;
    validate_supported_state(checkpoint)?;
    let sealed = &fork
        .expected
        .simulation
        .as_ref()
        .ok_or_else(|| "death intervention sealed state is absent".to_owned())?
        .state;
    validate_supported_state(sealed)
}
