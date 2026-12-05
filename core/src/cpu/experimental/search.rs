use crate::cpu::{BombKnowledge, ManualIntent, Observation, WorkBudget};
use crate::game::{Direction, Tick};

use super::diagnostics::requested_detonation;
use super::evaluation::{Completed, evaluate_root};
use super::navigation::{StrategicGoal, TerrainCache};
use super::program::{OwnProgram, retreat_direction};
use super::recovery::search_continuation;
use super::scenario_build::{ScenarioCache, build_owned_scenario};
use super::scene::TacticalScene;
use super::{
    Diagnostics, EscapeContinuation, NoPlan, Proposal, RenewalDiagnostic, SelectedProgramDiagnostic,
};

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
        diagnostics.renewal = match proposal {
            Ok(_) => RenewalDiagnostic::Accepted,
            Err(error) => RenewalDiagnostic::Refused(error),
        };
        if proposal.is_ok()
            && continuation.placed_at < continuation.started_at
            && let (mut cache, mut terrain) = (ScenarioCache::default(), TerrainCache::default())
            && let Ok(completed) = search_inner(
                observation,
                scene,
                execution_tick,
                false,
                false,
                &mut cache,
                &mut terrain,
                work,
                &mut diagnostics,
            )
            && completed.proposal.intent.manual == Some(ManualIntent::Bomb)
        {
            diagnostics.selected = Some(completed.selected);
            diagnostics.work_spent = work.spent() - before;
            return (Ok(completed.proposal), completed.continuation, diagnostics);
        }
        diagnostics.selected = proposal.ok().map(|proposal| {
            let requested = requested_detonation(observation, continuation);
            SelectedProgramDiagnostic::retained(proposal, continuation, requested)
        });
        diagnostics.work_spent = work.spent() - before;
        return (proposal, Some(continuation), diagnostics);
    }
    let mut cache = ScenarioCache::default();
    let mut terrain = TerrainCache::default();
    let result = search_inner(
        observation,
        scene,
        execution_tick,
        true,
        true,
        &mut cache,
        &mut terrain,
        work,
        &mut diagnostics,
    );
    diagnostics.work_spent = work.spent() - before;
    let continuation = result
        .as_ref()
        .ok()
        .and_then(|completed| completed.continuation);
    diagnostics.selected = result.as_ref().ok().map(|completed| completed.selected);
    let proposal = result.map(|completed| completed.proposal);
    (proposal, continuation, diagnostics)
}

#[allow(clippy::too_many_arguments)]
fn search_inner(
    observation: &Observation,
    scene: &TacticalScene,
    execution_tick: Tick,
    allow_recovery: bool,
    allow_approach_turn: bool,
    cache: &mut ScenarioCache,
    terrain: &mut TerrainCache,
    work: &mut WorkBudget,
    diagnostics: &mut Diagnostics,
) -> Result<Completed, NoPlan> {
    let goal = StrategicGoal::select(observation, scene, work)?;
    diagnostics.objective = goal.objective;
    diagnostics.objective_target = goal.target.and_then(crate::game::Position::cell);
    diagnostics.rival_reachable = goal.objective == super::Objective::Rival;
    let occupied = has_observed_hazards(observation);
    let empty = match build_owned_scenario(
        observation,
        &[],
        scene.origin_grace,
        scene.observed_owned_bomb,
        work,
    ) {
        Ok(scenario) => scenario,
        Err(NoPlan::UnsupportedScene)
            if occupied && allow_recovery && !scene.observed_owned_bomb =>
        {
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
    for program in programs {
        match evaluate_root(
            observation,
            scene,
            &empty,
            execution_tick,
            program,
            retreat,
            goal,
            cache,
            terrain,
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
        if exhausted {
            return Err(NoPlan::WorkExhausted);
        }
        return if allow_approach_turn {
            super::approach_turn::search_programs(
                observation,
                scene,
                &empty,
                execution_tick,
                retreat,
                goal,
                cache,
                terrain,
                work,
                diagnostics,
            )
        } else {
            Err(NoPlan::NoCompletedCandidate)
        };
    }
    match best {
        Some(completed) => Ok(completed),
        None if exhausted => Err(NoPlan::WorkExhausted),
        None if allow_approach_turn => super::approach_turn::search_programs(
            observation,
            scene,
            &empty,
            execution_tick,
            retreat,
            goal,
            cache,
            terrain,
            work,
            diagnostics,
        ),
        None => Err(NoPlan::NoCompletedCandidate),
    }
}

fn has_observed_hazards(observation: &Observation) -> bool {
    matches!(&observation.parts().bombs, BombKnowledge::Visible(bombs) if !bombs.is_empty())
        || !observation.parts().flames.is_empty()
}
