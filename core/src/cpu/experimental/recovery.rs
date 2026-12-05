use crate::cpu::forecast::scenario::{
    OwnedBombContext, RivalBombGrace, ScenarioForecast, forecast_owned_scenario,
};
use crate::cpu::forecast::{ForecastFailure, ForecastLimits, ObservedHazardMemory, forecast};
use crate::cpu::{BombKnowledge, Intent, MemoryKey, Observation, WorkBudget};
use crate::game::{Direction, Tick};

use super::duel::DuelMotion;
use super::pair::MovementOrder;
use super::program::{OwnProgram, RivalProgram, own_intent, rival_intent};
use super::rollout::BranchResult;
use super::scene::TacticalScene;
use super::{Diagnostics, EscapeContinuation, NoPlan, Proposal};

pub(super) fn search_continuation(
    observation: &Observation,
    scene: &TacticalScene,
    continuation: EscapeContinuation,
    execution_tick: Tick,
    work: &mut WorkBudget,
    diagnostics: &mut Diagnostics,
) -> Result<Proposal, NoPlan> {
    let scenario = build_continuation_scenario(observation, scene, work)?;
    diagnostics.unsupported_branches = diagnostics.unsupported_branches.saturating_add(3);
    let stationary = if matches!(
        continuation.movement_at(execution_tick),
        crate::cpu::MovementIntent::Direction(_)
    ) {
        let endpoint = stationary_endpoint(
            observation,
            scene,
            &scenario,
            execution_tick,
            work,
            diagnostics,
            |tick| continuation.movement_at(tick),
        )?
        .ok_or(NoPlan::NoCompletedCandidate)?;
        if endpoint == scene.own.position && continuation.placed_at < continuation.started_at {
            return Err(NoPlan::NoCompletedCandidate);
        }
        Some(endpoint)
    } else {
        None
    };
    for (rival, order) in [
        (RivalProgram::Continue, MovementOrder::OwnFirst),
        (RivalProgram::Continue, MovementOrder::RivalFirst),
    ] {
        let Some(result) = rollout_continuation(
            observation,
            scene,
            &scenario,
            continuation,
            execution_tick,
            rival,
            order,
            work,
            diagnostics,
        )?
        else {
            return Err(NoPlan::NoCompletedCandidate);
        };
        if stationary == Some(scene.own.position)
            && result.own_committed_endpoint != scene.own.position
        {
            return Err(NoPlan::NoCompletedCandidate);
        }
    }
    diagnostics.completed_candidates = diagnostics.completed_candidates.saturating_add(1);
    Ok(Proposal {
        intent: Intent::moving(match continuation.movement_at(execution_tick) {
            crate::cpu::MovementIntent::Direction(direction) => direction,
            crate::cpu::MovementIntent::Stop => {
                return Ok(Proposal {
                    intent: Intent::STOP,
                    hold_ticks: 3,
                    execution_tick,
                });
            }
        }),
        hold_ticks: 3,
        execution_tick,
    })
}

fn build_continuation_scenario(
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

fn observed_bomb_count(observation: &Observation) -> usize {
    match &observation.parts().bombs {
        BombKnowledge::Visible(bombs) => bombs.len(),
        BombKnowledge::Unavailable => usize::MAX,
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
    .map_err(|error| match error {
        ForecastFailure::WorkExhausted => NoPlan::WorkExhausted,
        _ => NoPlan::UnsupportedScene,
    })
}

pub(super) fn stationary_commitment_progresses(
    observation: &Observation,
    scene: &TacticalScene,
    scenario: &crate::cpu::forecast::scenario::ScenarioForecast,
    continuation: EscapeContinuation,
    execution_tick: Tick,
    work: &mut WorkBudget,
    diagnostics: &mut Diagnostics,
) -> Result<bool, NoPlan> {
    stationary_endpoint(
        observation,
        scene,
        scenario,
        execution_tick,
        work,
        diagnostics,
        |tick| continuation.movement_at(tick),
    )
    .map(|endpoint| endpoint.is_some_and(|position| position != scene.own.position))
}

pub(super) fn stationary_program_progresses(
    observation: &Observation,
    scene: &TacticalScene,
    scenario: &crate::cpu::forecast::scenario::ScenarioForecast,
    program: OwnProgram,
    execution_tick: Tick,
    work: &mut WorkBudget,
    diagnostics: &mut Diagnostics,
) -> Result<bool, NoPlan> {
    stationary_endpoint(
        observation,
        scene,
        scenario,
        execution_tick,
        work,
        diagnostics,
        |tick| own_intent(program, tick.0 - execution_tick.0, None),
    )
    .map(|endpoint| endpoint.is_some_and(|position| position != scene.own.position))
}

fn stationary_endpoint(
    observation: &Observation,
    scene: &TacticalScene,
    scenario: &crate::cpu::forecast::scenario::ScenarioForecast,
    execution_tick: Tick,
    work: &mut WorkBudget,
    diagnostics: &mut Diagnostics,
    movement_at: impl Fn(Tick) -> crate::cpu::MovementIntent,
) -> Result<Option<crate::game::Position>, NoPlan> {
    let mut duel = DuelMotion::new(scene, 0);
    for offset in 0..3 {
        let tick = Tick(
            execution_tick
                .0
                .checked_add(offset)
                .ok_or(NoPlan::UnsupportedScene)?,
        );
        duel.step(
            observation,
            scenario.hazards(),
            scenario.timeline(),
            scene,
            movement_at(tick),
            crate::cpu::MovementIntent::Stop,
            MovementOrder::RivalFirst,
            tick,
            work,
        )?;
        diagnostics.model_updates = diagnostics.model_updates.saturating_add(1);
        if !duel.own_alive {
            return Ok(None);
        }
    }
    Ok(Some(duel.own.position))
}

#[allow(clippy::too_many_arguments)]
fn rollout_continuation(
    observation: &Observation,
    scene: &TacticalScene,
    scenario: &crate::cpu::forecast::scenario::ScenarioForecast,
    continuation: EscapeContinuation,
    execution_tick: Tick,
    rival_program: RivalProgram,
    order: MovementOrder,
    work: &mut WorkBudget,
    diagnostics: &mut Diagnostics,
) -> Result<Option<BranchResult>, NoPlan> {
    let mut duel = DuelMotion::new(scene, 0);
    let mut committed = duel.own.position;
    let mut tick = execution_tick;
    let mut local_offset = 0;
    let mut nominal_win = None;
    loop {
        duel.step(
            observation,
            scenario.hazards(),
            scenario.timeline(),
            scene,
            continuation.movement_at(tick),
            rival_intent(
                rival_program,
                local_offset,
                scene.rival.heading,
                Direction::North,
            ),
            order,
            tick,
            work,
        )?;
        diagnostics.model_updates = diagnostics.model_updates.saturating_add(1);
        if !duel.own_alive {
            return Ok(None);
        }
        if local_offset <= 2 {
            committed = duel.own.position;
        }
        if !duel.rival_alive && nominal_win.is_none() {
            nominal_win = Some(result(&duel, true, committed));
        }
        if tick == continuation.retire_at {
            return Ok(nominal_win.or_else(|| Some(result(&duel, false, committed))));
        }
        tick = Tick(tick.0.checked_add(1).ok_or(NoPlan::UnsupportedScene)?);
        local_offset += 1;
    }
}

pub(super) fn build_observed_scenario(
    observation: &Observation,
    work: &mut WorkBudget,
) -> Result<crate::cpu::forecast::scenario::ScenarioForecast, NoPlan> {
    let key = MemoryKey {
        world: observation.parts().world,
        cpu_seat: observation.parts().recipient,
    };
    let mut memory = ObservedHazardMemory::new(key);
    let bomb_count = match &observation.parts().bombs {
        BombKnowledge::Visible(bombs) => bombs.len(),
        BombKnowledge::Unavailable => return Err(NoPlan::UnsupportedScene),
    };
    work.try_take(u32::try_from(bomb_count + 1).map_err(|_| NoPlan::WorkExhausted)?)
        .map_err(|_| NoPlan::WorkExhausted)?;
    memory
        .observe(observation)
        .map_err(|_| NoPlan::UnsupportedScene)?;
    let hazards = forecast(
        observation,
        &memory,
        None,
        ForecastLimits {
            horizon_ticks: 224,
            max_intervals_per_cell: 32,
        },
        work,
    )
    .map_err(map_forecast)?;
    crate::cpu::forecast::scenario::ScenarioForecast::from_observed(observation, hazards, work)
        .map_err(map_forecast)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn rollout_observed(
    observation: &Observation,
    scene: &TacticalScene,
    scenario: &crate::cpu::forecast::scenario::ScenarioForecast,
    execution_tick: Tick,
    continuation: EscapeContinuation,
    rival_program: RivalProgram,
    order: MovementOrder,
    work: &mut WorkBudget,
    diagnostics: &mut Diagnostics,
) -> Result<Option<BranchResult>, NoPlan> {
    let mut duel = DuelMotion::new(scene, 0);
    let mut own_committed_endpoint = duel.own.position;
    let mut offset = 0;
    let mut nominal_win = None;
    loop {
        let tick = Tick(
            execution_tick
                .0
                .checked_add(offset)
                .ok_or(NoPlan::UnsupportedScene)?,
        );
        duel.step(
            observation,
            scenario.hazards(),
            scenario.timeline(),
            scene,
            continuation.movement_at(tick),
            rival_intent(rival_program, offset, scene.rival.heading, Direction::North),
            order,
            tick,
            work,
        )?;
        diagnostics.model_updates = diagnostics.model_updates.saturating_add(1);
        if !duel.own_alive {
            return Ok(None);
        }
        if offset <= 2 {
            own_committed_endpoint = duel.own.position;
        }
        if !duel.rival_alive && nominal_win.is_none() {
            nominal_win = Some(result(&duel, true, own_committed_endpoint));
        }
        if tick == continuation.retire_at {
            return Ok(nominal_win.or_else(|| Some(result(&duel, false, own_committed_endpoint))));
        }
        offset += 1;
    }
}

fn result(
    duel: &DuelMotion,
    win: bool,
    own_committed_endpoint: crate::game::Position,
) -> BranchResult {
    BranchResult {
        win,
        own_demolition: 0,
        own_upgrade: duel.own_upgrades,
        own_bomb_cell: None,
        own_bomb_range: None,
        own_speed_changed_during_escape: false,
        own_committed_endpoint,
        own_endpoint: duel.own.position,
        rival_endpoint: duel.rival.position,
    }
}

fn map_forecast(error: ForecastFailure) -> NoPlan {
    match error {
        ForecastFailure::WorkExhausted => NoPlan::WorkExhausted,
        _ => NoPlan::UnsupportedScene,
    }
}
