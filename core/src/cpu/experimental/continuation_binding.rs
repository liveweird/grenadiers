use crate::cpu::Observation;
use crate::game::Tick;

use super::program::BendProgram;
use super::rollout::BranchResult;
use super::scene::TacticalScene;
use super::{EscapeContinuation, NoPlan};

pub(super) fn bind_plant_continuation(
    observation: &Observation,
    branches: &[BranchResult],
    scene: &TacticalScene,
    execution_tick: Tick,
    bend: BendProgram,
) -> Result<Option<EscapeContinuation>, NoPlan> {
    let Some(first) = branches.first() else {
        return Ok(None);
    };
    let (Some(cell), Some(range), Some(actual)) = (
        first.own_bomb_cell,
        first.own_bomb_range,
        first.own_bomb_detonation,
    ) else {
        return Ok(None);
    };
    if branches.iter().any(|branch| {
        branch.own_bomb_cell != Some(cell)
            || branch.own_bomb_range != Some(range)
            || branch.own_bomb_detonation != Some(actual)
            || branch.own_speed_changed_during_escape
    }) {
        return Ok(None);
    }
    let rules = crate::cpu::rules_config(observation).ok_or(NoPlan::UnsupportedScene)?;
    let canonical = Tick(
        execution_tick
            .0
            .checked_add(rules.bomb_fuse_ticks())
            .ok_or(NoPlan::UnsupportedScene)?,
    );
    let activation = Tick(
        execution_tick
            .0
            .checked_add(2)
            .ok_or(NoPlan::UnsupportedScene)?,
    );
    let switch_at = checked_offset(execution_tick, bend.switch_offset)?;
    let end_at = checked_offset(execution_tick, bend.end_offset)?;
    let early_chain = actual < canonical;
    let retire_at = Tick(
        if early_chain {
            actual.0.checked_add(rules.flame_ticks())
        } else {
            execution_tick.0.checked_add(222)
        }
        .ok_or(NoPlan::UnsupportedScene)?,
    );
    if actual <= activation || actual > canonical || end_at > actual {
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
        switch_at,
        end_at,
        retire_at,
        expected_detonation: early_chain.then_some(actual),
        observed_bomb: None,
        speed: scene.own.speed,
        initial_residual: scene.residual,
    }))
}

fn checked_offset(start: Tick, offset: u8) -> Result<Tick, NoPlan> {
    start
        .0
        .checked_add(u64::from(offset))
        .map(Tick)
        .ok_or(NoPlan::UnsupportedScene)
}
