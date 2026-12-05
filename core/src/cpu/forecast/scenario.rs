use std::collections::BTreeSet;

use crate::cpu::{Observation, WorkBudget};
use crate::game::{CellId, Tick};

use super::intervals::take;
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
    placements: Vec<ScenarioPlacement>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ScenarioPlacement {
    id: crate::game::EntityId,
    owner: crate::game::EntityId,
    cell: CellId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct OwnedBombContext {
    pub(crate) origin_grace: Option<(crate::game::EntityId, CellId)>,
    pub(crate) rival_grace: Option<RivalBombGrace>,
    pub(crate) renewal: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RivalBombGrace {
    pub(crate) bomb: crate::game::EntityId,
    pub(crate) cell: CellId,
    pub(crate) owner: crate::game::EntityId,
    pub(crate) placed_at: Tick,
    pub(crate) range: u16,
    pub(crate) remaining: u16,
}

impl OwnedBombContext {
    pub(crate) const fn new(origin_grace: Option<(crate::game::EntityId, CellId)>) -> Self {
        Self {
            origin_grace,
            rival_grace: None,
            renewal: false,
        }
    }

    pub(crate) const fn renewal(
        origin_grace: Option<(crate::game::EntityId, CellId)>,
        rival_grace: Option<RivalBombGrace>,
    ) -> Self {
        Self {
            origin_grace,
            rival_grace,
            renewal: true,
        }
    }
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

    pub(crate) fn marginal_visible_blocks(
        &self,
        baseline: &Self,
        observation: &Observation,
        work: &mut WorkBudget,
    ) -> Result<u16, ForecastFailure> {
        let self_removals = self.hazards.evolution().block_removal_changes();
        let baseline_removals = baseline.hazards.evolution().block_removal_changes();
        let units = self_removals
            .len()
            .checked_add(baseline_removals.len())
            .and_then(|value| value.checked_add(observation.parts().arena.blocks.len()))
            .ok_or(ForecastFailure::WorkExhausted)?;
        take(
            work,
            u32::try_from(units).map_err(|_| ForecastFailure::WorkExhausted)?,
        )?;
        let removed = self_removals
            .iter()
            .map(|(cell, _)| *cell)
            .collect::<BTreeSet<_>>();
        let baseline_removed = baseline_removals
            .iter()
            .map(|(cell, _)| *cell)
            .collect::<BTreeSet<_>>();
        u16::try_from(
            observation
                .parts()
                .arena
                .blocks
                .iter()
                .filter(|cell| removed.contains(cell) && !baseline_removed.contains(cell))
                .count(),
        )
        .map_err(|_| ForecastFailure::IntervalCapacity)
    }

    pub(crate) fn placement_detonation(
        &self,
        owner: crate::game::EntityId,
        cell: CellId,
        work: &mut WorkBudget,
    ) -> Result<Option<Tick>, ForecastFailure> {
        let removals = self.hazards.evolution().bomb_removal_changes();
        let units = self
            .placements
            .len()
            .checked_add(removals.len())
            .ok_or(ForecastFailure::WorkExhausted)?;
        take(
            work,
            u32::try_from(units).map_err(|_| ForecastFailure::WorkExhausted)?,
        )?;
        let Some(placement) = self
            .placements
            .iter()
            .find(|placement| placement.owner == owner && placement.cell == cell)
        else {
            return Ok(None);
        };
        Ok(removals
            .iter()
            .find_map(|(id, at)| (*id == placement.id).then_some(*at)))
    }

    pub(crate) fn observed_detonation(
        &self,
        id: crate::game::EntityId,
        work: &mut WorkBudget,
    ) -> Result<Option<Tick>, ForecastFailure> {
        let removals = self.hazards.evolution().bomb_removal_changes();
        take(
            work,
            u32::try_from(removals.len()).map_err(|_| ForecastFailure::WorkExhausted)?,
        )?;
        Ok(removals
            .iter()
            .find_map(|(candidate, at)| (*candidate == id).then_some(*at)))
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
            placements: Vec::new(),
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
    forecast_scenario_inner(observation, memory, placements, None, limits, work)
}

pub(crate) fn forecast_owned_scenario(
    observation: &Observation,
    memory: &ObservedHazardMemory,
    placements: &[HypotheticalPlacement],
    context: OwnedBombContext,
    limits: ForecastLimits,
    work: &mut WorkBudget,
) -> Result<ScenarioForecast, ForecastFailure> {
    forecast_scenario_inner(observation, memory, placements, Some(context), limits, work)
}

fn forecast_scenario_inner(
    observation: &Observation,
    memory: &ObservedHazardMemory,
    placements: &[HypotheticalPlacement],
    owned: Option<OwnedBombContext>,
    limits: ForecastLimits,
    work: &mut WorkBudget,
) -> Result<ScenarioForecast, ForecastFailure> {
    let prepared =
        super::scenario_input::prepare(observation, memory, placements, owned, limits, work)?;
    let parts = observation.parts();
    take(work, prepared.board.cell_count() as u32)?;
    let mut cells = vec![CellForecast::default(); prepared.board.cell_count()];
    let mut occupancy = BombOccupancyIndex::default();
    let mut evolution = ForecastEvolution::new(observation, prepared.horizon_end)?;
    for (id, owner, _) in &prepared.hypothetical_owners {
        evolution.add_hypothetical(*id, *owner)?;
    }
    super::engine::add_existing_hazards(
        observation,
        prepared.horizon_end,
        limits,
        work,
        &mut cells,
    )?;
    simulate_stationary(
        observation,
        &prepared.bombs,
        prepared.horizon_end,
        prepared.flame_ticks,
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
    let hazards = HazardForecast::from_parts(
        memory.key(),
        prepared.board,
        parts.tick,
        prepared.horizon_end,
        cells,
        occupancy,
        prepared.stationary_assumptions,
        evolution,
        None,
        limits,
    )?;
    let mut scenario = ScenarioForecast::from_observed(observation, hazards, work)?;
    scenario.placements = prepared
        .hypothetical_owners
        .into_iter()
        .map(|(id, owner, cell)| ScenarioPlacement { id, owner, cell })
        .collect();
    Ok(scenario)
}
