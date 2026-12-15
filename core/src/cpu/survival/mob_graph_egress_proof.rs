use crate::cpu::forecast::{ForecastLimits, ObservedHazardMemory, TickWindow, forecast};
use crate::cpu::policy::{MobGraphIntent, MobGraphPhase};
use crate::cpu::routing::{
    CERTIFIED_MOVE_UPDATES, PoseBounds, PulseLease, PulseRequest, RouteMode, certify_lair_pulse,
    pit_clear,
};
use crate::cpu::{MobContactLease, MovementIntent, Observation, VisibleActor, WorkBudget};
use crate::game::types::TICKS_PER_SECOND;
use crate::game::{Direction, Position, Tick};

use super::{MAX_PLAN_AGE_TICKS, compatibility};

pub(super) fn certify_graph_egress(
    observation: &Observation,
    history: &ObservedHazardMemory,
    actor: &VisibleActor,
    settled_stop_tick: Tick,
    next: MobGraphIntent,
    retry_shorter: bool,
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
    let hazards = forecast(observation, history, None, ForecastLimits::default(), work).ok()?;
    let mut candidate = hold;
    loop {
        if let Some(selected) = certify_hold(
            observation,
            &hazards,
            actor,
            settled_stop_tick,
            next,
            target,
            end,
            candidate,
            work,
        ) {
            return Some(selected);
        }
        let Some(shorter) = next_shorter_hold(candidate, retry_shorter) else {
            return None;
        };
        candidate = shorter;
    }
}

const fn next_shorter_hold(current: u8, retry_shorter: bool) -> Option<u8> {
    if retry_shorter && current > 1 {
        Some(current - 1)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::next_shorter_hold;

    #[test]
    fn shorter_retry_is_descending_bounded_and_opt_in() {
        assert_eq!(next_shorter_hold(12, false), None);
        let mut holds = Vec::new();
        let mut candidate = 12;
        holds.push(candidate);
        while let Some(shorter) = next_shorter_hold(candidate, true) {
            holds.push(shorter);
            candidate = shorter;
        }
        assert_eq!(holds, (1..=12).rev().collect::<Vec<_>>());
        assert_eq!(next_shorter_hold(1, true), None);
    }
}

#[allow(clippy::too_many_arguments)]
fn certify_hold(
    observation: &Observation,
    hazards: &crate::cpu::forecast::HazardForecast,
    actor: &VisibleActor,
    settled_stop_tick: Tick,
    next: MobGraphIntent,
    target: Position,
    end: u64,
    hold: u8,
    work: &mut WorkBudget,
) -> Option<(PulseLease, MobContactLease)> {
    let request = PulseRequest {
        movement: MovementIntent::Direction(next.direction),
        hold_ticks: hold,
        start_window: TickWindow {
            start: Tick(observation.parts().tick.0.checked_add(1)?),
            end: Tick(end),
        },
        stopped_safe_until: Tick(end.checked_add(u64::from(hold) + 9)?),
        mode: RouteMode::CertifiedOnly,
        settled_stop_tick,
    };
    let (lease, contact) = certify_lair_pulse(observation, hazards, request, work).ok()?;
    let endpoint = lease.pose_after(hold);
    if leaving_entry_phase(next.phase) && bounds_overlap_cell(endpoint, next.entry_cell) {
        certify_lair_pulse(
            observation,
            hazards,
            PulseRequest {
                stopped_safe_until: Tick(
                    request
                        .stopped_safe_until
                        .0
                        .checked_add(crate::cpu::routing::STOPPED_PUBLICATION_TICKS)?,
                ),
                ..request
            },
            work,
        )
        .ok()?;
    }
    // Both pose bounds can need the two possible axis orderings of a turn.
    work.try_take(u32::try_from(observation.parts().actors.len().checked_mul(8)?).ok()?)
        .ok()?;
    (pit_clear(observation, &lease, work).ok()?
        && compatibility::visible_rivals_allow_bounds(observation, actor.position, endpoint)
        && bounds_advance(endpoint, actor.position, target))
    .then_some((lease, contact))
}

fn leaving_entry_phase(phase: MobGraphPhase) -> bool {
    matches!(
        phase,
        MobGraphPhase::LeaveBranch | MobGraphPhase::LeaveStoppedCorridor
    )
}

fn bounds_overlap_cell(bounds: PoseBounds, cell: crate::game::CellId) -> bool {
    let units = crate::game::types::UNITS_PER_CELL;
    let left = i32::from(cell.column) * units;
    let top = i32::from(cell.row) * units;
    let right = left + units - 1;
    let bottom = top + units - 1;
    bounds.min().x <= right
        && bounds.max().x >= left
        && bounds.min().y <= bottom
        && bounds.max().y >= top
}

fn bounds_advance(endpoint: PoseBounds, previous: Position, target: Position) -> bool {
    let min = endpoint.min();
    let max = endpoint.max();
    let prior = distance(previous, target);
    [
        min,
        max,
        Position { x: min.x, y: max.y },
        Position { x: max.x, y: min.y },
    ]
    .into_iter()
    .all(|position| distance(position, target) < prior)
}

fn distance(left: Position, right: Position) -> u32 {
    left.x
        .abs_diff(right.x)
        .saturating_add(left.y.abs_diff(right.y))
}
