use serde::Serialize;

use super::seat_name;
use crate::game::rooms::roster_owner::driver::submission_cost::{
    SeatSubmissionCost, SubmissionSnapshot,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct AuthenticSeatSubmissionCost {
    pub seat: &'static str,
    pub setup: SeatSubmissionCost,
    pub running: SeatSubmissionCost,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct AuthenticSubmissionCost {
    pub scope: &'static str,
    pub complete_controller_compute: bool,
    pub resource_acceptance: &'static str,
    pub memory: &'static str,
    pub seats: Vec<AuthenticSeatSubmissionCost>,
}

pub(super) fn report(
    setup: Option<SubmissionSnapshot>,
    running: Option<SubmissionSnapshot>,
) -> Option<AuthenticSubmissionCost> {
    let (setup, running) = (setup?, running?);
    if setup.active != running.active {
        return None;
    }
    let seats = grenadiers_core::game::SeatId::ALL
        .into_iter()
        .filter(|seat| setup.active[seat.index()])
        .map(|seat| AuthenticSeatSubmissionCost {
            seat: seat_name(seat),
            setup: setup.seats[seat.index()],
            running: running.seats[seat.index()],
        })
        .collect::<Vec<_>>();
    (!seats.is_empty()).then_some(AuthenticSubmissionCost {
        scope: "authentic-submission-v1",
        complete_controller_compute: false,
        resource_acceptance: "pending-threshold",
        memory: "unmeasured",
        seats,
    })
}
