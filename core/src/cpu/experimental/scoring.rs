use crate::cpu::{Observation, WorkBudget};

use super::navigation::{StrategicGoal, TerrainCache};
use super::rollout::BranchResult;
use super::{NoPlan, Objective};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Score {
    worst_terminal: u8,
    winning_hypotheses: u8,
    pickup_prefix_progresses: bool,
    own_demolition: u16,
    own_upgrade: u16,
    worst_committed_progress: i64,
    safe_approach: i32,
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
        pickup_prefix_progresses: goal.objective == Objective::Pickup
            && worst_committed_progress > 0,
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

#[cfg(test)]
impl Score {
    pub(super) const fn components(self) -> (u8, u8, bool, u16, u16, i64) {
        (
            self.worst_terminal,
            self.winning_hypotheses,
            self.pickup_prefix_progresses,
            self.own_demolition,
            self.own_upgrade,
            self.worst_committed_progress,
        )
    }
}
