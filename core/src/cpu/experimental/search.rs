use crate::cpu::{BombKnowledge, Intent, ManualIntent, Observation, WorkBudget};
use crate::game::{Direction, Tick};

use super::navigation::{StrategicGoal, TerrainCache};
use super::pair::MovementOrder;
use super::program::{OwnProgram, RivalProgram, retreat_direction};
use super::rollout::{
    BranchResult, ScenarioCache, build_observed_scenario, build_scenario, rollout_branch,
    rollout_observed,
};
use super::scene::TacticalScene;
use super::{Diagnostics, NoPlan, Proposal};

const HOLD_UPDATES: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Score {
    worst_terminal: u8,
    winning_hypotheses: u8,
    own_demolition: u16,
    own_upgrade: u16,
    worst_committed_progress: i64,
    safe_approach: i32,
}

#[derive(Clone, Copy)]
struct Completed {
    score: Score,
    proposal: Proposal,
}

pub(super) fn search(
    observation: &Observation,
    scene: &TacticalScene,
    execution_tick: Tick,
    work: &mut WorkBudget,
) -> (Result<Proposal, NoPlan>, Diagnostics) {
    let before = work.spent();
    let mut diagnostics = Diagnostics::default();
    let result = search_inner(observation, scene, execution_tick, work, &mut diagnostics);
    diagnostics.work_spent = work.spent() - before;
    (result, diagnostics)
}

fn search_inner(
    observation: &Observation,
    scene: &TacticalScene,
    execution_tick: Tick,
    work: &mut WorkBudget,
    diagnostics: &mut Diagnostics,
) -> Result<Proposal, NoPlan> {
    let goal = StrategicGoal::select(observation, scene, work)?;
    diagnostics.objective = goal.objective;
    diagnostics.objective_target = goal.target.and_then(crate::game::Position::cell);
    diagnostics.rival_reachable = goal.objective == super::Objective::Rival;
    if matches!(&observation.parts().bombs, BombKnowledge::Visible(bombs) if !bombs.is_empty()) {
        return search_observed(observation, scene, execution_tick, goal, work, diagnostics);
    }
    let empty = build_scenario(observation, &[], work)?;
    let retreat = retreat_direction(observation, scene.own.position, scene.rival.position, work)?;
    let programs = [
        OwnProgram::Move(Direction::North),
        OwnProgram::Move(Direction::East),
        OwnProgram::Move(Direction::South),
        OwnProgram::Move(Direction::West),
        OwnProgram::Plant(Direction::North),
        OwnProgram::Plant(Direction::East),
        OwnProgram::Plant(Direction::South),
        OwnProgram::Plant(Direction::West),
    ];
    let mut best = None;
    let mut exhausted = false;
    let mut cache = ScenarioCache::default();
    let mut terrain = TerrainCache::default();
    for program in programs {
        match evaluate(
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
    match best {
        Some(completed) => Ok(completed.proposal),
        None if exhausted => Err(NoPlan::WorkExhausted),
        None => Err(NoPlan::NoCompletedCandidate),
    }
}

fn search_observed(
    observation: &Observation,
    scene: &TacticalScene,
    execution_tick: Tick,
    goal: StrategicGoal,
    work: &mut WorkBudget,
    diagnostics: &mut Diagnostics,
) -> Result<Proposal, NoPlan> {
    let scenario = build_observed_scenario(observation, work)?;
    let mut terrain = TerrainCache::default();
    diagnostics.unsupported_branches = diagnostics.unsupported_branches.saturating_add(8);
    let mut best = None;
    let mut exhausted = false;
    'directions: for direction in [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West,
    ] {
        let mut branches = Vec::with_capacity(2);
        for order in [MovementOrder::OwnFirst, MovementOrder::RivalFirst] {
            let result = match rollout_observed(
                observation,
                scene,
                &scenario,
                execution_tick,
                direction,
                order,
                goal.target,
                work,
                diagnostics,
            ) {
                Ok(result) => result,
                Err(NoPlan::WorkExhausted) => {
                    exhausted = true;
                    break 'directions;
                }
                Err(_) => {
                    diagnostics.unsupported_branches =
                        diagnostics.unsupported_branches.saturating_add(1);
                    branches.clear();
                    break;
                }
            };
            let Some(result) = result else {
                branches.clear();
                break;
            };
            branches.push(result);
        }
        if branches.len() != 2 {
            continue;
        }
        let scored = match score(&branches, observation, goal, &mut terrain, work) {
            Ok(score) => score,
            Err(NoPlan::WorkExhausted) => {
                exhausted = true;
                diagnostics.score_exhaustions = diagnostics.score_exhaustions.saturating_add(1);
                break;
            }
            Err(error) => return Err(error),
        };
        diagnostics.completed_candidates = diagnostics.completed_candidates.saturating_add(1);
        let completed = Completed {
            score: scored,
            proposal: Proposal {
                intent: Intent::moving(direction),
                hold_ticks: HOLD_UPDATES,
                execution_tick,
            },
        };
        if best.is_none_or(|current: Completed| completed.score > current.score) {
            best = Some(completed);
        }
    }
    match best {
        Some(completed) => Ok(completed.proposal),
        None if exhausted => Err(NoPlan::WorkExhausted),
        None => Err(NoPlan::NoCompletedCandidate),
    }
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
    let mut branches = Vec::with_capacity(4);
    for rival in [RivalProgram::Continue, RivalProgram::Counter] {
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
    let direction = match program {
        OwnProgram::Move(direction) | OwnProgram::Plant(direction) => direction,
    };
    let mut intent = Intent::moving(direction);
    if matches!(program, OwnProgram::Plant(_)) {
        intent = intent.with_manual(ManualIntent::Bomb);
    }
    Ok(Some(Completed {
        score,
        proposal: Proposal {
            intent,
            hold_ticks: HOLD_UPDATES,
            execution_tick,
        },
    }))
}

pub(super) fn score(
    branches: &[BranchResult],
    observation: &Observation,
    goal: StrategicGoal,
    terrain: &mut TerrainCache,
    work: &mut WorkBudget,
) -> Result<Score, NoPlan> {
    let wins = branches.iter().filter(|branch| branch.win).count();
    let all_win = wins == branches.len();
    work.try_take(
        u32::try_from(observation.parts().actors.len()).map_err(|_| NoPlan::WorkExhausted)?,
    )
    .map_err(|_| NoPlan::WorkExhausted)?;
    let own_start = observation
        .parts()
        .actors
        .iter()
        .find_map(|actor| match actor {
            crate::cpu::ObservedActor::Visible(actor)
                if actor.seat == observation.parts().recipient =>
            {
                Some(actor.position)
            }
            _ => None,
        })
        .ok_or(NoPlan::UnsupportedScene)?;
    let mut worst_distance = 0;
    let mut worst_committed_progress = i64::MAX;
    for branch in branches {
        let target = goal.target.unwrap_or(branch.rival_endpoint);
        let initial_distance = terrain.cost(observation, own_start, target, work)?;
        let committed_distance =
            terrain.cost(observation, branch.own_committed_endpoint, target, work)?;
        worst_committed_progress = worst_committed_progress
            .min(i64::from(initial_distance) - i64::from(committed_distance));
        worst_distance =
            worst_distance.max(terrain.cost(observation, branch.own_endpoint, target, work)?);
    }
    Ok(Score {
        worst_terminal: u8::from(all_win),
        winning_hypotheses: u8::try_from(wins).unwrap_or(u8::MAX),
        own_demolition: branches.iter().map(|branch| branch.own_demolition).sum(),
        own_upgrade: branches
            .iter()
            .map(|branch| branch.own_upgrade)
            .min()
            .unwrap_or(0),
        worst_committed_progress: if worst_committed_progress == i64::MAX {
            0
        } else {
            worst_committed_progress
        },
        safe_approach: -i32::try_from(worst_distance).unwrap_or(i32::MAX),
    })
}
