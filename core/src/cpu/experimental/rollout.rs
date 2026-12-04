use crate::cpu::forecast::scenario::{ScenarioForecast, forecast_scenario};
use crate::cpu::forecast::{
    ForecastFailure, ForecastLimits, HypotheticalPlacement, ObservedHazardMemory, forecast,
};
use crate::cpu::{BombKnowledge, MemoryKey, Observation, WorkBudget};
use crate::game::{BlastKind, Direction, Tick};

use super::duel::DuelMotion;
use super::pair::MovementOrder;
use super::program::{OwnProgram, RivalProgram, approach_direction, own_intent, rival_intent};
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
    pub(super) own_committed_endpoint: crate::game::Position,
    pub(super) own_endpoint: crate::game::Position,
    pub(super) rival_endpoint: crate::game::Position,
}

#[derive(Default)]
pub(super) struct ScenarioCache {
    entries: Vec<(Vec<HypotheticalPlacement>, ScenarioForecast)>,
}

impl ScenarioCache {
    #[cfg(test)]
    pub(super) fn placement_ranges(&self) -> Vec<(crate::game::EntityId, u16)> {
        self.entries
            .iter()
            .flat_map(|(placements, _)| placements.iter().map(|p| (p.owner, p.range)))
            .collect()
    }

    fn get<'a>(
        &'a mut self,
        observation: &Observation,
        placements: &[HypotheticalPlacement],
        work: &mut WorkBudget,
    ) -> Result<&'a ScenarioForecast, NoPlan> {
        let scans = self
            .entries
            .iter()
            .map(|(key, _)| key.len().max(placements.len()) + 1)
            .sum::<usize>();
        work.try_take(u32::try_from(scans).map_err(|_| NoPlan::WorkExhausted)?)
            .map_err(|_| NoPlan::WorkExhausted)?;
        if let Some(index) = self.entries.iter().position(|(key, _)| key == placements) {
            return Ok(&self.entries[index].1);
        }
        let scenario = build_scenario(observation, placements, work)?;
        work.try_take(u32::try_from(placements.len()).map_err(|_| NoPlan::WorkExhausted)?)
            .map_err(|_| NoPlan::WorkExhausted)?;
        self.entries.push((placements.to_vec(), scenario));
        Ok(&self.entries.last().expect("scenario was inserted").1)
    }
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
        RivalProgram::Continue => 0,
        RivalProgram::Counter => 59,
    };
    let mut duel = DuelMotion::new(scene, residual);
    let own_birth_range = duel.own_range;
    let rival_birth_range = duel.rival_range;
    duel.step(
        observation,
        empty.hazards(),
        empty.timeline(),
        scene,
        own_intent(own_program, 0, None),
        rival_intent(rival_program, 0, scene.rival.heading, retreat),
        order,
        execution_tick,
        work,
    )?;
    diagnostics.model_updates = diagnostics.model_updates.saturating_add(1);
    if !duel.own_alive {
        return Ok(None);
    }
    let mut own_committed_endpoint = duel.own.position;
    let placements = placements(
        scene,
        &duel,
        own_program,
        rival_program,
        counter_placement,
        own_birth_range,
        rival_birth_range,
        execution_tick,
    )?;
    let scenario = cache.get(observation, &placements, work)?;
    let own_demolition =
        if matches!(own_program, OwnProgram::Plant(_)) && rival_program == RivalProgram::Continue {
            scenario
                .removed_visible_blocks(observation, work)
                .map_err(map_forecast)?
        } else {
            0
        };
    for placement in &placements {
        if !duel.grant_bomb(placement.cell) {
            return Ok(None);
        }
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
        if offset <= 2 {
            own_committed_endpoint = duel.own.position;
        }
        if !duel.rival_alive {
            return Ok(Some(BranchResult {
                win: true,
                own_demolition,
                own_upgrade: duel.own_upgrades,
                own_committed_endpoint,
                own_endpoint: duel.own.position,
                rival_endpoint: duel.rival.position,
            }));
        }
        if offset == END_OFFSET {
            return Ok(Some(BranchResult {
                win: false,
                own_demolition,
                own_upgrade: duel.own_upgrades,
                own_committed_endpoint,
                own_endpoint: duel.own.position,
                rival_endpoint: duel.rival.position,
            }));
        }
        let next = if offset == settle {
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

#[allow(clippy::too_many_arguments)]
fn placements(
    scene: &TacticalScene,
    duel: &DuelMotion,
    own_program: OwnProgram,
    rival_program: RivalProgram,
    counter_placement: bool,
    own_birth_range: u16,
    rival_birth_range: u16,
    execution_tick: Tick,
) -> Result<Vec<HypotheticalPlacement>, NoPlan> {
    let detonation = Tick(
        execution_tick
            .0
            .checked_add(180)
            .ok_or(NoPlan::UnsupportedScene)?,
    );
    let mut placements = Vec::with_capacity(2);
    if matches!(own_program, OwnProgram::Plant(_)) {
        placements.push(placement(
            execution_tick,
            detonation,
            scene.own.id,
            duel.own.position.cell().ok_or(NoPlan::UnsupportedScene)?,
            own_birth_range,
        ));
    }
    if rival_program == RivalProgram::Counter && counter_placement {
        placements.push(placement(
            execution_tick,
            detonation,
            scene.rival.id,
            duel.rival.position.cell().ok_or(NoPlan::UnsupportedScene)?,
            rival_birth_range,
        ));
    }
    Ok(placements)
}

fn placement(
    placed_at: Tick,
    detonates_at: Tick,
    owner: crate::game::EntityId,
    cell: crate::game::CellId,
    range: u16,
) -> HypotheticalPlacement {
    HypotheticalPlacement {
        placed_at,
        owner,
        cell,
        range,
        blast: BlastKind::Standard,
        detonates_at,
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

pub(super) fn build_observed_scenario(
    observation: &Observation,
    work: &mut WorkBudget,
) -> Result<ScenarioForecast, NoPlan> {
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
    ScenarioForecast::from_observed(observation, hazards, work).map_err(map_forecast)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn rollout_observed(
    observation: &Observation,
    scene: &TacticalScene,
    scenario: &ScenarioForecast,
    execution_tick: Tick,
    direction: Direction,
    order: MovementOrder,
    strategic_target: Option<crate::game::Position>,
    work: &mut WorkBudget,
    diagnostics: &mut Diagnostics,
) -> Result<Option<BranchResult>, NoPlan> {
    // A re-observed accepted own bomb resumes the plant escape leg without placing again.
    let program = OwnProgram::Plant(direction);
    let mut duel = DuelMotion::new(scene, 0);
    let mut reengage = None;
    let mut own_committed_endpoint = duel.own.position;
    for offset in 0..=END_OFFSET {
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
            own_intent(program, offset, reengage),
            rival_intent(
                RivalProgram::Continue,
                offset,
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
        if offset <= 2 {
            own_committed_endpoint = duel.own.position;
        }
        if !duel.rival_alive {
            return Ok(Some(BranchResult {
                win: true,
                own_demolition: 0,
                own_upgrade: duel.own_upgrades,
                own_committed_endpoint,
                own_endpoint: duel.own.position,
                rival_endpoint: duel.rival.position,
            }));
        }
    }
    Ok(Some(BranchResult {
        win: false,
        own_demolition: 0,
        own_upgrade: duel.own_upgrades,
        own_committed_endpoint,
        own_endpoint: duel.own.position,
        rival_endpoint: duel.rival.position,
    }))
}

fn map_forecast(error: ForecastFailure) -> NoPlan {
    match error {
        ForecastFailure::WorkExhausted => NoPlan::WorkExhausted,
        _ => NoPlan::UnsupportedScene,
    }
}

const fn settle_offset(own: OwnProgram, rival: RivalProgram) -> u64 {
    match (own, rival) {
        (OwnProgram::Plant(_), RivalProgram::Counter) => 61,
        (OwnProgram::Plant(_), RivalProgram::Continue)
        | (OwnProgram::Move(_), RivalProgram::Continue) => 60,
        (OwnProgram::Move(_), RivalProgram::Counter) => 61,
    }
}
