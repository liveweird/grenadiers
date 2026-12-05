use crate::cpu::forecast::scenario::{
    OwnedBombContext, ScenarioForecast, forecast_owned_scenario, forecast_scenario,
};
use crate::cpu::forecast::{
    ForecastFailure, ForecastLimits, HypotheticalPlacement, ObservedHazardMemory,
};
use crate::cpu::{MemoryKey, Observation, WorkBudget};

use super::NoPlan;

#[derive(Default)]
pub(super) struct ScenarioCache {
    pub(super) entries: Vec<(Vec<HypotheticalPlacement>, ScenarioForecast)>,
}

impl ScenarioCache {
    #[cfg(test)]
    pub(super) fn placement_ranges(&self) -> Vec<(crate::game::EntityId, u16)> {
        self.entries
            .iter()
            .flat_map(|(placements, _)| placements.iter().map(|p| (p.owner, p.range)))
            .collect()
    }

    pub(super) fn get_index(
        &mut self,
        observation: &Observation,
        placements: &[HypotheticalPlacement],
        origin_grace: Option<(crate::game::EntityId, crate::game::CellId)>,
        observed_owned_bomb: bool,
        work: &mut WorkBudget,
    ) -> Result<usize, NoPlan> {
        let scans = self
            .entries
            .iter()
            .map(|(key, _)| key.len().max(placements.len()) + 1)
            .sum::<usize>();
        work.try_take(u32::try_from(scans).map_err(|_| NoPlan::WorkExhausted)?)
            .map_err(|_| NoPlan::WorkExhausted)?;
        if let Some(index) = self.entries.iter().position(|(key, _)| key == placements) {
            return Ok(index);
        }
        let scenario = build_owned_scenario(
            observation,
            placements,
            origin_grace,
            observed_owned_bomb,
            work,
        )?;
        work.try_take(u32::try_from(placements.len()).map_err(|_| NoPlan::WorkExhausted)?)
            .map_err(|_| NoPlan::WorkExhausted)?;
        self.entries.push((placements.to_vec(), scenario));
        Ok(self.entries.len() - 1)
    }
}

pub(super) fn build_scenario(
    observation: &Observation,
    placements: &[HypotheticalPlacement],
    work: &mut WorkBudget,
) -> Result<ScenarioForecast, NoPlan> {
    let key = MemoryKey {
        world: observation.parts().world,
        cpu_seat: observation.parts().recipient,
    };
    forecast_scenario(
        observation,
        &ObservedHazardMemory::new(key),
        placements,
        limits(),
        work,
    )
    .map_err(map_forecast)
}

pub(super) fn build_owned_scenario(
    observation: &Observation,
    placements: &[HypotheticalPlacement],
    origin_grace: Option<(crate::game::EntityId, crate::game::CellId)>,
    observed_owned_bomb: bool,
    work: &mut WorkBudget,
) -> Result<ScenarioForecast, NoPlan> {
    if !observed_owned_bomb {
        return build_scenario(observation, placements, work);
    }
    let key = MemoryKey {
        world: observation.parts().world,
        cpu_seat: observation.parts().recipient,
    };
    forecast_owned_scenario(
        observation,
        &ObservedHazardMemory::new(key),
        placements,
        OwnedBombContext::new(origin_grace),
        limits(),
        work,
    )
    .map_err(map_forecast)
}

const fn limits() -> ForecastLimits {
    ForecastLimits {
        horizon_ticks: 224,
        max_intervals_per_cell: 32,
    }
}

fn map_forecast(error: ForecastFailure) -> NoPlan {
    match error {
        ForecastFailure::WorkExhausted => NoPlan::WorkExhausted,
        _ => NoPlan::UnsupportedScene,
    }
}
