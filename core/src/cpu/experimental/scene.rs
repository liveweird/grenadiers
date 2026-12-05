use crate::cpu::{
    BombKnowledge, Observation, ObservedActor, ObservedBombTrigger, WorkBudget, WorkError,
};
use crate::game::{
    BlastKind, EnabledItems, EntityId, Position, PunchActivationPolicy, SpeedLevel,
    StormCloudConfig, Tick,
};

use super::history::History;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SceneError {
    Unsupported,
    UnconfirmedStop,
    WorkExhausted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TacticalActor {
    pub(crate) id: EntityId,
    pub(crate) seat: crate::game::SeatId,
    pub(crate) position: Position,
    pub(crate) speed: SpeedLevel,
    pub(crate) bomb_capacity: u16,
    pub(crate) bomb_range: u16,
    pub(crate) live_bomb_count: u16,
    pub(crate) heading: crate::game::Direction,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TacticalScene {
    pub(crate) tick: Tick,
    pub(crate) own: TacticalActor,
    pub(crate) rival: TacticalActor,
    pub(crate) residual: u16,
    pub(crate) origin_grace: Option<(EntityId, crate::game::CellId)>,
    pub(crate) rival_origin_grace: Option<super::rival_grace_history::RivalGraceCertificate>,
    pub(crate) observed_owned_bomb: bool,
    pub(crate) observed_bomb_overlap: bool,
}

impl TacticalScene {
    pub(crate) fn new(
        observation: &Observation,
        history: &History,
        work: &mut WorkBudget,
    ) -> Result<Self, SceneError> {
        let parts = observation.parts();
        if history.key().world != parts.world || history.key().cpu_seat != parts.recipient {
            return Err(SceneError::Unsupported);
        }
        charge(work, 1)?;
        let environment = observation.environment();
        if let Some(environment) = environment {
            charge(work, environment.actor_storm_slow_remaining_ticks().len())?;
        }
        if parts.rules.version != 10
            || parts.rules.punch_activation_policy != PunchActivationPolicy::ContactV2
            || parts.rules.tick_rate != 60
            || parts.rules.settings.bomb_fuse_ticks() != 180
            || parts.rules.settings.enabled_items() != EnabledItems::EMPTY
            || environment.is_none_or(|environment| {
                environment.storm_cloud_config() != StormCloudConfig::Disabled
                    || environment.storm_cloud().is_some()
                    || environment
                        .actor_storm_slow_remaining_ticks()
                        .iter()
                        .any(|remaining| *remaining != Some(0))
            })
            || observation.respawn_lairs().is_some()
            || observation.spike_pits().is_some()
            || !parts.oil.is_empty()
            || parts.actors.len() != 2
        {
            return Err(SceneError::Unsupported);
        }
        let BombKnowledge::Visible(bombs) = &parts.bombs else {
            return Err(SceneError::Unsupported);
        };
        let overlap_scans = parts
            .actors
            .len()
            .checked_mul(bombs.len())
            .ok_or(SceneError::WorkExhausted)?;
        charge(
            work,
            parts
                .actors
                .len()
                .saturating_add(bombs.len())
                .saturating_add(bombs.len())
                .saturating_add(bombs.len())
                .saturating_add(parts.pickups.len())
                .saturating_add(overlap_scans),
        )?;
        if parts.pickups.iter().any(|pickup| {
            !matches!(
                pickup.kind,
                crate::game::PickupKind::BombCapacity
                    | crate::game::PickupKind::BlastRange
                    | crate::game::PickupKind::MovementSpeed
            )
        }) {
            return Err(SceneError::Unsupported);
        }
        if bombs.iter().any(|bomb| {
            bomb.blast != BlastKind::Standard
                || !matches!(
                    bomb.trigger,
                    ObservedBombTrigger::Timed {
                        paused: false,
                        remaining_ticks: 1..
                    }
                )
        }) {
            return Err(SceneError::Unsupported);
        }
        let mut own = None;
        let mut rival = None;
        for actor in &parts.actors {
            let ObservedActor::Visible(actor) = actor else {
                return Err(SceneError::Unsupported);
            };
            if !actor.alive
                || actor.equipment.is_some()
                || actor.weapon.is_some()
                || !actor.effects.is_empty()
                || actor.voluntary_actions_frozen
                || actor.damage_grace_remaining_ticks != 0
            {
                return Err(SceneError::Unsupported);
            }
            let tactical = TacticalActor {
                id: actor.id,
                seat: actor.seat,
                position: actor.position,
                speed: actor.speed,
                bomb_capacity: actor.bomb_capacity,
                bomb_range: actor.bomb_range,
                live_bomb_count: actor.live_bomb_count,
                heading: actor.heading,
            };
            if actor.seat == parts.recipient {
                own = Some(tactical);
            } else {
                rival = Some(tactical);
            }
        }
        let own = own.ok_or(SceneError::Unsupported)?;
        let observed_owned_bomb = bombs.iter().any(|bomb| bomb.owner == own.id);
        let observed_bomb_overlap = bombs.iter().any(|bomb| {
            parts.actors.iter().any(|actor| match actor {
                ObservedActor::Visible(actor) => {
                    crate::game::geometry::position_overlaps_cell(actor.position, bomb.cell)
                }
                ObservedActor::Hidden { .. } => false,
            })
        });
        let residual = if let Some(continuation) = history.continuation() {
            continuation
                .residual_at(parts.tick, own.position, own.heading, own.speed)
                .ok_or(SceneError::UnconfirmedStop)?
        } else {
            history
                .exact_residual(parts.tick, own.position, own.heading, own.speed, work)
                .map_err(|error| match error {
                    super::history::ExactError::Unconfirmed => SceneError::UnconfirmedStop,
                    super::history::ExactError::WorkExhausted => SceneError::WorkExhausted,
                })?
        };
        Ok(Self {
            tick: parts.tick,
            own,
            rival: rival.ok_or(SceneError::Unsupported)?,
            residual,
            origin_grace: history.origin_grace(),
            rival_origin_grace: history
                .rival_origin_grace(parts.tick)
                .filter(|grace| bombs.iter().any(|bomb| grace.matches(bomb, parts.tick))),
            observed_owned_bomb,
            observed_bomb_overlap,
        })
    }
}

fn charge(work: &mut WorkBudget, count: usize) -> Result<(), SceneError> {
    let units = u32::try_from(count).map_err(|_| SceneError::WorkExhausted)?;
    work.try_take(units)
        .map_err(|WorkError::Exhausted| SceneError::WorkExhausted)
}
