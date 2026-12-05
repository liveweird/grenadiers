//! Admission and conversion of recipient-visible scenario inputs.

use std::collections::{BTreeMap, BTreeSet};

use crate::cpu::{
    BombKnowledge, MemoryKey, Observation, ObservedActor, ObservedBombTrigger, WorkBudget,
};
use crate::game::geometry::position_overlaps_cell;
use crate::game::{BlastKind, EntityId, Tick};
use crate::room::BoardSize;

use super::intervals::take;
use super::model::{ForecastBomb, Trigger, terrain, unused_id};
use super::scenario::OwnedBombContext;
use super::{ForecastFailure, ForecastLimits, HypotheticalPlacement, ObservedHazardMemory};

const MAX_EXISTING_BOMBS: usize = 2;
const MAX_HYPOTHETICAL_BOMBS: usize = 2;
const MAX_RENEWAL_BOMBS: usize = 4;

pub(super) struct PreparedScenario {
    pub(super) board: BoardSize,
    pub(super) horizon_end: Tick,
    pub(super) flame_ticks: u64,
    pub(super) bombs: Vec<ForecastBomb>,
    pub(super) stationary_assumptions: Vec<EntityId>,
    pub(super) hypothetical_owners: Vec<(EntityId, EntityId, crate::game::CellId)>,
}

pub(super) fn prepare(
    observation: &Observation,
    memory: &ObservedHazardMemory,
    placements: &[HypotheticalPlacement],
    owned: Option<OwnedBombContext>,
    limits: ForecastLimits,
    work: &mut WorkBudget,
) -> Result<PreparedScenario, ForecastFailure> {
    let parts = observation.parts();
    let key = MemoryKey {
        world: parts.world,
        cpu_seat: parts.recipient,
    };
    if memory.key() != key {
        return Err(ForecastFailure::WrongWorld);
    }
    validate_limits(limits)?;
    let BombKnowledge::Visible(observed) = &parts.bombs else {
        return Err(ForecastFailure::BombKnowledgeUnavailable);
    };
    let renewal = owned.is_some_and(|context| context.renewal);
    let existing_limit = if renewal {
        MAX_RENEWAL_BOMBS
    } else {
        MAX_EXISTING_BOMBS
    };
    if observed.len() > existing_limit {
        return Err(ForecastFailure::InvalidObservedHazards);
    }
    if placements.len() > MAX_HYPOTHETICAL_BOMBS
        || observed.len().saturating_add(placements.len()) > MAX_RENEWAL_BOMBS
        || (renewal && !placements.is_empty())
        || !parts.oil.is_empty()
    {
        return Err(ForecastFailure::InvalidHypothetical);
    }
    // Pay the maximum input-inspection cost before reading any element. This
    // keeps rejection independent of where an invalid fact occurs.
    charge_input_scans(observation, observed.len(), placements.len(), work)?;

    let board = parts
        .arena
        .board()
        .ok_or(ForecastFailure::UnsupportedRules)?;
    let rules = crate::cpu::rules_config(observation).ok_or(ForecastFailure::UnsupportedRules)?;
    let horizon_end = Tick(
        parts
            .tick
            .0
            .checked_add(u64::from(limits.horizon_ticks))
            .ok_or(ForecastFailure::ClockOverflow)?,
    );
    let recipient_id = parts
        .actors
        .iter()
        .find(|actor| actor.seat() == parts.recipient)
        .map(ObservedActor::id)
        .ok_or(ForecastFailure::InvalidObservedHazards)?;
    let mut existing_cells = BTreeSet::new();
    let mut existing_ids = BTreeSet::new();
    let mut owner_counts = BTreeMap::<EntityId, usize>::new();
    let mut bombs = Vec::with_capacity(observed.len() + placements.len());
    let mut stationary_assumptions = Vec::with_capacity(observed.len());
    let mut recipient_overlaps_existing_owned = false;

    for bomb in observed {
        let ObservedBombTrigger::Timed {
            remaining_ticks,
            paused: false,
        } = bomb.trigger
        else {
            return Err(ForecastFailure::InvalidObservedHazards);
        };
        let owner = visible_actor(observation, bomb.owner)
            .ok_or(ForecastFailure::InvalidObservedHazards)?;
        let overlaps = parts
            .actors
            .iter()
            .filter_map(|actor| match actor {
                ObservedActor::Visible(actor)
                    if position_overlaps_cell(actor.position, bomb.cell) =>
                {
                    Some(actor.id)
                }
                ObservedActor::Visible(_) | ObservedActor::Hidden { .. } => None,
            })
            .collect::<Vec<_>>();
        let recipient_overlap = overlaps.as_slice() == [recipient_id];
        let owned_overlap_allowed = bomb.owner == recipient_id
            && recipient_overlap
            && owned.is_some_and(|context| context.origin_grace == Some((bomb.id, bomb.cell)));
        let rival_overlap_allowed = overlaps.as_slice() == [bomb.owner]
            && owned
                .and_then(|context| context.rival_grace)
                .is_some_and(|grace| {
                    grace.bomb == bomb.id
                        && grace.cell == bomb.cell
                        && grace.owner == bomb.owner
                        && grace.placed_at == bomb.placed_at
                        && grace.range == bomb.range
                        && grace.remaining == remaining_ticks
                });
        if (bomb.owner == recipient_id && owned.is_none())
            || bomb.blast != BlastKind::Standard
            || remaining_ticks == 0
            || bomb.range == 0
            || bomb.range > rules.bomb_range_cap()
            || memory.was_displaced(bomb.id)
            || terrain(parts, bomb.cell) != Some(crate::game::Terrain::Floor)
            || parts.arena.blocks.contains(&bomb.cell)
            || !existing_ids.insert(bomb.id)
            || !existing_cells.insert(bomb.cell)
            || (!overlaps.is_empty() && !owned_overlap_allowed && !rival_overlap_allowed)
            || owner.live_bomb_count > owner.bomb_capacity
        {
            return Err(ForecastFailure::InvalidObservedHazards);
        }
        recipient_overlaps_existing_owned |= owned_overlap_allowed;
        *owner_counts.entry(bomb.owner).or_default() += 1;
        let detonates_at = Tick(
            parts
                .tick
                .0
                .checked_add(u64::from(remaining_ticks))
                .ok_or(ForecastFailure::ClockOverflow)?,
        );
        bombs.push(ForecastBomb {
            id: bomb.id,
            cell: bomb.cell,
            range: bomb.range,
            blast: bomb.blast,
            trigger: Trigger::Timed(detonates_at),
            hypothetical: false,
            active_from: parts.tick,
        });
        stationary_assumptions.push(bomb.id);
    }
    for (owner_id, count) in owner_counts {
        let owner =
            visible_actor(observation, owner_id).ok_or(ForecastFailure::InvalidObservedHazards)?;
        if usize::from(owner.live_bomb_count) < count {
            return Err(ForecastFailure::InvalidObservedHazards);
        }
    }

    validate_flames(observation)?;
    let birth = Tick(
        parts
            .tick
            .0
            .checked_add(1)
            .ok_or(ForecastFailure::ClockOverflow)?,
    );
    let detonation = Tick(
        birth
            .0
            .checked_add(rules.bomb_fuse_ticks())
            .ok_or(ForecastFailure::ClockOverflow)?,
    );
    let mut placement_owners = BTreeSet::new();
    let mut placement_cells = BTreeSet::new();
    let mut hypothetical_owners = Vec::with_capacity(placements.len());
    for placement in placements {
        let actor = visible_actor(observation, placement.owner);
        if placement.placed_at != birth
            || placement.blast != BlastKind::Standard
            || placement.range == 0
            || placement.range > rules.bomb_range_cap()
            || placement.detonates_at != detonation
            || detonation >= horizon_end
            || terrain(parts, placement.cell) != Some(crate::game::Terrain::Floor)
            || parts.arena.blocks.contains(&placement.cell)
            || existing_cells.contains(&placement.cell)
            || !placement_owners.insert(placement.owner)
            || !placement_cells.insert(placement.cell)
            || actor.is_none_or(|actor| {
                !actor.alive
                    || actor.live_bomb_count >= actor.bomb_capacity
                    || placement.range != actor.bomb_range
            })
            || (placement.owner == recipient_id && recipient_overlaps_existing_owned)
        {
            return Err(ForecastFailure::InvalidHypothetical);
        }
        let id = unused_id(&bombs);
        bombs.push(ForecastBomb {
            id,
            cell: placement.cell,
            range: placement.range,
            blast: placement.blast,
            trigger: Trigger::Timed(placement.detonates_at),
            hypothetical: true,
            active_from: placement.placed_at,
        });
        hypothetical_owners.push((id, placement.owner, placement.cell));
    }

    Ok(PreparedScenario {
        board,
        horizon_end,
        flame_ticks: rules.flame_ticks(),
        bombs,
        stationary_assumptions,
        hypothetical_owners,
    })
}

fn validate_limits(limits: ForecastLimits) -> Result<(), ForecastFailure> {
    if limits.horizon_ticks == 0
        || limits.horizon_ticks > super::MAX_FORECAST_HORIZON_TICKS
        || limits.max_intervals_per_cell == 0
        || limits.max_intervals_per_cell > super::MAX_INTERVALS_PER_CELL
    {
        return Err(ForecastFailure::InvalidLimits);
    }
    Ok(())
}

fn charge_input_scans(
    observation: &Observation,
    bomb_count: usize,
    placement_count: usize,
    work: &mut WorkBudget,
) -> Result<(), ForecastFailure> {
    let parts = observation.parts();
    let per_bomb = parts
        .actors
        .len()
        .checked_mul(3)
        .and_then(|value| value.checked_add(parts.arena.blocks.len() + bomb_count))
        .ok_or(ForecastFailure::WorkExhausted)?;
    let scans = parts
        .actors
        .len()
        .checked_add(parts.flames.len())
        .and_then(|value| value.checked_add(bomb_count.checked_mul(per_bomb)?))
        .and_then(|value| {
            value.checked_add(
                placement_count.checked_mul(parts.actors.len() + parts.arena.blocks.len())?,
            )
        })
        .and_then(|value| value.checked_add(id_allocation_scans(bomb_count, placement_count)?))
        .ok_or(ForecastFailure::WorkExhausted)?;
    take(
        work,
        u32::try_from(scans).map_err(|_| ForecastFailure::WorkExhausted)?,
    )
}

fn id_allocation_scans(bomb_count: usize, placement_count: usize) -> Option<usize> {
    (0..placement_count).try_fold(0usize, |total, index| {
        let existing = bomb_count.checked_add(index)?;
        let candidates = existing.checked_add(1)?;
        total.checked_add(existing.checked_mul(candidates)?)
    })
}

fn visible_actor(observation: &Observation, id: EntityId) -> Option<&crate::cpu::VisibleActor> {
    observation
        .parts()
        .actors
        .iter()
        .find_map(|actor| match actor {
            ObservedActor::Visible(actor) if actor.id == id => Some(actor),
            ObservedActor::Visible(_) | ObservedActor::Hidden { .. } => None,
        })
}

fn validate_flames(observation: &Observation) -> Result<(), ForecastFailure> {
    if observation
        .parts()
        .flames
        .iter()
        .any(|flame| flame.remaining_ticks == 0)
    {
        return Err(ForecastFailure::InvalidObservedHazards);
    }
    Ok(())
}
