use crate::cpu::forecast::scenario::{
    OwnedBombContext, RivalBombGrace, ScenarioForecast, forecast_owned_scenario,
};
use crate::cpu::forecast::{ForecastFailure, ForecastLimits, ObservedHazardMemory};
use crate::cpu::{BombKnowledge, MemoryKey, Observation, WorkBudget};

use super::recovery::build_observed_scenario;
use super::scene::TacticalScene;
use super::{EscapeContinuation, NoPlan};

pub(super) fn continuation_scenario(
    observation: &Observation,
    scene: &TacticalScene,
    work: &mut WorkBudget,
) -> Result<ScenarioForecast, NoPlan> {
    match build_renewal_scenario(observation, scene, work) {
        Ok(scenario) => return Ok(scenario),
        Err(NoPlan::UnsupportedScene)
            if !scene.observed_owned_bomb
                && !scene.observed_bomb_overlap
                && observed_bomb_count(observation) <= 4 => {}
        Err(error) => return Err(error),
    }
    build_observed_scenario(observation, work)
}

pub(super) fn validate_expected_chain(
    observation: &Observation,
    scenario: &ScenarioForecast,
    continuation: EscapeContinuation,
    work: &mut WorkBudget,
) -> Result<(), NoPlan> {
    let Some(expected) = continuation.expected_detonation else {
        return Ok(());
    };
    if observation.parts().tick >= expected {
        return Ok(());
    }
    let id = continuation
        .observed_bomb
        .ok_or(NoPlan::NoCompletedCandidate)?;
    let actual = scenario
        .observed_detonation(id, work)
        .map_err(map_forecast)?;
    if actual == Some(expected) {
        Ok(())
    } else {
        Err(NoPlan::NoCompletedCandidate)
    }
}

fn build_renewal_scenario(
    observation: &Observation,
    scene: &TacticalScene,
    work: &mut WorkBudget,
) -> Result<ScenarioForecast, NoPlan> {
    let key = MemoryKey {
        world: observation.parts().world,
        cpu_seat: observation.parts().recipient,
    };
    let rival_grace = scene.rival_origin_grace.map(|grace| RivalBombGrace {
        bomb: grace.bomb,
        cell: grace.cell,
        owner: grace.owner,
        placed_at: grace.placed_at,
        range: grace.range,
        remaining: grace.remaining,
    });
    forecast_owned_scenario(
        observation,
        &ObservedHazardMemory::new(key),
        &[],
        OwnedBombContext::renewal(scene.origin_grace, rival_grace),
        ForecastLimits {
            horizon_ticks: 224,
            max_intervals_per_cell: 32,
        },
        work,
    )
    .map_err(map_forecast)
}

fn observed_bomb_count(observation: &Observation) -> usize {
    match &observation.parts().bombs {
        BombKnowledge::Visible(bombs) => bombs.len(),
        BombKnowledge::Unavailable => usize::MAX,
    }
}

fn map_forecast(error: ForecastFailure) -> NoPlan {
    match error {
        ForecastFailure::WorkExhausted => NoPlan::WorkExhausted,
        _ => NoPlan::UnsupportedScene,
    }
}
