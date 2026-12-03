use super::Mob;
use crate::game::geometry::{MovementSegment, MovementTrace};
use crate::game::types::Position;

pub(crate) fn traces_contact_actor(traces: &[MovementTrace], actor: Position) -> bool {
    traces.iter().any(|trace| {
        trace
            .segments()
            .any(|segment| crate::game::stationary_contact_entry(segment, actor))
    })
}

pub(crate) fn actor_trace_contacts_mobs(trace: &MovementTrace, mobs: &[Mob]) -> bool {
    mobs.iter().any(|mob| {
        trace
            .segments()
            .any(|segment| crate::game::stationary_contact_entry(segment, mob.position))
    })
}

pub(crate) fn actor_segment_contacts_mobs(segment: MovementSegment, mobs: &[Mob]) -> bool {
    mobs.iter()
        .any(|mob| crate::game::stationary_sweep_contact(segment, mob.position))
}

pub(crate) fn actor_position_contacts_mobs(position: Position, mobs: &[Mob]) -> bool {
    mobs.iter().any(|mob| {
        (i64::from(position.x) - i64::from(mob.position.x)).abs()
            < i64::from(crate::game::types::HALF_FOOTPRINT) * 2
            && (i64::from(position.y) - i64::from(mob.position.y)).abs()
                < i64::from(crate::game::types::HALF_FOOTPRINT) * 2
    })
}
