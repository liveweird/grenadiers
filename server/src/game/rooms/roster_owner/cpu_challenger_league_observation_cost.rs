use serde::Serialize;

use super::seat_name;
use crate::game::rooms::roster_owner::driver::authentic_cost::{
    AuthenticCostSnapshot, PhaseObservationCost,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct AuthenticSeatObservationCost {
    pub seat: &'static str,
    pub setup: PhaseObservationCost,
    pub running: PhaseObservationCost,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct AuthenticObservationCost {
    pub scope: &'static str,
    pub complete_controller_compute: bool,
    pub memory: &'static str,
    pub resource_acceptance: &'static str,
    pub seats: Vec<AuthenticSeatObservationCost>,
}

pub(super) fn report(
    setup: Option<AuthenticCostSnapshot>,
    running: Option<AuthenticCostSnapshot>,
) -> Option<AuthenticObservationCost> {
    let (Some(setup), Some(running)) = (setup, running) else {
        return None;
    };
    if setup.active != running.active || !setup.active.into_iter().any(|active| active) {
        return None;
    }

    let mut seats = Vec::new();
    for seat in grenadiers_core::game::SeatId::ALL {
        let index = seat.index();
        if !setup.active[index] {
            if setup.observation[index] != PhaseObservationCost::default()
                || running.observation[index] != PhaseObservationCost::default()
            {
                return None;
            }
            continue;
        }
        seats.push(AuthenticSeatObservationCost {
            seat: seat_name(seat),
            setup: setup.observation[index],
            running: running.observation[index],
        });
    }

    Some(AuthenticObservationCost {
        scope: "authentic-observation-v1",
        complete_controller_compute: false,
        memory: "unmeasured",
        resource_acceptance: "pending-threshold",
        seats,
    })
}
