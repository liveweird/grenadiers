use crate::cpu::{BombKnowledge, Intent, Observation, ObservedBombTrigger, WorkBudget};
use crate::game::{Direction, Tick};

use super::navigation::{StrategicGoal, TerrainCache};
use super::pair::MovementOrder;
use super::program::{BendProgram, RivalProgram, alignment_programs, bend_program};
use super::recovery::{
    build_observed_scenario, rollout_observed, stationary_commitment_progresses,
};
use super::scene::TacticalScene;
use super::scoring::score;
use super::search::Completed;
use super::{Diagnostics, EscapeContinuation, NoPlan, Proposal};
const HOLD_UPDATES: u8 = 3;

#[derive(Clone, Copy)]
struct HazardAnchor {
    owner: crate::game::EntityId,
    cell: crate::game::CellId,
    range: u16,
    placed_at: Tick,
    remaining: u64,
    flame_tail: u64,
    retain: bool,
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
            let continuation =
                continuation(observation, scene, execution_tick, direction, bend, anchor)?;
            let completed = match complete_candidate(
                observation,
                scene,
                scenario,
                continuation,
                execution_tick,
                direction,
                anchor.retain,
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
            let candidate = continuation(
                observation,
                scene,
                execution_tick,
                bend.root,
                Some(bend),
                anchor,
            )?;
            match complete_candidate(
                observation,
                scene,
                scenario,
                candidate,
                execution_tick,
                bend.root,
                anchor.retain,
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
    Ok(Some(Completed {
        score: scored,
        proposal: Proposal {
            intent: Intent::moving(direction),
            hold_ticks: HOLD_UPDATES,
            execution_tick,
        },
        continuation: retain.then_some(continuation),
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
    observation: &Observation,
    scene: &TacticalScene,
    execution_tick: Tick,
    direction: Direction,
    bend: Option<BendProgram>,
    anchor: HazardAnchor,
) -> Result<EscapeContinuation, NoPlan> {
    let retire_at = Tick(
        observation
            .parts()
            .tick
            .0
            .checked_add(anchor.remaining)
            .and_then(|tick| tick.checked_add(anchor.flame_tail))
            .ok_or(NoPlan::UnsupportedScene)?,
    );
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
        observed_bomb: None,
        speed: scene.own.speed,
        initial_residual: scene.residual,
    })
}

fn hazard_anchor(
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
    let bomb = bombs
        .iter()
        .filter_map(|bomb| match bomb.trigger {
            ObservedBombTrigger::Timed {
                remaining_ticks,
                paused: false,
            } => Some((remaining_ticks, bomb)),
            _ => None,
        })
        .min_by_key(|(remaining, bomb)| (*remaining, bomb.id))
        .map(|(_, bomb)| bomb);
    if let Some(bomb) = bomb {
        let ObservedBombTrigger::Timed {
            remaining_ticks, ..
        } = bomb.trigger
        else {
            unreachable!("filtered timed bomb")
        };
        Ok(HazardAnchor {
            owner: bomb.owner,
            cell: bomb.cell,
            range: bomb.range,
            placed_at: bomb.placed_at,
            remaining: u64::from(remaining_ticks),
            flame_tail: crate::cpu::rules_config(observation)
                .ok_or(NoPlan::UnsupportedScene)?
                .flame_ticks(),
            retain: true,
        })
    } else {
        let flame = observation
            .parts()
            .flames
            .iter()
            .max_by_key(|flame| flame.remaining_ticks)
            .ok_or(NoPlan::UnsupportedScene)?;
        Ok(HazardAnchor {
            owner: scene.own.id,
            cell: flame.cell,
            range: 0,
            placed_at: execution_tick,
            remaining: u64::from(flame.remaining_ticks),
            flame_tail: 0,
            retain: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::cpu::{ObservedFlame, WorkBudget};
    use crate::game::{CellId, Tick};

    use super::super::TacticalScene;
    use super::super::tests::{confirmed_history, observation, rebuild};
    use super::hazard_anchor;
    use crate::cpu::experimental::NoPlan;

    #[test]
    fn hazard_anchor_charges_each_public_hazard_before_selection() {
        let mut parts = observation(20).into_parts();
        parts.flames = vec![
            ObservedFlame {
                cell: CellId::new(3, 3),
                remaining_ticks: 10,
            },
            ObservedFlame {
                cell: CellId::new(4, 3),
                remaining_ticks: 20,
            },
        ];
        let observed = rebuild(parts);
        let scene = TacticalScene::new(
            &observed,
            &confirmed_history(&observed),
            &mut WorkBudget::new(100),
        )
        .unwrap();

        assert!(matches!(
            hazard_anchor(&observed, &scene, Tick(21), &mut WorkBudget::new(1)),
            Err(NoPlan::WorkExhausted)
        ));
        let mut exact = WorkBudget::new(2);
        let anchor = hazard_anchor(&observed, &scene, Tick(21), &mut exact).unwrap();
        assert_eq!(exact.spent(), 2);
        assert_eq!(anchor.cell, CellId::new(4, 3));
        assert_eq!(anchor.remaining, 20);
    }
}
