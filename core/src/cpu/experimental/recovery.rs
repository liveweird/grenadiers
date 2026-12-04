use crate::cpu::forecast::{ForecastFailure, ForecastLimits, ObservedHazardMemory, forecast};
use crate::cpu::{BombKnowledge, Intent, MemoryKey, Observation, WorkBudget};
use crate::game::{Direction, Tick};

use super::duel::DuelMotion;
use super::pair::MovementOrder;
use super::program::{RivalProgram, rival_intent};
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
    let scenario = build_observed_scenario(observation, work)?;
    diagnostics.unsupported_branches = diagnostics.unsupported_branches.saturating_add(3);
    if continuation.placed_at < continuation.started_at
        && !stationary_commitment_progresses(
            observation,
            scene,
            &scenario,
            continuation,
            execution_tick,
            work,
            diagnostics,
        )?
    {
        return Err(NoPlan::NoCompletedCandidate);
    }
    for (rival, order) in [
        (RivalProgram::Continue, MovementOrder::OwnFirst),
        (RivalProgram::Continue, MovementOrder::RivalFirst),
    ] {
        if rollout_continuation(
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
        .is_none()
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

pub(super) fn stationary_commitment_progresses(
    observation: &Observation,
    scene: &TacticalScene,
    scenario: &crate::cpu::forecast::scenario::ScenarioForecast,
    continuation: EscapeContinuation,
    execution_tick: Tick,
    work: &mut WorkBudget,
    diagnostics: &mut Diagnostics,
) -> Result<bool, NoPlan> {
    let mut duel = DuelMotion::new(scene, 0);
    let start = duel.own.position;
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
            continuation.movement_at(tick),
            crate::cpu::MovementIntent::Stop,
            MovementOrder::RivalFirst,
            tick,
            work,
        )?;
        diagnostics.model_updates = diagnostics.model_updates.saturating_add(1);
        if !duel.own_alive {
            return Ok(false);
        }
    }
    Ok(duel.own.position != start)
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
        if !duel.rival_alive || tick == continuation.retire_at {
            return Ok(Some(result(&duel, !duel.rival_alive, committed)));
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
        if !duel.rival_alive {
            return Ok(Some(result(&duel, true, own_committed_endpoint)));
        }
        if tick == continuation.retire_at {
            return Ok(Some(result(&duel, false, own_committed_endpoint)));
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
