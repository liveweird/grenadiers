use grenadiers_core::{
    cpu::WorldId,
    game::{SeatId, Tick},
    protocol::v21,
};

use super::super::super::driver::Driver;
use super::{
    LaboratoryControlCost, LaboratoryProjectionCost, LeagueCase, ScheduleRecord, execution_tick,
    reactive_side::ReactiveSide, search_side::SearchSide, seat_name,
};

#[allow(clippy::too_many_arguments)]
pub(super) fn pair(
    driver: &mut Driver,
    mut search: Option<&mut SearchSide>,
    mut reactive: Option<&mut ReactiveSide>,
    case: LeagueCase,
    running_update: u64,
    physical_tick: Tick,
    schedule: &mut Vec<ScheduleRecord>,
    observations: &[grenadiers_core::cpu::Observation; 2],
    mut control_cost: Option<&mut LaboratoryControlCost>,
) -> Result<(), String> {
    if observations
        .iter()
        .any(|view| view.parts().tick != physical_tick)
    {
        return Err("league paired publication clock mismatch".to_owned());
    }
    for seat in [SeatId::One, SeatId::Two] {
        schedule.push(ScheduleRecord {
            seat: seat_name(seat),
            publication_tick: physical_tick.0,
            observed_tick: observations[seat.index()].parts().tick.0,
            earliest_mailbox_tick: execution_tick(physical_tick)?.0,
        });
    }
    let search_decision = search
        .as_mut()
        .map(|side| side.decide(&observations[case.focal_seat.index()]));
    let reactive_decision = reactive
        .as_mut()
        .map(|side| side.decide(&observations[case.reference_seat().index()]));
    if let (Some(side), Some(decision)) = (search, search_decision) {
        let phase = control_cost
            .as_mut()
            .and_then(|cost| cost.apply_mut(side.seat()));
        side.apply(driver, decision, running_update, physical_tick, phase)?;
    }
    if let (Some(side), Some(decision)) = (reactive, reactive_decision) {
        let phase = control_cost
            .as_mut()
            .and_then(|cost| cost.apply_mut(side.seat()));
        side.apply(driver, decision, running_update, physical_tick, phase)?;
    }
    Ok(())
}

pub(super) fn observations(
    driver: &Driver,
    world: WorldId,
    mut laboratory_projection: Option<&mut LaboratoryProjectionCost>,
) -> Result<[grenadiers_core::cpu::Observation; 2], String> {
    let publication = driver
        .last
        .spike_v21_cpu_publication()
        .ok_or_else(|| "league requires v21 CPU publication".to_owned())?;
    let observations = [v21::Seat::One, v21::Seat::Two].map(|seat| {
        let physical_seat = match seat {
            v21::Seat::One => SeatId::One,
            v21::Seat::Two => SeatId::Two,
            v21::Seat::Three => SeatId::Three,
            v21::Seat::Four => SeatId::Four,
        };
        let result = if let Some(cost) = laboratory_projection.as_deref_mut() {
            cost.measure(physical_seat, || {
                v21::observe_cpu_recipient(publication, seat, world)
            })
        } else {
            v21::observe_cpu_recipient(publication, seat, world)
        };
        result.map_err(|error| format!("league observation: {error:?}"))
    });
    let [one, two] = observations;
    Ok([one?, two?])
}
