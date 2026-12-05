use crate::cpu::{BombKnowledge, Intent, ManualIntent, Observation, WorkBudget};
use crate::game::{Direction, Tick};

use super::continuation_binding::bind_plant_continuation;
use super::long_escape::long_straight_program;
use super::navigation::{StrategicGoal, TerrainCache};
use super::pair::MovementOrder;
use super::program::{BendProgram, OwnProgram, RivalProgram, bend_program, root_direction};
use super::recovery::stationary_program_progresses;
use super::rollout::rollout_branch;
use super::scenario_build::ScenarioCache;
use super::scene::TacticalScene;
use super::scoring::{Score, score};
use super::{Diagnostics, EscapeContinuation, NoPlan, Proposal, SelectedProgramDiagnostic};

const HOLD_UPDATES: u8 = 3;

#[derive(Clone, Copy)]
pub(super) struct Completed {
    pub(super) score: Score,
    pub(super) proposal: Proposal,
    pub(super) continuation: Option<EscapeContinuation>,
    pub(super) selected: SelectedProgramDiagnostic,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn evaluate_root(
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
    if let Some(bend) = bend_program(observation, scene, root, work)?
        && let Some(completed) = evaluate(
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
        )?
    {
        return Ok(Some(completed));
    }
    let Some(long) = long_straight_program(observation, scene, root, work)? else {
        return Ok(None);
    };
    evaluate(
        observation,
        scene,
        empty,
        execution_tick,
        OwnProgram::BentPlant(long),
        retreat,
        goal,
        cache,
        terrain,
        work,
        diagnostics,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn evaluate(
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
    if (has_observed_hazards(observation) || matches!(program, OwnProgram::BentMove(_)))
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
    if matches!(program, OwnProgram::BentMove(_))
        && !all_bent_move_prefixes_progress(&branches, scene.own.position)
    {
        return Ok(None);
    }
    let score = score(&branches, observation, goal, terrain, work)?;
    let direction = root_direction(program);
    let movement = match program {
        OwnProgram::BentMove(_) => super::program::own_intent(program, 0, None),
        _ => crate::cpu::MovementIntent::Direction(direction),
    };
    let mut intent = Intent {
        movement,
        manual: None,
    };
    if matches!(program, OwnProgram::Plant(_) | OwnProgram::BentPlant(_)) {
        intent = intent.with_manual(ManualIntent::Bomb);
    }
    let continuation = match program {
        OwnProgram::BentPlant(bend) => match bind_plant_continuation(
            observation,
            branches.as_slice(),
            scene,
            execution_tick,
            bend,
        )? {
            Some(continuation) => Some(continuation),
            None => return Ok(None),
        },
        OwnProgram::Move(_) | OwnProgram::BentMove(_) | OwnProgram::Plant(_) => None,
    };
    let proposal = Proposal {
        intent,
        hold_ticks: HOLD_UPDATES,
        execution_tick,
    };
    let selected = SelectedProgramDiagnostic::fresh_for(
        observation,
        proposal,
        program,
        &branches,
        continuation,
        scene.own.id,
    )?;
    Ok(Some(Completed {
        score,
        proposal,
        continuation,
        selected,
    }))
}

pub(super) fn all_bent_move_prefixes_progress(
    branches: &[super::rollout::BranchResult],
    start: crate::game::Position,
) -> bool {
    branches
        .iter()
        .all(|branch| branch.own_committed_endpoint != start)
}

fn has_observed_hazards(observation: &Observation) -> bool {
    matches!(&observation.parts().bombs, BombKnowledge::Visible(bombs) if !bombs.is_empty())
        || !observation.parts().flames.is_empty()
}
