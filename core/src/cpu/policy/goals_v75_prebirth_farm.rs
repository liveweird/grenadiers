use crate::cpu::lair_contact::MobContactEnvelope;
use crate::cpu::{Observation, ObservedRespawnLairs, VisibleActor, WorkBudget};
use crate::game::{Position, Tick};

use super::Candidate;
use crate::cpu::policy::{StrategicObjectiveKind, StrategicTarget};

const MAX_EXTRA_WORK: u32 = 4_096;

pub(super) fn prefer_safer_fresh_farm(
    observation: &Observation,
    actor: &VisibleActor,
    baseline: Candidate,
    candidates: &[Candidate],
    excluded: Option<StrategicTarget>,
    work: &mut WorkBudget,
) -> Candidate {
    let mut child = WorkBudget::new(work.remaining().min(MAX_EXTRA_WORK));
    let selected = select(
        observation,
        actor,
        baseline,
        candidates,
        excluded,
        &mut child,
    );
    if work.try_take(child.spent()).is_ok() {
        selected.unwrap_or(baseline)
    } else {
        baseline
    }
}

fn select(
    observation: &Observation,
    actor: &VisibleActor,
    baseline: Candidate,
    candidates: &[Candidate],
    excluded: Option<StrategicTarget>,
    work: &mut WorkBudget,
) -> Option<Candidate> {
    if baseline.objective != StrategicObjectiveKind::Farm {
        return None;
    }
    let lairs = observation.respawn_lairs()?;
    if !charge_empty_lairs(lairs, work)? {
        return None;
    }
    let tick = observation.parts().tick;
    let execution = Tick(tick.0.checked_add(7)?);
    let rules = crate::cpu::rules_config(observation)?;
    let (_, fuse) =
        crate::cpu::routing::derive_bomb_modifiers(actor, tick, execution, rules).ok()?;
    let horizon = Tick(tick.0.checked_add(fuse)?);
    if !has_imminent_birth(lairs, horizon) {
        return None;
    }
    let envelope = MobContactEnvelope::new(observation, work).ok()?;
    select_safer_farm(baseline, candidates, excluded, work, |candidate, work| {
        envelope
            .stationary_is_clear_until(Position::center(candidate.approach), horizon, work)
            .ok()
    })
}

fn charge_empty_lairs(lairs: &ObservedRespawnLairs, work: &mut WorkBudget) -> Option<bool> {
    if !lairs.mobs().is_empty() {
        return Some(false);
    }
    work.try_take(u32::try_from(lairs.lairs().len()).ok()?)
        .ok()?;
    Some(true)
}

fn has_imminent_birth(lairs: &ObservedRespawnLairs, horizon: Tick) -> bool {
    lairs
        .lairs()
        .iter()
        .any(|lair| lair.next_spawn_at.is_some_and(|spawn| spawn <= horizon))
}

fn select_safer_farm(
    baseline: Candidate,
    candidates: &[Candidate],
    excluded: Option<StrategicTarget>,
    work: &mut WorkBudget,
    mut clear: impl FnMut(Candidate, &mut WorkBudget) -> Option<bool>,
) -> Option<Candidate> {
    if clear(baseline, work)? {
        return None;
    }
    for candidate in candidates.iter().copied() {
        work.try_take(1).ok()?;
        if candidate.objective == StrategicObjectiveKind::Farm
            && candidate.target != baseline.target
            && excluded != Some(candidate.target)
            && clear(candidate, work)?
        {
            return Some(candidate);
        }
    }
    None
}

#[cfg(test)]
#[path = "goals_v75_prebirth_farm_tests.rs"]
mod tests;
