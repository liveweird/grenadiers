use std::collections::BTreeSet;

use crate::cpu::{BombKnowledge, MemoryKey, Observation, ObservedActor, WorkBudget};
use crate::game::{BlastKind, CellId, Tick};

use super::intervals::take;
use super::model::{ForecastBomb, Trigger, terrain, unused_id};
use super::stationary::simulate_stationary;
use super::{
    BombOccupancyIndex, CellForecast, ForecastEvolution, ForecastFailure, ForecastLimits,
    HazardForecast, HypotheticalPlacement, ObservedHazardMemory,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ScenarioFlame {
    pub(crate) cell: CellId,
    pub(crate) birth: Tick,
    pub(crate) expiry: Option<Tick>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ScenarioForecast {
    hazards: HazardForecast,
    flames: Vec<ScenarioFlame>,
    timeline: PhaseTimeline,
}

impl ScenarioForecast {
    pub(crate) const fn hazards(&self) -> &HazardForecast {
        &self.hazards
    }

    #[cfg(test)]
    pub(crate) fn flames(&self) -> &[ScenarioFlame] {
        &self.flames
    }

    pub(crate) const fn timeline(&self) -> &PhaseTimeline {
        &self.timeline
    }

    pub(crate) fn removed_visible_blocks(
        &self,
        observation: &Observation,
        work: &mut WorkBudget,
    ) -> Result<u16, ForecastFailure> {
        let removals = self.hazards.evolution().block_removal_changes();
        let units = removals
            .len()
            .checked_add(observation.parts().arena.blocks.len())
            .ok_or(ForecastFailure::WorkExhausted)?;
        take(
            work,
            u32::try_from(units).map_err(|_| ForecastFailure::WorkExhausted)?,
        )?;
        let removed = removals
            .iter()
            .map(|(cell, _)| *cell)
            .collect::<BTreeSet<_>>();
        u16::try_from(
            observation
                .parts()
                .arena
                .blocks
                .iter()
                .filter(|cell| removed.contains(cell))
                .count(),
        )
        .map_err(|_| ForecastFailure::IntervalCapacity)
    }

    pub(crate) fn from_observed(
        observation: &Observation,
        hazards: HazardForecast,
        work: &mut WorkBudget,
    ) -> Result<Self, ForecastFailure> {
        let future = hazards.evolution().flame_changes();
        let count = future
            .len()
            .checked_add(observation.parts().flames.len())
            .ok_or(ForecastFailure::WorkExhausted)?;
        take(
            work,
            u32::try_from(count).map_err(|_| ForecastFailure::WorkExhausted)?,
        )?;
        let basis = observation.parts().tick;
        let observed_birth = Tick(basis.0.saturating_sub(1));
        let mut flames = observation
            .parts()
            .flames
            .iter()
            .map(|flame| {
                Ok(ScenarioFlame {
                    cell: flame.cell,
                    birth: observed_birth,
                    expiry: Some(Tick(
                        basis
                            .0
                            .checked_add(u64::from(flame.remaining_ticks))
                            .ok_or(ForecastFailure::ClockOverflow)?,
                    )),
                })
            })
            .collect::<Result<Vec<_>, ForecastFailure>>()?;
        flames.extend(future.iter().map(|flame| ScenarioFlame {
            cell: flame.cell,
            birth: flame.at,
            expiry: flame.expires_at,
        }));
        let (width, height) = hazards.dimensions();
        let timeline = PhaseTimeline::new(width, height, hazards.horizon_end(), &flames, work)?;
        Ok(Self {
            hazards,
            flames,
            timeline,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PhaseTimeline {
    width: u16,
    height: u16,
    earliest: Option<Tick>,
    latest: Option<Tick>,
    by_cell: Vec<Vec<ScenarioFlame>>,
}

impl PhaseTimeline {
    fn new(
        width: u16,
        height: u16,
        horizon_end: Tick,
        flames: &[ScenarioFlame],
        work: &mut WorkBudget,
    ) -> Result<Self, ForecastFailure> {
        let cell_count = usize::from(width)
            .checked_mul(usize::from(height))
            .ok_or(ForecastFailure::IntervalCapacity)?;
        let units = cell_count
            .checked_add(flames.len())
            .ok_or(ForecastFailure::WorkExhausted)?;
        take(
            work,
            u32::try_from(units).map_err(|_| ForecastFailure::WorkExhausted)?,
        )?;
        let mut by_cell = vec![Vec::new(); cell_count];
        let mut earliest = None;
        let mut latest = None;
        for flame in flames {
            let index =
                usize::from(flame.cell.row) * usize::from(width) + usize::from(flame.cell.column);
            by_cell[index].push(*flame);
            earliest = Some(earliest.map_or(flame.birth, |at: Tick| at.min(flame.birth)));
            let expiry = flame.expiry.unwrap_or(horizon_end);
            latest = Some(latest.map_or(expiry, |at: Tick| at.max(expiry)));
        }
        Ok(Self {
            width,
            height,
            earliest,
            latest,
            by_cell,
        })
    }

    pub(crate) fn could_be_active(&self, tick: Tick) -> bool {
        self.earliest
            .zip(self.latest)
            .is_some_and(|(start, end)| start <= tick && tick < end)
    }

    pub(crate) fn cell(&self, cell: CellId) -> &[ScenarioFlame] {
        if cell.column >= self.width || cell.row >= self.height {
            return &[];
        }
        &self.by_cell[usize::from(cell.row) * usize::from(self.width) + usize::from(cell.column)]
    }

    pub(crate) const fn dimensions(&self) -> (u16, u16) {
        (self.width, self.height)
    }

    #[cfg(test)]
    pub(crate) fn for_test(flames: &[ScenarioFlame]) -> Self {
        Self::new(
            crate::game::arena::ARENA_WIDTH,
            crate::game::arena::ARENA_HEIGHT,
            Tick(u64::MAX),
            flames,
            &mut WorkBudget::new(u32::MAX),
        )
        .unwrap()
    }
}

pub(crate) fn forecast_scenario(
    observation: &Observation,
    memory: &ObservedHazardMemory,
    placements: &[HypotheticalPlacement],
    limits: ForecastLimits,
    work: &mut WorkBudget,
) -> Result<ScenarioForecast, ForecastFailure> {
    validate(observation, memory, placements, limits, work)?;
    let parts = observation.parts();
    let board = parts
        .arena
        .board()
        .ok_or(ForecastFailure::UnsupportedRules)?;
    let horizon_end = Tick(
        parts
            .tick
            .0
            .checked_add(u64::from(limits.horizon_ticks))
            .ok_or(ForecastFailure::ClockOverflow)?,
    );
    let rules = crate::cpu::rules_config(observation).ok_or(ForecastFailure::UnsupportedRules)?;
    take(work, board.cell_count() as u32)?;
    let mut cells = vec![CellForecast::default(); board.cell_count()];
    let mut occupancy = BombOccupancyIndex::default();
    let mut evolution = ForecastEvolution::new(observation, horizon_end)?;
    let mut bombs = Vec::with_capacity(placements.len());
    for placement in placements {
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
        evolution.add_hypothetical(id, placement.owner)?;
    }
    simulate_stationary(
        observation,
        &bombs,
        horizon_end,
        rules.flame_ticks(),
        limits,
        work,
        &mut cells,
        &mut evolution,
        &mut occupancy,
    )?;
    take(
        work,
        u32::try_from(occupancy.len()).map_err(|_| ForecastFailure::IntervalCapacity)?,
    )?;
    occupancy.finish();
    take(
        work,
        u32::try_from(evolution.flame_changes().len())
            .map_err(|_| ForecastFailure::IntervalCapacity)?,
    )?;
    let flames: Vec<_> = evolution
        .flame_changes()
        .iter()
        .map(|flame| ScenarioFlame {
            cell: flame.cell,
            birth: flame.at,
            expiry: flame.expires_at,
        })
        .collect();
    let (width, height) = board.dimensions();
    let timeline = PhaseTimeline::new(width, height, horizon_end, &flames, work)?;
    let hazards = HazardForecast::from_parts(
        memory.key(),
        board,
        parts.tick,
        horizon_end,
        cells,
        occupancy,
        Vec::new(),
        evolution,
        None,
        limits,
    )?;
    Ok(ScenarioForecast {
        hazards,
        flames,
        timeline,
    })
}

fn validate(
    observation: &Observation,
    memory: &ObservedHazardMemory,
    placements: &[HypotheticalPlacement],
    limits: ForecastLimits,
    work: &mut WorkBudget,
) -> Result<(), ForecastFailure> {
    let parts = observation.parts();
    let key = MemoryKey {
        world: parts.world,
        cpu_seat: parts.recipient,
    };
    if memory.key() != key {
        return Err(ForecastFailure::WrongWorld);
    }
    if limits.horizon_ticks == 0
        || limits.horizon_ticks > super::MAX_FORECAST_HORIZON_TICKS
        || limits.max_intervals_per_cell == 0
        || limits.max_intervals_per_cell > super::MAX_INTERVALS_PER_CELL
    {
        return Err(ForecastFailure::InvalidLimits);
    }
    let BombKnowledge::Visible(bombs) = &parts.bombs else {
        return Err(ForecastFailure::BombKnowledgeUnavailable);
    };
    if !bombs.is_empty()
        || !parts.flames.is_empty()
        || !parts.oil.is_empty()
        || placements.len() > 2
    {
        return Err(ForecastFailure::InvalidHypothetical);
    }
    let scans = placements
        .len()
        .checked_mul(parts.actors.len() + parts.arena.blocks.len() + placements.len())
        .and_then(|value| value.checked_add(placements.len()))
        .ok_or(ForecastFailure::WorkExhausted)?;
    take(
        work,
        u32::try_from(scans).map_err(|_| ForecastFailure::WorkExhausted)?,
    )?;
    let birth = Tick(
        parts
            .tick
            .0
            .checked_add(1)
            .ok_or(ForecastFailure::ClockOverflow)?,
    );
    let horizon_end = Tick(
        parts
            .tick
            .0
            .checked_add(u64::from(limits.horizon_ticks))
            .ok_or(ForecastFailure::ClockOverflow)?,
    );
    let rules = crate::cpu::rules_config(observation).ok_or(ForecastFailure::UnsupportedRules)?;
    let detonation = Tick(
        birth
            .0
            .checked_add(rules.bomb_fuse_ticks())
            .ok_or(ForecastFailure::ClockOverflow)?,
    );
    let mut owners = BTreeSet::new();
    let mut cells = BTreeSet::new();
    for placement in placements {
        let actor = parts.actors.iter().find_map(|actor| match actor {
            ObservedActor::Visible(actor) if actor.id == placement.owner => Some(actor),
            ObservedActor::Visible(_) | ObservedActor::Hidden { .. } => None,
        });
        if placement.placed_at != birth
            || placement.blast != BlastKind::Standard
            || placement.range == 0
            || placement.range > rules.bomb_range_cap()
            || placement.detonates_at != detonation
            || detonation >= horizon_end
            || terrain(parts, placement.cell) != Some(crate::game::Terrain::Floor)
            || parts.arena.blocks.contains(&placement.cell)
            || !owners.insert(placement.owner)
            || !cells.insert(placement.cell)
            || actor.is_none_or(|actor| {
                !actor.alive
                    || actor.live_bomb_count >= actor.bomb_capacity
                    || placement.range != actor.bomb_range
            })
        {
            return Err(ForecastFailure::InvalidHypothetical);
        }
    }
    Ok(())
}
