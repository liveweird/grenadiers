use crate::game::{GenerationRecord, RulesConfig};
use crate::protocol::Counter;

use super::projection_validation::{valid_lairs, valid_players};
use super::{ActorView, GameState, ProjectionError, RoomPhase, RoomView, Seat, StormCloudView};

pub use crate::protocol::v18::ExpandedCapture;

pub struct BoundPublication {
    pub(crate) room: RoomView,
    pub(crate) capture: ExpandedCapture,
    physical_round: u64,
}

impl BoundPublication {
    pub(crate) const fn physical_round(&self) -> u64 {
        self.physical_round
    }

    pub(crate) const fn room(&self) -> &RoomView {
        &self.room
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecipientProjection {
    pub state: GameState,
    pub events: super::SnapshotEvents,
}

pub fn capture_expanded(
    state: &crate::game::State,
    reports: &[crate::game::StepReport],
) -> Result<ExpandedCapture, ProjectionError> {
    crate::protocol::v18::capture_expanded(state, reports)
}

pub fn bind_expanded(
    room: &RoomView,
    state_epoch: Counter,
    capture: &ExpandedCapture,
    generation: GenerationRecord,
) -> Result<BoundPublication, ProjectionError> {
    bind_expanded_with_punch_activation(
        room,
        state_epoch,
        capture,
        generation,
        crate::game::PunchActivationPolicy::ManualV1,
    )
}

pub(crate) fn bind_expanded_with_punch_activation(
    room: &RoomView,
    state_epoch: Counter,
    capture: &ExpandedCapture,
    generation: GenerationRecord,
    punch_activation: crate::game::PunchActivationPolicy,
) -> Result<BoundPublication, ProjectionError> {
    bind_expanded_with_expected_settings(
        room,
        state_epoch,
        capture,
        generation,
        crate::game::ArenaConstructionProfile::ReflectedV3V4,
        wire_domain_settings(room)?,
        punch_activation,
    )
}

pub(crate) fn bind_expanded_with_profile(
    room: &RoomView,
    state_epoch: Counter,
    capture: &ExpandedCapture,
    generation: GenerationRecord,
    construction: crate::game::ArenaConstructionProfile,
    punch_activation: crate::game::PunchActivationPolicy,
) -> Result<BoundPublication, ProjectionError> {
    bind_expanded_with_expected_settings(
        room,
        state_epoch,
        capture,
        generation,
        construction,
        wire_domain_settings(room)?,
        punch_activation,
    )
}

pub(crate) fn bind_expanded_with_expected_settings(
    room: &RoomView,
    state_epoch: Counter,
    capture: &ExpandedCapture,
    generation: GenerationRecord,
    construction: crate::game::ArenaConstructionProfile,
    expected_settings: crate::room::RoomSettings,
    punch_activation: crate::game::PunchActivationPolicy,
) -> Result<BoundPublication, ProjectionError> {
    bind_expanded_with_expected_policies(
        room,
        state_epoch,
        capture,
        generation,
        construction,
        expected_settings,
        ExpectedRulesPolicies {
            punch_activation,
            mob_reward: crate::game::MobRewardPolicy::Disabled,
        },
    )
}

pub(crate) struct ExpectedRulesPolicies {
    pub(crate) punch_activation: crate::game::PunchActivationPolicy,
    pub(crate) mob_reward: crate::game::MobRewardPolicy,
}

pub(crate) fn bind_expanded_with_expected_policies(
    room: &RoomView,
    state_epoch: Counter,
    capture: &ExpandedCapture,
    generation: GenerationRecord,
    construction: crate::game::ArenaConstructionProfile,
    expected_settings: crate::room::RoomSettings,
    policies: ExpectedRulesPolicies,
) -> Result<BoundPublication, ProjectionError> {
    super::room_validation::validate_room_view(room)?;
    let facts = &capture.base;
    let base = room.configuration.domain().base().base();
    let (width, height) = base.board().dimensions();
    let state_bound = match room.phase {
        RoomPhase::Running => {
            state_epoch == room.round_id
                && facts.world.physical_tick == room.tick
                && facts.world.result.is_none()
        }
        RoomPhase::Result { .. } => room.last_round.is_some_and(|last| {
            state_epoch == last.round_id
                && facts.world.physical_tick == last.ended_at
                && facts.world.result == Some(last.result)
        }),
        RoomPhase::MatchResult { ended_at, .. } if facts.world.result.is_some() => {
            room.last_round.is_some_and(|last| {
                state_epoch == last.round_id
                    && facts.world.physical_tick == last.ended_at
                    && facts.world.result == Some(last.result)
                    && last.ended_at <= ended_at
            })
        }
        RoomPhase::MatchResult { ended_at, .. } => {
            state_epoch == room.round_id
                && facts.world.physical_tick == ended_at
                && facts.world.result.is_none()
        }
        _ => false,
    };
    if facts.rules
        != expected_rules(
            room,
            expected_settings,
            facts.rules.mob_navigation_policy(),
            policies.mob_reward,
            policies.punch_activation,
            construction.spike_pit_layout_policy(),
        )?
        || facts.world.rules_version != 10
        || facts.world.actors.len() != base.controllers().len()
        || u16::from(facts.world.arena.width) != width
        || u16::from(facts.world.arena.height) != height
        || facts.world.enabled_items != room.settings.base.enabled_items()
        || facts.world.available_items != room.available_items
        || generation.version() != construction.generator_version(base.board())
        || !state_bound
        || !valid_lairs(room, capture)
        || !super::projection_validation::valid_spike_pits(room, capture)
        || !valid_players(&facts.world)
        || crate::protocol::v14::projection_validation::validate(
            &facts.world,
            &facts.reports,
            &facts.rules,
        )
        .is_err()
    {
        return Err(ProjectionError::InvalidExpandedBinding);
    }
    Ok(BoundPublication {
        room: room.clone(),
        capture: ExpandedCapture {
            base: facts.clone(),
            lairs: capture.lairs.clone(),
            mobs: capture.mobs.clone(),
            spike_pits: capture.spike_pits.clone(),
        },
        physical_round: state_epoch.get() as u64,
    })
}

pub fn project_recipient(
    publication: &BoundPublication,
    recipient: Seat,
) -> Result<RecipientProjection, ProjectionError> {
    let facts = &publication.capture.base;
    let projected = crate::protocol::v14::projection_recipient::project_facts(
        &facts.world,
        &facts.reports,
        recipient,
    )?;
    let actors = projected
        .state
        .actors
        .into_iter()
        .enumerate()
        .map(|(index, actor)| match actor {
            crate::protocol::v14::ActorView::Visible {
                id,
                seat,
                position,
                heading,
                speed_level,
                alive,
                bomb_capacity,
                bomb_range,
                live_bomb_count,
                inventory,
                effects,
                damage_grace_remaining_ticks,
                voluntary_actions_frozen,
                last_teleport_tick,
            } => ActorView::Visible {
                id,
                seat,
                position,
                heading,
                speed_level,
                alive,
                bomb_capacity,
                bomb_range,
                live_bomb_count,
                inventory,
                effects,
                damage_grace_remaining_ticks,
                voluntary_actions_frozen,
                last_teleport_tick,
                storm_slow_remaining_ticks: facts.world.actors[index].storm_slow_remaining_ticks,
            },
            crate::protocol::v14::ActorView::Hidden { id, seat, alive } => {
                ActorView::Hidden { id, seat, alive }
            }
        })
        .collect();
    let storm_cloud = facts.world.storm_cloud.map(|value| StormCloudView {
        position: value.position,
        direction: value.direction,
        leg_remaining_ticks: value.leg_remaining_ticks,
    });
    Ok(RecipientProjection {
        state: GameState {
            running_updates: projected.state.running_updates,
            remaining_ticks: projected.state.remaining_ticks,
            physical_tick: projected.state.physical_tick,
            arena: projected.state.arena,
            actors,
            bombs: projected.state.bombs,
            flames: projected.state.flames,
            oil_barrels: projected.state.oil_barrels,
            pickups: projected.state.pickups,
            storm_cloud,
            lairs: publication.capture.lairs.clone(),
            mobs: publication.capture.mobs.clone(),
            spike_pits: publication.capture.spike_pits.clone(),
        },
        events: projected.events,
    })
}

pub fn prepare_snapshots(
    publication: &BoundPublication,
) -> Result<Vec<(Seat, String)>, ProjectionError> {
    let count = publication.capture.base.world.actors.len();
    [Seat::One, Seat::Two, Seat::Three, Seat::Four]
        .into_iter()
        .take(count)
        .map(|recipient| {
            let projected = project_recipient(publication, recipient)?;
            let encoded = super::encode_server_message(&super::GameServerMessage::Snapshot {
                room: publication.room.clone(),
                state: projected.state,
                events: projected.events,
            })
            .map_err(|_| ProjectionError::EncodingFailed)?;
            Ok((recipient, encoded))
        })
        .collect()
}

fn expected_rules(
    room: &RoomView,
    settings: crate::room::RoomSettings,
    navigation: crate::game::MobNavigationPolicy,
    mob_rewards: crate::game::MobRewardPolicy,
    punch_activation: crate::game::PunchActivationPolicy,
    spike_pit_layout: crate::game::SpikePitLayoutPolicy,
) -> Result<RulesConfig, ProjectionError> {
    let (cloud, lairs, spike_pits) = room
        .settings
        .environment
        .domain()
        .map_err(|_| ProjectionError::InvalidExpandedBinding)?;
    // Navigation is a private, versioned AI identity. Both policies publish the
    // same checked physics/settings facts; no target or path enters this view.
    Ok(RulesConfig::environment_v10_with_mob_navigation(
        settings,
        cloud,
        lairs.config(),
        spike_pits.config(),
        navigation,
    )
    .with_mob_reward_policy(mob_rewards)
    .with_punch_activation_policy(punch_activation)
    .with_spike_pit_layout_policy(spike_pit_layout))
}

fn wire_domain_settings(room: &RoomView) -> Result<crate::room::RoomSettings, ProjectionError> {
    let settings = &room.settings.base;
    let speed = [
        crate::game::SpeedLevel::Base,
        crate::game::SpeedLevel::One,
        crate::game::SpeedLevel::Two,
        crate::game::SpeedLevel::Three,
        crate::game::SpeedLevel::Four,
    ]
    .get(settings.starting_speed_level() as usize)
    .copied()
    .ok_or(ProjectionError::InvalidExpandedBinding)?;
    Ok(crate::room::RoomSettings::new(
        speed,
        settings.turn_assist_units(),
        settings.wins_to_finish(),
        u64::from(settings.bomb_fuse_ticks()),
    )
    .map_err(|_| ProjectionError::InvalidExpandedBinding)?
    .with_enabled_items(
        crate::game::EnabledItems::from_bits(settings.enabled_items().mask().bits())
            .ok_or(ProjectionError::InvalidItems)?,
    ))
}
