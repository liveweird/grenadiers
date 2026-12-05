use crate::cpu::{BombKnowledge, Intent, Observation, ObservedBombTrigger, WorkBudget};
use crate::game::{Direction, Tick};

use super::evaluation::Completed;
use super::navigation::{StrategicGoal, TerrainCache};
use super::pair::MovementOrder;
use super::program::{BendProgram, RivalProgram, alignment_programs, bend_program};
use super::recovery::{
    build_observed_scenario, rollout_observed, stationary_commitment_progresses,
};
use super::scene::TacticalScene;
use super::scoring::score;
use super::{Diagnostics, EscapeContinuation, NoPlan, Proposal, SelectedProgramDiagnostic};
const HOLD_UPDATES: u8 = 3;

#[derive(Clone, Copy)]
pub(super) struct HazardAnchor {
    pub(super) owner: crate::game::EntityId,
    pub(super) cell: crate::game::CellId,
    pub(super) range: u16,
    pub(super) placed_at: Tick,
    pub(super) retire_at: Tick,
    pub(super) retain: bool,
    pub(super) observed_bomb: Option<crate::game::EntityId>,
}

pub(super) fn search_observed(
    observation: &Observation,
    scene: &TacticalScene,
    execution_tick: Tick,
    goal: StrategicGoal,
    work: &mut WorkBudget,
    diagnostics: &mut Diagnostics,
) -> Result<Completed, NoPlan> {
    let scenario = build_observed_scenario(observation, work)?;
    search_scenario(
        observation,
        scene,
        &scenario,
        execution_tick,
        goal,
        work,
        diagnostics,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn search_scenario(
    observation: &Observation,
    scene: &TacticalScene,
    scenario: &crate::cpu::forecast::scenario::ScenarioForecast,
    execution_tick: Tick,
    goal: StrategicGoal,
    work: &mut WorkBudget,
    diagnostics: &mut Diagnostics,
) -> Result<Completed, NoPlan> {
    let anchor = hazard_anchor(observation, scene, execution_tick, work)?;
    let mut terrain = TerrainCache::default();
    diagnostics.unsupported_branches = diagnostics.unsupported_branches.saturating_add(12);
    let mut best = None;
    let mut exhausted = false;
    'directions: for direction in [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West,
    ] {
        let mut bend = None;
        loop {
            let continuation = continuation(scene, execution_tick, direction, bend, anchor)?;
            let completed = match complete_candidate(
                observation,
                scene,
                scenario,
                continuation,
                execution_tick,
                direction,
                anchor.retain,
                anchor.observed_bomb,
                goal,
                &mut terrain,
                work,
                diagnostics,
            ) {
                Ok(completed) => completed,
                Err(NoPlan::WorkExhausted) => {
                    exhausted = true;
                    break 'directions;
                }
                Err(error) => return Err(error),
            };
            let Some(completed) = completed else {
                let bent =
                    match try_bend(observation, scene, direction, &mut bend, work, diagnostics) {
                        Ok(bent) => bent,
                        Err(NoPlan::WorkExhausted) => {
                            exhausted = true;
                            break 'directions;
                        }
                        Err(error) => return Err(error),
                    };
                if !bent {
                    break;
                }
                continue;
            };
            if best.is_none_or(|current: Completed| completed.score > current.score) {
                best = Some(completed);
            }
            break;
        }
    }
    if best.is_none() && !exhausted {
        for bend in alignment_programs(observation, scene, work)?
            .into_iter()
            .flatten()
        {
            let candidate = continuation(scene, execution_tick, bend.root, Some(bend), anchor)?;
            match complete_candidate(
                observation,
                scene,
                scenario,
                candidate,
                execution_tick,
                bend.root,
                anchor.retain,
                anchor.observed_bomb,
                goal,
                &mut terrain,
                work,
                diagnostics,
            ) {
                Ok(Some(completed))
                    if best.is_none_or(|current: Completed| completed.score > current.score) =>
                {
                    best = Some(completed);
                }
                Ok(_) => {}
                Err(NoPlan::WorkExhausted) => {
                    exhausted = true;
                    break;
                }
                Err(error) => return Err(error),
            }
        }
    }
    match best {
        Some(completed) => Ok(completed),
        None if exhausted => Err(NoPlan::WorkExhausted),
        None => Err(NoPlan::NoCompletedCandidate),
    }
}

#[allow(clippy::too_many_arguments)]
fn complete_candidate(
    observation: &Observation,
    scene: &TacticalScene,
    scenario: &crate::cpu::forecast::scenario::ScenarioForecast,
    continuation: EscapeContinuation,
    execution_tick: Tick,
    direction: Direction,
    retain: bool,
    observed_bomb: Option<crate::game::EntityId>,
    goal: StrategicGoal,
    terrain: &mut TerrainCache,
    work: &mut WorkBudget,
    diagnostics: &mut Diagnostics,
) -> Result<Option<Completed>, NoPlan> {
    if !stationary_commitment_progresses(
        observation,
        scene,
        scenario,
        continuation,
        execution_tick,
        work,
        diagnostics,
    )? {
        return Ok(None);
    }
    let mut branches = Vec::with_capacity(2);
    for order in [MovementOrder::OwnFirst, MovementOrder::RivalFirst] {
        match rollout_observed(
            observation,
            scene,
            scenario,
            execution_tick,
            continuation,
            RivalProgram::Continue,
            order,
            work,
            diagnostics,
        ) {
            Ok(Some(result)) => branches.push(result),
            Ok(None) => return Ok(None),
            Err(NoPlan::WorkExhausted) => return Err(NoPlan::WorkExhausted),
            Err(_) => {
                diagnostics.unsupported_branches =
                    diagnostics.unsupported_branches.saturating_add(1);
                return Ok(None);
            }
        }
    }
    let scored = match score(&branches, observation, goal, terrain, work) {
        Ok(score) => score,
        Err(NoPlan::WorkExhausted) => {
            diagnostics.score_exhaustions = diagnostics.score_exhaustions.saturating_add(1);
            return Err(NoPlan::WorkExhausted);
        }
        Err(error) => return Err(error),
    };
    diagnostics.completed_candidates = diagnostics.completed_candidates.saturating_add(1);
    let proposal = Proposal {
        intent: Intent::moving(direction),
        hold_ticks: HOLD_UPDATES,
        execution_tick,
    };
    Ok(Some(Completed {
        score: scored,
        proposal,
        continuation: retain.then_some(continuation),
        selected: SelectedProgramDiagnostic::observed(proposal, continuation, observed_bomb),
    }))
}

fn try_bend(
    observation: &Observation,
    scene: &TacticalScene,
    direction: Direction,
    bend: &mut Option<BendProgram>,
    work: &mut WorkBudget,
    diagnostics: &mut Diagnostics,
) -> Result<bool, NoPlan> {
    if bend.is_some() {
        return Ok(false);
    }
    let Some(next) = bend_program(observation, scene, direction, work)? else {
        return Ok(false);
    };
    *bend = Some(next);
    diagnostics.unsupported_branches = diagnostics.unsupported_branches.saturating_add(3);
    Ok(true)
}

fn continuation(
    scene: &TacticalScene,
    execution_tick: Tick,
    direction: Direction,
    bend: Option<BendProgram>,
    anchor: HazardAnchor,
) -> Result<EscapeContinuation, NoPlan> {
    let retire_at = anchor.retire_at;
    let end_at = Tick(retire_at.0.checked_add(1).ok_or(NoPlan::UnsupportedScene)?);
    let (turn, switch_at) = if let Some(bend) = bend {
        (
            bend.turn,
            Tick(
                execution_tick
                    .0
                    .checked_add(u64::from(bend.switch_offset))
                    .ok_or(NoPlan::UnsupportedScene)?,
            ),
        )
    } else {
        (direction, end_at)
    };
    Ok(EscapeContinuation {
        owner: anchor.owner,
        bomb_cell: anchor.cell,
        bomb_range: anchor.range,
        placed_at: anchor.placed_at,
        started_at: execution_tick,
        root: direction,
        turn,
        switch_at,
        end_at,
        retire_at,
        expected_detonation: None,
        observed_bomb: anchor.observed_bomb,
        speed: scene.own.speed,
        initial_residual: scene.residual,
    })
}

pub(super) fn hazard_anchor(
    observation: &Observation,
    scene: &TacticalScene,
    execution_tick: Tick,
    work: &mut WorkBudget,
) -> Result<HazardAnchor, NoPlan> {
    let BombKnowledge::Visible(bombs) = &observation.parts().bombs else {
        return Err(NoPlan::UnsupportedScene);
    };
    let scan = bombs
        .len()
        .checked_add(observation.parts().flames.len())
        .ok_or(NoPlan::WorkExhausted)?;
    work.try_take(u32::try_from(scan).map_err(|_| NoPlan::WorkExhausted)?)
        .map_err(|_| NoPlan::WorkExhausted)?;
    let flame_ticks = crate::cpu::rules_config(observation)
        .ok_or(NoPlan::UnsupportedScene)?
        .flame_ticks();
    let horizon_end = Tick(
        observation
            .parts()
            .tick
            .0
            .checked_add(224)
            .ok_or(NoPlan::UnsupportedScene)?,
    );
    let mut retire_at = observation.parts().tick;
    let mut bomb_anchor = None;
    for bomb in bombs {
        let ObservedBombTrigger::Timed {
            remaining_ticks,
            paused: false,
        } = bomb.trigger
        else {
            return Err(NoPlan::UnsupportedScene);
        };
        retire_at = retire_at.max(Tick(
            observation
                .parts()
                .tick
                .0
                .checked_add(u64::from(remaining_ticks))
                .and_then(|tick| tick.checked_add(flame_ticks))
                .ok_or(NoPlan::UnsupportedScene)?,
        ));
        if bomb_anchor.is_none_or(
            |(current_remaining, current): (u16, &crate::cpu::ObservedBomb)| {
                (remaining_ticks, bomb.id) < (current_remaining, current.id)
            },
        ) {
            bomb_anchor = Some((remaining_ticks, bomb));
        }
    }
    let mut flame_anchor = None;
    for flame in &observation.parts().flames {
        retire_at = retire_at.max(Tick(
            observation
                .parts()
                .tick
                .0
                .checked_add(u64::from(flame.remaining_ticks))
                .ok_or(NoPlan::UnsupportedScene)?,
        ));
        if flame_anchor.is_none_or(|current: &crate::cpu::ObservedFlame| {
            flame.remaining_ticks >= current.remaining_ticks
        }) {
            flame_anchor = Some(flame);
        }
    }
    if retire_at > horizon_end {
        return Err(NoPlan::UnsupportedScene);
    }
    if let Some((_, bomb)) = bomb_anchor {
        Ok(HazardAnchor {
            owner: bomb.owner,
            cell: bomb.cell,
            range: bomb.range,
            placed_at: bomb.placed_at,
            retire_at,
            retain: true,
            observed_bomb: Some(bomb.id),
        })
    } else {
        let flame = flame_anchor.ok_or(NoPlan::UnsupportedScene)?;
        Ok(HazardAnchor {
            owner: scene.own.id,
            cell: flame.cell,
            range: 0,
            placed_at: execution_tick,
            retire_at,
            retain: false,
            observed_bomb: None,
        })
    }
}
