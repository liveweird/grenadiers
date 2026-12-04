use grenadiers_core::{
    cpu::{BombKnowledge, Observation, ObservedActor, ObservedBombTrigger, VisibleActor},
    game::{BlastKind, Direction, EnabledItems, PickupKind, SpeedLevel, StormCloudConfig, Terrain},
};

pub(super) const FEATURE_COUNT: usize = 1_576;
pub(super) const SPEED_MAX_UNITS_PER_SECOND: u16 = 5_120;
pub(super) const BOMB_CAPACITY_MAX: u16 = 8;
pub(super) const BOMB_RANGE_MAX: u16 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EncodeError {
    UnsupportedBoard,
    HiddenActor,
    BombsUnavailable,
    UnsupportedBomb,
    UnsupportedPickup,
    UnsupportedActor,
    UnsupportedOverlay,
    InvalidActorShape,
}

pub(super) fn encode(observation: &Observation) -> Result<Vec<f32>, EncodeError> {
    let parts = observation.parts();
    let arena = &parts.arena;
    if arena.width != 15 || arena.height != 13 || arena.terrain.len() != 195 {
        return Err(EncodeError::UnsupportedBoard);
    }
    validate_overlays(observation)?;
    let (own, rival) = actors(observation)?;
    let cells = arena.cell_count();
    let mut features = vec![0.0; FEATURE_COUNT];

    for (index, terrain) in arena.terrain.iter().enumerate() {
        features[index] = if *terrain == Terrain::Wall { 1.0 } else { 0.0 };
    }
    for block in &arena.blocks {
        features[cells + arena.index(*block).ok_or(EncodeError::UnsupportedBoard)?] = 1.0;
    }
    let BombKnowledge::Visible(bombs) = &parts.bombs else {
        return Err(EncodeError::BombsUnavailable);
    };
    for bomb in bombs {
        let ObservedBombTrigger::Timed {
            remaining_ticks,
            paused: false,
        } = bomb.trigger
        else {
            return Err(EncodeError::UnsupportedBomb);
        };
        if bomb.blast != BlastKind::Standard {
            return Err(EncodeError::UnsupportedBomb);
        }
        let remaining = clamp01(f32::from(remaining_ticks) / 180.0);
        features[2 * cells
            + arena
                .index(bomb.cell)
                .ok_or(EncodeError::UnsupportedBoard)?] = 0.01 + 0.99 * remaining;
    }
    for flame in &parts.flames {
        features[3 * cells
            + arena
                .index(flame.cell)
                .ok_or(EncodeError::UnsupportedBoard)?] =
            clamp01(f32::from(flame.remaining_ticks) / 30.0);
    }
    for pickup in &parts.pickups {
        let value = match pickup.kind {
            PickupKind::BombCapacity => 1.0 / 3.0,
            PickupKind::BlastRange => 2.0 / 3.0,
            PickupKind::MovementSpeed => 1.0,
            _ => return Err(EncodeError::UnsupportedPickup),
        };
        features[4 * cells
            + arena
                .index(pickup.cell)
                .ok_or(EncodeError::UnsupportedBoard)?] = value;
    }
    actor_plane(&mut features, 5 * cells, arena, own)?;
    actor_plane(&mut features, 6 * cells, arena, rival)?;
    let remaining = clamp01(f32::from(parts.rules.remaining_ticks) / 10_800.0);
    features[7 * cells..8 * cells].fill(remaining);
    append_actor_scalars(&mut features, own, rival, arena.width, arena.height);
    debug_assert_eq!(features.len(), FEATURE_COUNT);
    Ok(features)
}

fn validate_overlays(observation: &Observation) -> Result<(), EncodeError> {
    let parts = observation.parts();
    let Some(environment) = observation.environment() else {
        return Err(EncodeError::UnsupportedOverlay);
    };
    if parts.rules.version != 10
        || parts.rules.settings.enabled_items() != EnabledItems::EMPTY
        || environment.storm_cloud_config() != StormCloudConfig::Disabled
        || environment.storm_cloud().is_some()
        || environment
            .actor_storm_slow_remaining_ticks()
            .iter()
            .flatten()
            .any(|remaining| *remaining != 0)
        || observation.lairs().is_some()
        || observation.respawn_lairs().is_some()
        || observation.spike_pits().is_some()
        || !parts.oil.is_empty()
    {
        return Err(EncodeError::UnsupportedOverlay);
    }
    Ok(())
}

fn actors(observation: &Observation) -> Result<(&VisibleActor, &VisibleActor), EncodeError> {
    let parts = observation.parts();
    if parts.actors.len() != 2 {
        return Err(EncodeError::InvalidActorShape);
    }
    let mut own = None;
    let mut rival = None;
    for actor in &parts.actors {
        let ObservedActor::Visible(actor) = actor else {
            return Err(EncodeError::HiddenActor);
        };
        if actor.equipment.is_some()
            || actor.weapon.is_some()
            || !actor.effects.is_empty()
            || actor.voluntary_actions_frozen
            || actor.last_teleport_tick.is_some()
        {
            return Err(EncodeError::UnsupportedActor);
        }
        if actor.seat == parts.recipient {
            own = Some(actor);
        } else {
            rival = Some(actor);
        }
    }
    match (own, rival) {
        (Some(own), Some(rival)) => Ok((own, rival)),
        _ => Err(EncodeError::InvalidActorShape),
    }
}

fn actor_plane(
    features: &mut [f32],
    offset: usize,
    arena: &grenadiers_core::cpu::ObservedArena,
    actor: &VisibleActor,
) -> Result<(), EncodeError> {
    if actor.alive {
        let cell = actor.position.cell().ok_or(EncodeError::UnsupportedActor)?;
        features[offset + arena.index(cell).ok_or(EncodeError::UnsupportedActor)?] = 1.0;
    }
    Ok(())
}

fn append_actor_scalars(
    features: &mut [f32],
    own: &VisibleActor,
    rival: &VisibleActor,
    width: u16,
    height: u16,
) {
    let start = 8 * 195;
    let position = |value: i32, cells: u16| clamp01(value as f32 / (f32::from(cells) * 1_024.0));
    let (own_dx, own_dy) = heading(own.heading);
    let (rival_dx, rival_dy) = heading(rival.heading);
    let values = [
        position(own.position.x, width),
        position(own.position.y, height),
        position(rival.position.x, width),
        position(rival.position.y, height),
        own_dx,
        own_dy,
        rival_dx,
        rival_dy,
        speed(own.speed),
        speed(rival.speed),
        clamp01(f32::from(own.bomb_capacity) / f32::from(BOMB_CAPACITY_MAX)),
        clamp01(f32::from(rival.bomb_capacity) / f32::from(BOMB_CAPACITY_MAX)),
        clamp01(f32::from(own.bomb_range) / f32::from(BOMB_RANGE_MAX)),
        clamp01(f32::from(rival.bomb_range) / f32::from(BOMB_RANGE_MAX)),
        clamp01(f32::from(own.live_bomb_count) / f32::from(BOMB_CAPACITY_MAX)),
        clamp01(f32::from(rival.live_bomb_count) / f32::from(BOMB_CAPACITY_MAX)),
    ];
    features[start..].copy_from_slice(&values);
}

const fn heading(direction: Direction) -> (f32, f32) {
    match direction {
        Direction::North => (0.0, -1.0),
        Direction::East => (1.0, 0.0),
        Direction::South => (0.0, 1.0),
        Direction::West => (-1.0, 0.0),
    }
}

fn speed(level: SpeedLevel) -> f32 {
    f32::from(level.units_per_second()) / f32::from(SPEED_MAX_UNITS_PER_SECOND)
}

fn clamp01(value: f32) -> f32 {
    value.clamp(0.0, 1.0)
}

#[cfg(test)]
#[path = "cpu_challenger_encoder_tests.rs"]
mod tests;
