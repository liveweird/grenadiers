use crate::cpu::forecast::ForecastFailure;
use crate::cpu::forecast::scenario::ScenarioForecast;
use crate::cpu::{BombKnowledge, Observation, WorkBudget};
use crate::game::{Direction, Tick};

use super::duel::DuelMotion;
use super::pair::MovementOrder;
use super::placement::{cross_owner_overlap_at_publication, resolve_placements};
use super::program::{OwnProgram, RivalProgram, approach_direction, own_intent, rival_intent};
use super::scenario_build::ScenarioCache;
use super::scene::TacticalScene;
use super::{Diagnostics, NoPlan};

const END_OFFSET: u64 = 222;
const EXPLOSION_OFFSET: u64 = 180;
const REENGAGE_OFFSET: u64 = 210;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct BranchResult {
    pub(super) win: bool,
    pub(super) own_demolition: u16,
    pub(super) own_upgrade: u16,
    pub(super) own_bomb_cell: Option<crate::game::CellId>,
    pub(super) own_bomb_range: Option<u16>,
    pub(super) own_bomb_detonation: Option<Tick>,
    pub(super) own_speed_changed_during_escape: bool,
    pub(super) own_committed_endpoint: crate::game::Position,
    pub(super) own_endpoint: crate::game::Position,
    pub(super) rival_endpoint: crate::game::Position,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn rollout_branch(
    observation: &Observation,
    scene: &TacticalScene,
    empty: &ScenarioForecast,
    execution_tick: Tick,
    own_program: OwnProgram,
    rival_program: RivalProgram,
    retreat: Direction,
    order: MovementOrder,
    counter_placement: bool,
    strategic_target: Option<crate::game::Position>,
    cache: &mut ScenarioCache,
    work: &mut WorkBudget,
    diagnostics: &mut Diagnostics,
) -> Result<Option<BranchResult>, NoPlan> {
    let residual = match rival_program {
        RivalProgram::Continue | RivalProgram::Stationary => 0,
        RivalProgram::Counter => 59,
    };
    let mut duel = DuelMotion::new(scene, residual);
    let own_birth_range = duel.own_range;
    let rival_birth_range = duel.rival_range;
    let traces = duel.advance(
        observation,
        empty.hazards(),
        scene,
        own_intent(own_program, 0, None),
        rival_intent(rival_program, 0, scene.rival.heading, retreat),
        order,
        execution_tick,
        work,
    )?;
    duel.damage_existing(empty.timeline(), execution_tick, &traces, work)?;
    diagnostics.model_updates = diagnostics.model_updates.saturating_add(1);
    if !duel.own_alive {
        return Ok(None);
    }
    let mut own_speed_changed_during_escape = duel.own_speed != scene.own.speed;
    let mut own_committed_endpoint = duel.own.position;
    let placement_result = resolve_placements(
        observation,
        scene,
        &duel,
        own_program,
        rival_program,
        counter_placement,
        own_birth_range,
        rival_birth_range,
        execution_tick,
        work,
    )?;
    if !placement_result.own_placed {
        return Ok(None);
    }
    let placements = placement_result.placements;
    let foreign_placements = placements
        .iter()
        .filter(|placement| placement.owner != scene.own.id)
        .copied()
        .collect::<Vec<_>>();
    let baseline_index = if foreign_placements.is_empty() {
        None
    } else {
        Some(cache.get_index(
            observation,
            &foreign_placements,
            scene.origin_grace,
            scene.observed_owned_bomb,
            work,
        )?)
    };
    let scenario_index = cache.get_index(
        observation,
        &placements,
        scene.origin_grace,
        scene.observed_owned_bomb,
        work,
    )?;
    let baseline = baseline_index.map_or(empty, |index| &cache.entries[index].1);
    let scenario = &cache.entries[scenario_index].1;
    let own_bomb = placements
        .iter()
        .find(|placement| placement.owner == scene.own.id);
    let own_demolition = if own_bomb.is_some() {
        scenario
            .marginal_visible_blocks(baseline, observation, work)
            .map_err(map_forecast)?
    } else {
        0
    };
    let own_detonation = own_bomb
        .map(|bomb| {
            scenario
                .placement_detonation(bomb.owner, bomb.cell, work)
                .map_err(map_forecast)?
                .ok_or(NoPlan::UnsupportedScene)
        })
        .transpose()?;
    let own_safety_end = own_detonation
        .map(|detonation| {
            let flame_ticks = crate::cpu::rules_config(observation)
                .ok_or(NoPlan::UnsupportedScene)?
                .flame_ticks();
            detonation
                .0
                .checked_add(flame_ticks)
                .map(Tick)
                .ok_or(NoPlan::UnsupportedScene)
        })
        .transpose()?;
    if own_safety_end.is_some_and(|end| end >= scenario.hazards().horizon_end()) {
        return Ok(None);
    }
    if let OwnProgram::BentPlant(bend) = own_program {
        let Some(own_bomb) = own_bomb else {
            return Ok(None);
        };
        let public_activation = Tick(
            execution_tick
                .0
                .checked_add(2)
                .ok_or(NoPlan::UnsupportedScene)?,
        );
        let movement_end = Tick(
            execution_tick
                .0
                .checked_add(u64::from(bend.end_offset))
                .ok_or(NoPlan::UnsupportedScene)?,
        );
        if own_detonation.is_none_or(|actual| {
            actual <= public_activation || actual > own_bomb.detonates_at || movement_end > actual
        }) {
            return Ok(None);
        }
    }
    for placement in &placements {
        if !duel.grant_bomb(placement.cell) {
            return Ok(None);
        }
    }
    duel.damage_newborn(scenario.timeline(), execution_tick, work)?;
    duel.finish_update(
        observation,
        scenario.timeline(),
        order,
        execution_tick,
        work,
    )?;
    if !duel.own_alive {
        return Ok(None);
    }
    let mut nominal_win = None;
    let validate_full_horizon = matches!(own_program, OwnProgram::BentMove(_));
    if !duel.rival_alive {
        let result = BranchResult {
            win: true,
            own_demolition,
            own_upgrade: duel.own_upgrades,
            own_bomb_cell: own_bomb.map(|placement| placement.cell),
            own_bomb_range: own_bomb.map(|placement| placement.range),
            own_bomb_detonation: own_detonation,
            own_speed_changed_during_escape,
            own_committed_endpoint,
            own_endpoint: duel.own.position,
            rival_endpoint: duel.rival.position,
        };
        if !validate_full_horizon && own_safety_end.is_none_or(|end| execution_tick >= end) {
            return Ok(Some(result));
        }
        nominal_win = Some(result);
    }
    let mut offset = 1;
    let settle = settle_offset(own_program, rival_program);
    let mut reengage = None;
    loop {
        if offset == REENGAGE_OFFSET {
            reengage = approach_direction(
                duel.own.position,
                strategic_target.unwrap_or(duel.rival.position),
            );
        }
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
            own_intent(own_program, offset, reengage),
            rival_intent(rival_program, offset, scene.rival.heading, retreat),
            order,
            tick,
            work,
        )?;
        diagnostics.model_updates = diagnostics.model_updates.saturating_add(1);
        if !duel.own_alive {
            return Ok(None);
        }
        if offset == 2 && cross_owner_overlap_at_publication(&duel, scene, &placements, work)? {
            return Ok(None);
        }
        if matches!(own_program, OwnProgram::BentPlant(bend) if offset <= u64::from(bend.end_offset))
        {
            own_speed_changed_during_escape |= duel.own_speed != scene.own.speed;
            if let Some(result) = &mut nominal_win {
                result.own_speed_changed_during_escape = own_speed_changed_during_escape;
            }
        }
        if offset <= 2 {
            own_committed_endpoint = duel.own.position;
        }
        if !duel.rival_alive && nominal_win.is_none() {
            nominal_win = Some(BranchResult {
                win: true,
                own_demolition,
                own_upgrade: duel.own_upgrades,
                own_bomb_cell: own_bomb.map(|placement| placement.cell),
                own_bomb_range: own_bomb.map(|placement| placement.range),
                own_bomb_detonation: own_detonation,
                own_speed_changed_during_escape,
                own_committed_endpoint,
                own_endpoint: duel.own.position,
                rival_endpoint: duel.rival.position,
            });
        }
        if !validate_full_horizon
            && nominal_win.is_some()
            && own_safety_end.is_none_or(|end| tick >= end)
        {
            return Ok(nominal_win);
        }
        if offset == END_OFFSET {
            if own_safety_end.is_some_and(|end| tick < end) {
                return Ok(None);
            }
            return Ok(nominal_win.or(Some(BranchResult {
                win: false,
                own_demolition,
                own_upgrade: duel.own_upgrades,
                own_bomb_cell: own_bomb.map(|placement| placement.cell),
                own_bomb_range: own_bomb.map(|placement| placement.range),
                own_bomb_detonation: own_detonation,
                own_speed_changed_during_escape,
                own_committed_endpoint,
                own_endpoint: duel.own.position,
                rival_endpoint: duel.rival.position,
            })));
        }
        let next = if occupied(observation) {
            offset + 1
        } else if offset == settle {
            EXPLOSION_OFFSET
        } else if offset == EXPLOSION_OFFSET {
            REENGAGE_OFFSET
        } else {
            offset + 1
        };
        diagnostics.model_updates = diagnostics
            .model_updates
            .saturating_add(u32::try_from(next - offset - 1).unwrap_or(u32::MAX));
        offset = next;
    }
}

fn occupied(observation: &Observation) -> bool {
    !observation.parts().flames.is_empty()
        || matches!(&observation.parts().bombs, BombKnowledge::Visible(bombs) if !bombs.is_empty())
}

fn map_forecast(error: ForecastFailure) -> NoPlan {
    match error {
        ForecastFailure::WorkExhausted => NoPlan::WorkExhausted,
        _ => NoPlan::UnsupportedScene,
    }
}

const fn settle_offset(own: OwnProgram, rival: RivalProgram) -> u64 {
    match (own, rival) {
        (OwnProgram::BentMove(bend), RivalProgram::Stationary) => bend.end_offset as u64,
        (_, RivalProgram::Stationary) => 60,
        (OwnProgram::BentMove(bend), RivalProgram::Continue) => bend.end_offset as u64,
        (OwnProgram::BentMove(bend), RivalProgram::Counter) => {
            if bend.end_offset as u64 > 61 {
                bend.end_offset as u64
            } else {
                61
            }
        }
        (OwnProgram::Plant(_), RivalProgram::Counter) => 61,
        (OwnProgram::Plant(_), RivalProgram::Continue)
        | (OwnProgram::BentPlant(_), RivalProgram::Continue)
        | (OwnProgram::Move(_), RivalProgram::Continue) => 60,
        (OwnProgram::Move(_), RivalProgram::Counter)
        | (OwnProgram::BentPlant(_), RivalProgram::Counter) => 61,
    }
}
