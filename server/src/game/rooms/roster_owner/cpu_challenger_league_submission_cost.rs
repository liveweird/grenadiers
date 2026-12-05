use serde::Serialize;

use super::seat_name;
use crate::game::rooms::roster_owner::driver::authentic_cost::{
    AuthenticCostSnapshot, PhaseProjectionCost, SeatSubmissionCost,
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct AuthenticSeatProjectionCost {
    pub seat: &'static str,
    pub setup: PhaseProjectionCost,
    pub running: PhaseProjectionCost,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct AuthenticProjectionCost {
    pub scope: &'static str,
    pub complete_controller_compute: bool,
    pub resource_acceptance: &'static str,
    pub memory: &'static str,
    pub seats: Vec<AuthenticSeatProjectionCost>,
}

#[derive(Default)]
pub(super) struct AuthenticCostReports {
    pub submission: Option<AuthenticSubmissionCost>,
    pub projection: Option<AuthenticProjectionCost>,
}

pub(super) fn reports(
    setup: Option<AuthenticCostSnapshot>,
    running: Option<AuthenticCostSnapshot>,
) -> AuthenticCostReports {
    let (Some(setup), Some(running)) = (setup, running) else {
        return AuthenticCostReports::default();
    };
    if setup.active != running.active {
        return AuthenticCostReports::default();
    }
    let submission_seats = grenadiers_core::game::SeatId::ALL
        .into_iter()
        .filter(|seat| setup.active[seat.index()])
        .map(|seat| AuthenticSeatSubmissionCost {
            seat: seat_name(seat),
            setup: setup.seats[seat.index()],
            running: running.seats[seat.index()],
        })
        .collect::<Vec<_>>();
    if submission_seats.is_empty() {
        return AuthenticCostReports::default();
    }
    let projection_seats = grenadiers_core::game::SeatId::ALL
        .into_iter()
        .filter(|seat| setup.active[seat.index()])
        .map(|seat| AuthenticSeatProjectionCost {
            seat: seat_name(seat),
            setup: setup.projection[seat.index()],
            running: running.projection[seat.index()],
        })
        .collect();
    AuthenticCostReports {
        submission: Some(AuthenticSubmissionCost {
            scope: "authentic-submission-v1",
            complete_controller_compute: false,
            resource_acceptance: "pending-threshold",
            memory: "unmeasured",
            seats: submission_seats,
        }),
        projection: Some(AuthenticProjectionCost {
            scope: "authentic-projection-v1",
            complete_controller_compute: false,
            resource_acceptance: "pending-threshold",
            memory: "unmeasured",
            seats: projection_seats,
        }),
    }
}
