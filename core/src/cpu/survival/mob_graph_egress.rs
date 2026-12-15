use crate::cpu::MovementIntent;
use crate::cpu::forecast::ObservedHazardMemory;
use crate::cpu::policy::{
    MobGraphIntent, MobGraphPhase, STRATEGIC_COMMITMENT_TICKS, UtilityMemory,
};
use crate::cpu::{Observation, VisibleActor, WorkBudget};
use crate::game::{Position, Tick};

use super::mob_graph_egress_proof::certify_graph_egress;
use super::mob_graph_egress_selector::GraphEgressSelector;
use super::mob_graph_geometry::{
    GraphWaypoint, bend_graph_egress, initial_graph_egress, waypoint_is_walkable,
};
use super::mob_graph_junction_sightline::select_junction_sightline;
use super::mob_graph_stopped_corridor::{
    perpendicular_graph_egress, stopped_corridor_graph_egress,
};
use super::{LairSurvivalPlan, PlantEscapeOrigin, compatibility};

const MAX_EXTRA_WORK: u32 = 16_384;

#[allow(clippy::too_many_arguments)]
pub(super) fn prefer_graph_egress(
    observation: &Observation,
    memory: &UtilityMemory,
    history: &ObservedHazardMemory,
    settled_stop_tick: Tick,
    origin: Option<&PlantEscapeOrigin>,
    plan: LairSurvivalPlan,
    work: &mut WorkBudget,
) -> LairSurvivalPlan {
    prefer_graph_egress_with_selector(
        observation,
        memory,
        history,
        settled_stop_tick,
        origin,
        plan,
        work,
        GraphEgressSelector::MovingBranch,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn prefer_stopped_corridor_egress(
    observation: &Observation,
    memory: &UtilityMemory,
    history: &ObservedHazardMemory,
    settled_stop_tick: Tick,
    origin: Option<&PlantEscapeOrigin>,
    plan: LairSurvivalPlan,
    work: &mut WorkBudget,
) -> LairSurvivalPlan {
    prefer_graph_egress_with_selector(
        observation,
        memory,
        history,
        settled_stop_tick,
        origin,
        plan,
        work,
        GraphEgressSelector::MovingBranchAndStoppedOneTurn,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn prefer_retained_stopped_corridor_egress(
    observation: &Observation,
    memory: &UtilityMemory,
    history: &ObservedHazardMemory,
    settled_stop_tick: Tick,
    origin: Option<&PlantEscapeOrigin>,
    plan: LairSurvivalPlan,
    work: &mut WorkBudget,
) -> LairSurvivalPlan {
    prefer_graph_egress_with_selector(
        observation,
        memory,
        history,
        settled_stop_tick,
        origin,
        plan,
        work,
        GraphEgressSelector::RetainedStoppedOneTurn,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn prefer_graph_egress_with_selector(
    observation: &Observation,
    memory: &UtilityMemory,
    history: &ObservedHazardMemory,
    settled_stop_tick: Tick,
    origin: Option<&PlantEscapeOrigin>,
    mut plan: LairSurvivalPlan,
    work: &mut WorkBudget,
    selector: GraphEgressSelector,
) -> LairSurvivalPlan {
    if observation.parts().rules.version != 10 {
        return plan;
    }
    let completed = memory.mob_graph_intent().filter(|intent| {
        intent.phase == MobGraphPhase::Completed && mob_remains(observation, intent, work)
    });
    plan.survival.control.next_memory = plan
        .survival
        .control
        .next_memory
        .with_mob_graph_intent(completed);
    if origin.is_some()
        || plan.survival.control.intent.manual.is_some()
        || plan.survival.execution.is_some()
    {
        return plan;
    }
    let Some(actor) = compatibility::actor(observation)
        .filter(|actor| actor.alive && !actor.voluntary_actions_frozen)
    else {
        return plan;
    };
    let mut extra = WorkBudget::new(work.remaining().min(MAX_EXTRA_WORK));
    if selector.selects_junction_sightline()
        && memory
            .mob_graph_intent()
            .is_none_or(|intent| intent.phase == MobGraphPhase::Completed)
    {
        let selected = select_junction_sightline(
            observation,
            actor,
            completed,
            plan.survival.control.intent.movement,
            history,
            settled_stop_tick,
            &mut extra,
        );
        if let Some((next, lease, contact)) = selected
            && work.try_take(extra.spent()).is_ok()
        {
            plan.survival.control.intent.movement = MovementIntent::Direction(next.direction);
            plan.survival.control.hold_ticks = lease.hold_ticks();
            plan.survival.control.next_memory = plan
                .survival
                .control
                .next_memory
                .with_mob_graph_intent(Some(next));
            plan.survival.lease = Some(lease);
            plan.contact = Some(contact);
            return plan;
        }
    }
    let next = waypoint(
        observation,
        actor,
        memory,
        completed,
        plan.survival.control.intent.movement,
        &mut extra,
        selector,
    );
    let Some(next) = next else {
        let _ = work.try_take(extra.spent());
        return plan;
    };
    if next.phase == MobGraphPhase::Completed {
        let _ = work.try_take(extra.spent());
        plan.survival.control.next_memory = plan
            .survival
            .control
            .next_memory
            .with_mob_graph_intent(Some(next));
        return plan;
    }
    let retry_shorter = selector.retries_retained_guidance(next);
    let selected = certify_graph_egress(
        observation,
        history,
        actor,
        settled_stop_tick,
        next,
        retry_shorter,
        &mut extra,
    );
    if work.try_take(extra.spent()).is_err() {
        return plan;
    }
    let Some((lease, contact)) = selected else {
        return plan;
    };
    let next = MobGraphIntent {
        retry_shorter_after_invalidation: false,
        ..next
    };
    plan.survival.control.intent.movement = MovementIntent::Direction(next.direction);
    plan.survival.control.hold_ticks = lease.hold_ticks();
    plan.survival.control.next_memory = plan
        .survival
        .control
        .next_memory
        .with_mob_graph_intent(Some(next));
    plan.survival.lease = Some(lease);
    plan.contact = Some(contact);
    plan
}

fn waypoint(
    observation: &Observation,
    actor: &VisibleActor,
    memory: &UtilityMemory,
    completed: Option<MobGraphIntent>,
    baseline: MovementIntent,
    work: &mut WorkBudget,
    selector: GraphEgressSelector,
) -> Option<MobGraphIntent> {
    let tick = observation.parts().tick;
    let cell = actor.position.cell()?;
    if let Some(active) = memory
        .mob_graph_intent()
        .filter(|intent| intent.phase != MobGraphPhase::Completed)
    {
        if selector == GraphEgressSelector::MovingBranch
            && matches!(
                active.phase,
                MobGraphPhase::LeaveStoppedCorridor | MobGraphPhase::ReachStoppedShelter
            )
        {
            return None;
        }
        if active.expires <= tick {
            return None;
        }
        if selector.retains_guidance()
            && active.retry_shorter_after_invalidation
            && !retained_mob_remains(observation, &active, work)
        {
            return None;
        }
        let target = Position::center(active.waypoint);
        let tolerance = observation
            .parts()
            .rules
            .settings
            .turn_assist_units()
            .cast_unsigned();
        if at_waypoint(actor.position, target, tolerance) {
            if matches!(
                active.phase,
                MobGraphPhase::ReachShelter | MobGraphPhase::ReachStoppedShelter
            ) {
                return Some(MobGraphIntent {
                    phase: MobGraphPhase::Completed,
                    ..active
                });
            }
            let (phase, bend) = if active.phase == MobGraphPhase::LeaveStoppedCorridor {
                (
                    MobGraphPhase::ReachStoppedShelter,
                    perpendicular_graph_egress(observation, cell, active.direction, work)?,
                )
            } else {
                (
                    MobGraphPhase::ReachShelter,
                    bend_graph_egress(observation, cell, active.direction, work)?,
                )
            };
            return Some(MobGraphIntent {
                phase,
                waypoint: bend.cell,
                direction: bend.direction,
                last_position: actor.position,
                retry_shorter_after_invalidation: false,
                ..active
            });
        }
        if distance(actor.position, target) >= distance(active.last_position, target) {
            return None;
        }
        let leg = GraphWaypoint {
            direction: active.direction,
            cell: active.waypoint,
        };
        return waypoint_is_walkable(observation, cell, leg, work).then_some(MobGraphIntent {
            last_position: actor.position,
            ..active
        });
    }
    if baseline == MovementIntent::Stop && selector.permits_stopped_one_turn() {
        let first = stopped_corridor_graph_egress(observation, actor, work)?;
        if completed.is_some_and(|intent| completed_rejects_stopped(intent, cell, first)) {
            return None;
        }
        return Some(MobGraphIntent {
            phase: MobGraphPhase::LeaveStoppedCorridor,
            waypoint: first.waypoint.cell,
            direction: first.waypoint.direction,
            entry_cell: cell,
            rejected_direction: first.waypoint.direction,
            mob: first.mob,
            expires: Tick(tick.0.checked_add(STRATEGIC_COMMITMENT_TICKS)?),
            last_position: actor.position,
            retry_shorter_after_invalidation: false,
        });
    }
    let MovementIntent::Direction(baseline) = baseline else {
        return None;
    };
    if completed
        .is_some_and(|intent| intent.entry_cell == cell && intent.rejected_direction == baseline)
    {
        return None;
    }
    let first = initial_graph_egress(observation, actor, baseline, work)?;
    Some(MobGraphIntent {
        phase: MobGraphPhase::LeaveBranch,
        waypoint: first.waypoint.cell,
        direction: first.waypoint.direction,
        entry_cell: cell,
        rejected_direction: baseline,
        mob: first.mob,
        expires: Tick(tick.0.checked_add(STRATEGIC_COMMITMENT_TICKS)?),
        last_position: actor.position,
        retry_shorter_after_invalidation: false,
    })
}

fn completed_rejects_stopped(
    completed: MobGraphIntent,
    entry: crate::game::CellId,
    first: super::mob_graph_geometry::GraphPursuit,
) -> bool {
    completed.entry_cell == entry
        && completed.mob == first.mob
        && completed.rejected_direction == first.waypoint.direction
}

fn mob_remains(observation: &Observation, intent: &MobGraphIntent, work: &mut WorkBudget) -> bool {
    observation.respawn_lairs().is_some_and(|lairs| {
        let scan_paid = u32::try_from(lairs.mobs().len())
            .ok()
            .is_some_and(|count| work.try_take(count).is_ok());
        !scan_paid || lairs.mobs().iter().any(|mob| mob.id == intent.mob)
    })
}

fn retained_mob_remains(
    observation: &Observation,
    intent: &MobGraphIntent,
    work: &mut WorkBudget,
) -> bool {
    let Some(lairs) = observation.respawn_lairs() else {
        return false;
    };
    let Some(count) = u32::try_from(lairs.mobs().len()).ok() else {
        return false;
    };
    work.try_take(count).is_ok() && lairs.mobs().iter().any(|mob| mob.id == intent.mob)
}

#[cfg(test)]
fn leaving_entry_phase(phase: MobGraphPhase) -> bool {
    matches!(
        phase,
        MobGraphPhase::LeaveBranch | MobGraphPhase::LeaveStoppedCorridor
    )
}

#[cfg(test)]
fn rectangle_overlaps_cell(min: Position, max: Position, cell: crate::game::CellId) -> bool {
    let units = crate::game::types::UNITS_PER_CELL;
    let left = i32::from(cell.column) * units;
    let top = i32::from(cell.row) * units;
    let right = left + units - 1;
    let bottom = top + units - 1;
    min.x <= right && max.x >= left && min.y <= bottom && max.y >= top
}

fn at_waypoint(position: Position, target: Position, tolerance: u32) -> bool {
    position.x.abs_diff(target.x) <= tolerance && position.y.abs_diff(target.y) <= tolerance
}

fn distance(left: Position, right: Position) -> u32 {
    left.x
        .abs_diff(right.x)
        .saturating_add(left.y.abs_diff(right.y))
}

#[cfg(test)]
#[path = "mob_graph_egress_tests.rs"]
mod tests;
