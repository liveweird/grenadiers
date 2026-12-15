use crate::cpu::forecast::{ForecastLimits, ObservedHazardMemory, TickWindow, forecast};
use crate::cpu::policy::{
    MobGraphIntent, MobGraphPhase, STRATEGIC_COMMITMENT_TICKS, UtilityMemory,
};
use crate::cpu::routing::{
    CERTIFIED_MOVE_UPDATES, PoseBounds, PulseLease, PulseRequest, RouteMode, certify_lair_pulse,
    pit_clear,
};
use crate::cpu::{MobContactLease, MovementIntent, Observation, VisibleActor, WorkBudget};
use crate::game::types::TICKS_PER_SECOND;
use crate::game::{Direction, Position, Tick};

use super::mob_graph_geometry::{
    GraphWaypoint, bend_graph_egress, initial_graph_egress, waypoint_is_walkable,
};
use super::mob_graph_stopped_corridor::{
    perpendicular_graph_egress, stopped_corridor_graph_egress,
};
use super::{LairSurvivalPlan, MAX_PLAN_AGE_TICKS, PlantEscapeOrigin, compatibility};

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

#[derive(Clone, Copy, PartialEq, Eq)]
enum GraphEgressSelector {
    MovingBranch,
    MovingBranchAndStoppedOneTurn,
}

#[allow(clippy::too_many_arguments)]
fn prefer_graph_egress_with_selector(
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
    let selected = proof(
        observation,
        history,
        actor,
        settled_stop_tick,
        next,
        &mut extra,
    );
    if work.try_take(extra.spent()).is_err() {
        return plan;
    }
    let Some((lease, contact)) = selected else {
        return plan;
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
    if baseline == MovementIntent::Stop
        && selector == GraphEgressSelector::MovingBranchAndStoppedOneTurn
    {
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

fn proof(
    observation: &Observation,
    history: &ObservedHazardMemory,
    actor: &VisibleActor,
    settled_stop_tick: Tick,
    next: MobGraphIntent,
    work: &mut WorkBudget,
) -> Option<(PulseLease, MobContactLease)> {
    let parts = observation.parts();
    let target = Position::center(next.waypoint);
    let tolerance = parts.rules.settings.turn_assist_units().cast_unsigned();
    let along = match next.direction {
        Direction::North | Direction::South => actor.position.y.abs_diff(target.y),
        Direction::East | Direction::West => actor.position.x.abs_diff(target.x),
    };
    let maximum_step =
        u32::from(actor.speed.units_per_second()).div_ceil(u32::from(TICKS_PER_SECOND));
    let hold = u8::try_from(
        (along.checked_add(tolerance)? / maximum_step).clamp(1, u32::from(CERTIFIED_MOVE_UPDATES)),
    )
    .ok()?;
    let end = parts.tick.0.checked_add(MAX_PLAN_AGE_TICKS + 2)?;
    let until = end.checked_add(u64::from(hold) + 9)?;
    let hazards = forecast(observation, history, None, ForecastLimits::default(), work).ok()?;
    let request = PulseRequest {
        movement: MovementIntent::Direction(next.direction),
        hold_ticks: hold,
        start_window: TickWindow {
            start: Tick(parts.tick.0.checked_add(1)?),
            end: Tick(end),
        },
        stopped_safe_until: Tick(until),
        mode: RouteMode::CertifiedOnly,
        settled_stop_tick,
    };
    let (lease, contact) = certify_lair_pulse(observation, &hazards, request, work).ok()?;
    let endpoint = lease.pose_after(hold);
    if leaving_entry_phase(next.phase) && bounds_overlap_cell(endpoint, next.entry_cell) {
        let extended_until = Tick(
            request
                .stopped_safe_until
                .0
                .checked_add(crate::cpu::routing::STOPPED_PUBLICATION_TICKS)?,
        );
        certify_lair_pulse(
            observation,
            &hazards,
            PulseRequest {
                stopped_safe_until: extended_until,
                ..request
            },
            work,
        )
        .ok()?;
    }
    // Both pose bounds can need the two possible axis orderings of a turn.
    work.try_take(u32::try_from(parts.actors.len().checked_mul(8)?).ok()?)
        .ok()?;
    if !pit_clear(observation, &lease, work).ok()?
        || !compatibility::visible_rivals_allow_bounds(observation, actor.position, endpoint)
        || !bounds_advance(endpoint, actor.position, target)
    {
        return None;
    }
    Some((lease, contact))
}

fn leaving_entry_phase(phase: MobGraphPhase) -> bool {
    matches!(
        phase,
        MobGraphPhase::LeaveBranch | MobGraphPhase::LeaveStoppedCorridor
    )
}

fn bounds_overlap_cell(bounds: PoseBounds, cell: crate::game::CellId) -> bool {
    rectangle_overlaps_cell(bounds.min(), bounds.max(), cell)
}

fn rectangle_overlaps_cell(min: Position, max: Position, cell: crate::game::CellId) -> bool {
    let units = crate::game::types::UNITS_PER_CELL;
    let left = i32::from(cell.column) * units;
    let top = i32::from(cell.row) * units;
    let right = left + units - 1;
    let bottom = top + units - 1;
    min.x <= right && max.x >= left && min.y <= bottom && max.y >= top
}

fn bounds_advance(endpoint: PoseBounds, previous: Position, target: Position) -> bool {
    let min = endpoint.min();
    let max = endpoint.max();
    let prior_distance = distance(previous, target);
    [
        min,
        max,
        Position { x: min.x, y: max.y },
        Position { x: max.x, y: min.y },
    ]
    .into_iter()
    .all(|position| distance(position, target) < prior_distance)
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
