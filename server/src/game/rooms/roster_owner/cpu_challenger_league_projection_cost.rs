use std::time::Instant;

use grenadiers_core::game::SeatId;
use serde::Serialize;

use super::{LeagueCase, seat_name};
use crate::game::rooms::roster_owner::driver::authentic_cost::PhaseProjectionCost;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct LaboratorySeatProjectionCost {
    pub seat: &'static str,
    pub controller_identity: &'static str,
    pub setup: PhaseProjectionCost,
    pub running: PhaseProjectionCost,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct LaboratoryProjectionCost {
    pub scope: &'static str,
    pub complete_controller_compute: bool,
    pub memory: &'static str,
    pub resource_acceptance: &'static str,
    pub seats: Vec<LaboratorySeatProjectionCost>,
}

impl LaboratoryProjectionCost {
    pub(super) fn new(case: LeagueCase, search: bool, reactive: bool) -> Option<Self> {
        let sides = [
            search.then_some((case.focal_seat, case.focal.identity())),
            reactive.then_some((case.reference_seat(), case.reference.identity())),
        ];
        let seats = SeatId::ALL
            .into_iter()
            .filter_map(|seat| {
                sides.iter().flatten().find_map(|(candidate, identity)| {
                    (*candidate == seat).then_some(LaboratorySeatProjectionCost {
                        seat: seat_name(seat),
                        controller_identity: identity,
                        setup: PhaseProjectionCost::default(),
                        running: PhaseProjectionCost::default(),
                    })
                })
            })
            .collect::<Vec<_>>();
        (!seats.is_empty()).then_some(Self {
            scope: "laboratory-projection-v1",
            complete_controller_compute: false,
            memory: "unmeasured",
            resource_acceptance: "pending-threshold",
            seats,
        })
    }

    pub(super) fn measure<T, E>(
        &mut self,
        seat: SeatId,
        projection: impl FnOnce() -> Result<T, E>,
    ) -> Result<T, E> {
        let name = seat_name(seat);
        let phase = self
            .seats
            .iter_mut()
            .find(|row| row.seat == name)
            .map(|row| &mut row.running);
        measure_with(phase, projection, Instant::now)
    }
}

pub(super) fn measure_with<T, E>(
    phase: Option<&mut PhaseProjectionCost>,
    projection: impl FnOnce() -> Result<T, E>,
    mut clock: impl FnMut() -> Instant,
) -> Result<T, E> {
    let Some(phase) = phase else {
        return projection();
    };
    let started = clock();
    let result = projection();
    let elapsed = clock().saturating_duration_since(started).as_nanos();
    phase.elapsed_nanos = phase
        .elapsed_nanos
        .saturating_add(elapsed.min(u128::from(u64::MAX)) as u64);
    if result.is_ok() {
        phase.succeeded = phase.succeeded.saturating_add(1);
    } else {
        phase.failed = phase.failed.saturating_add(1);
    }
    phase.attempts = phase.succeeded.saturating_add(phase.failed);
    result
}
