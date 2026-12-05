use crate::cpu::{BombKnowledge, Intent, ManualIntent, Observation, WorkBudget};
use crate::game::{Direction, Tick};

use super::navigation::{StrategicGoal, TerrainCache};
use super::pair::MovementOrder;
use super::program::{
    BendProgram, OwnProgram, RivalProgram, bend_program, retreat_direction, root_direction,
};
use super::recovery::{search_continuation, stationary_program_progresses};
use super::rollout::{BranchResult, ScenarioCache, build_scenario, rollout_branch};
use super::scene::TacticalScene;
use super::scoring::{Score, score};
use super::{Diagnostics, EscapeContinuation, NoPlan, Proposal};

const HOLD_UPDATES: u8 = 3;

#[derive(Clone, Copy)]
pub(super) struct Completed {
    pub(super) score: Score,
    pub(super) proposal: Proposal,
    pub(super) continuation: Option<EscapeContinuation>,
}

pub(super) fn search(
    observation: &Observation,
    scene: &TacticalScene,
    execution_tick: Tick,
    continuation: Option<EscapeContinuation>,
    work: &mut WorkBudget,
) -> (
    Result<Proposal, NoPlan>,
    Option<EscapeContinuation>,
    Diagnostics,
) {
    let before = work.spent();
    let mut diagnostics = Diagnostics::default();
    if let Some(continuation) = continuation {
        let proposal = search_continuation(
            observation,
            scene,
            continuation,
            execution_tick,
            work,
            &mut diagnostics,
        );
        // A validated escape remains the fallback. Only a fully completed plant
        // may interrupt a foreign-hazard program; ordinary movement keeps it.
        if proposal.is_ok()
            && continuation.owner != scene.own.id
            && continuation.placed_at < continuation.started_at
            && let Ok(completed) = search_inner(
                observation,
                scene,
                execution_tick,
                false,
                work,
                &mut diagnostics,
            )
            && completed.proposal.intent.manual == Some(ManualIntent::Bomb)
        {
            diagnostics.work_spent = work.spent() - before;
            return (Ok(completed.proposal), completed.continuation, diagnostics);
        }
        diagnostics.work_spent = work.spent() - before;
        return (proposal, Some(continuation), diagnostics);
    }
    let result = search_inner(
        observation,
        scene,
        execution_tick,
        true,
        work,
        &mut diagnostics,
    );
    diagnostics.work_spent = work.spent() - before;
    let continuation = result
        .as_ref()
        .ok()
        .and_then(|completed| completed.continuation);
    let proposal = result.map(|completed| completed.proposal);
    (proposal, continuation, diagnostics)
}

fn search_inner(
    observation: &Observation,
    scene: &TacticalScene,
    execution_tick: Tick,
    allow_recovery: bool,
    work: &mut WorkBudget,
    diagnostics: &mut Diagnostics,
) -> Result<Completed, NoPlan> {
    let goal = StrategicGoal::select(observation, scene, work)?;
    diagnostics.objective = goal.objective;
    diagnostics.objective_target = goal.target.and_then(crate::game::Position::cell);
    diagnostics.rival_reachable = goal.objective == super::Objective::Rival;
    let occupied = has_observed_hazards(observation);
    let empty = match build_scenario(observation, &[], work) {
        Ok(scenario) => scenario,
        Err(NoPlan::UnsupportedScene) if occupied && allow_recovery => {
            return super::foreign_recovery::search_observed(
                observation,
                scene,
                execution_tick,
                goal,
                work,
                diagnostics,
            );
        }
        Err(error) => return Err(error),
    };
    let fallback = if occupied && allow_recovery {
        super::foreign_recovery::search_scenario(
            observation,
            scene,
            &empty,
            execution_tick,
            goal,
            work,
            diagnostics,
        )
        .ok()
    } else {
        None
    };
    let retreat =
        match retreat_direction(observation, scene.own.position, scene.rival.position, work) {
            Ok(direction) => direction,
            Err(error) => return fallback.ok_or(error),
        };
    let mut programs = [
        OwnProgram::Move(Direction::North),
        OwnProgram::Move(Direction::East),
        OwnProgram::Move(Direction::South),
        OwnProgram::Move(Direction::West),
        OwnProgram::Plant(Direction::North),
        OwnProgram::Plant(Direction::East),
        OwnProgram::Plant(Direction::South),
        OwnProgram::Plant(Direction::West),
    ];
    if occupied {
        programs.rotate_left(4);
    }
    let mut best = None;
    let mut exhausted = false;
    let mut cache = ScenarioCache::default();
    let mut terrain = TerrainCache::default();
    for program in programs {
        match evaluate_root(
            observation,
            scene,
            &empty,
            execution_tick,
            program,
            retreat,
            goal,
            &mut cache,
            &mut terrain,
            work,
            diagnostics,
        ) {
            Ok(Some(completed)) => {
                diagnostics.completed_candidates =
                    diagnostics.completed_candidates.saturating_add(1);
                if best.is_none_or(|current: Completed| completed.score > current.score) {
                    best = Some(completed);
                }
            }
            Ok(None) => {}
            Err(NoPlan::WorkExhausted) => {
                exhausted = true;
                break;
            }
            Err(_) => {
                diagnostics.unsupported_branches =
                    diagnostics.unsupported_branches.saturating_add(1)
            }
        }
    }
    if occupied && allow_recovery {
        if let Some(completed) = best
            && completed.proposal.intent.manual == Some(ManualIntent::Bomb)
        {
            return Ok(completed);
        }
        if let Some(fallback) = fallback {
            return Ok(fallback);
        }
        return Err(if exhausted {
            NoPlan::WorkExhausted
        } else {
            NoPlan::NoCompletedCandidate
        });
    }
    match best {
        Some(completed) => Ok(completed),
        None if exhausted => Err(NoPlan::WorkExhausted),
        None => Err(NoPlan::NoCompletedCandidate),
    }
}

#[allow(clippy::too_many_arguments)]
fn evaluate_root(
    observation: &Observation,
    scene: &TacticalScene,
    empty: &crate::cpu::forecast::scenario::ScenarioForecast,
    execution_tick: Tick,
    program: OwnProgram,
    retreat: Direction,
    goal: StrategicGoal,
    cache: &mut ScenarioCache,
    terrain: &mut TerrainCache,
    work: &mut WorkBudget,
    diagnostics: &mut Diagnostics,
) -> Result<Option<Completed>, NoPlan> {
    let straight = evaluate(
        observation,
        scene,
        empty,
        execution_tick,
        program,
        retreat,
        goal,
        cache,
        terrain,
        work,
        diagnostics,
    )?;
    if straight.is_some() {
        return Ok(straight);
    }
    let OwnProgram::Plant(root) = program else {
        return Ok(None);
    };
    let Some(bend) = bend_program(observation, scene, root, work)? else {
        return Ok(None);
    };
    evaluate(
        observation,
        scene,
        empty,
        execution_tick,
        OwnProgram::BentPlant(bend),
        retreat,
        goal,
        cache,
        terrain,
        work,
        diagnostics,
    )
}

#[allow(clippy::too_many_arguments)]
fn evaluate(
    observation: &Observation,
    scene: &TacticalScene,
    empty: &crate::cpu::forecast::scenario::ScenarioForecast,
    execution_tick: Tick,
    program: OwnProgram,
    retreat: Direction,
    goal: StrategicGoal,
    cache: &mut ScenarioCache,
    terrain: &mut TerrainCache,
    work: &mut WorkBudget,
    diagnostics: &mut Diagnostics,
) -> Result<Option<Completed>, NoPlan> {
    let program = match program {
        // A zero-length second leg reuses the admitted, canonical-deadline
        // plant commitment. Its stop tail matches the actual rollout exactly.
        OwnProgram::Plant(root) if has_observed_hazards(observation) => {
            OwnProgram::BentPlant(BendProgram {
                root,
                turn: root,
                switch_offset: 60,
                end_offset: 60,
            })
        }
        other => other,
    };
    if has_observed_hazards(observation)
        && !stationary_program_progresses(
            observation,
            scene,
            empty,
            program,
            execution_tick,
            work,
            diagnostics,
        )?
    {
        return Ok(None);
    }
    let rivals = RivalProgram::hypotheses(has_observed_hazards(observation));
    let mut branches = Vec::with_capacity(rivals.len() * 2);
    for &rival in rivals {
        for order in [MovementOrder::OwnFirst, MovementOrder::RivalFirst] {
            let Some(result) = rollout_branch(
                observation,
                scene,
                empty,
                execution_tick,
                program,
                rival,
                retreat,
                order,
                true,
                goal.target,
                cache,
                work,
                diagnostics,
            )?
            else {
                return Ok(None);
            };
            branches.push(result);
        }
    }
    let score = score(&branches, observation, goal, terrain, work)?;
    let direction = root_direction(program);
    let mut intent = Intent::moving(direction);
    if matches!(program, OwnProgram::Plant(_) | OwnProgram::BentPlant(_)) {
        intent = intent.with_manual(ManualIntent::Bomb);
    }
    let continuation = match program {
        OwnProgram::BentPlant(bend) => {
            match continuation(branches.as_slice(), scene, execution_tick, bend)? {
                Some(continuation) => Some(continuation),
                None => return Ok(None),
            }
        }
        OwnProgram::Move(_) | OwnProgram::Plant(_) => None,
    };
    Ok(Some(Completed {
        score,
        proposal: Proposal {
            intent,
            hold_ticks: HOLD_UPDATES,
            execution_tick,
        },
        continuation,
    }))
}

fn has_observed_hazards(observation: &Observation) -> bool {
    matches!(&observation.parts().bombs, BombKnowledge::Visible(bombs) if !bombs.is_empty())
        || !observation.parts().flames.is_empty()
}

pub(super) fn continuation(
    branches: &[BranchResult],
    scene: &TacticalScene,
    execution_tick: Tick,
    bend: super::program::BendProgram,
) -> Result<Option<EscapeContinuation>, NoPlan> {
    let Some(cell) = branches.first().and_then(|branch| branch.own_bomb_cell) else {
        return Ok(None);
    };
    let Some(range) = branches.first().and_then(|branch| branch.own_bomb_range) else {
        return Ok(None);
    };
    if branches.iter().any(|branch| {
        branch.own_bomb_cell != Some(cell)
            || branch.own_bomb_range != Some(range)
            || branch.own_speed_changed_during_escape
    }) {
        return Ok(None);
    }
    Ok(Some(EscapeContinuation {
        owner: scene.own.id,
        bomb_cell: cell,
        bomb_range: range,
        placed_at: execution_tick,
        started_at: execution_tick,
        root: bend.root,
        turn: bend.turn,
        switch_at: Tick(
            execution_tick
                .0
                .checked_add(u64::from(bend.switch_offset))
                .ok_or(NoPlan::UnsupportedScene)?,
        ),
        end_at: Tick(
            execution_tick
                .0
                .checked_add(u64::from(bend.end_offset))
                .ok_or(NoPlan::UnsupportedScene)?,
        ),
        retire_at: Tick(
            execution_tick
                .0
                .checked_add(222)
                .ok_or(NoPlan::UnsupportedScene)?,
        ),
        speed: scene.own.speed,
        initial_residual: scene.residual,
    }))
}
