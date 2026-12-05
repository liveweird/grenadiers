use serde::Serialize;

use super::seat_name;
use crate::game::rooms::roster_owner::driver::authentic_cost::{
    AuthenticCostSnapshot, PhaseServiceCost,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct AuthenticSeatServiceCost {
    pub seat: &'static str,
    pub setup: PhaseServiceCost,
    pub running: PhaseServiceCost,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct AuthenticServiceCost {
    pub scope: &'static str,
    pub complete_controller_compute: bool,
    pub memory: &'static str,
    pub resource_acceptance: &'static str,
    pub seats: Vec<AuthenticSeatServiceCost>,
}

pub(super) fn balanced(phase: &PhaseServiceCost) -> bool {
    let gross = phase
        .elapsed_nanos
        .checked_add(phase.diagnostic_excluded_nanos)
        .and_then(|n| n.checked_add(phase.native_boundary_excluded_nanos));
    let native_calls = phase
        .output_calls
        .checked_add(phase.input_fence_calls)
        .and_then(|n| n.checked_add(phase.manual_id_calls));
    gross == Some(phase.gross_nanos)
        && native_calls.is_some()
        && (phase.calls != 0 || *phase == PhaseServiceCost::default())
        && (phase.diagnostic_exclusions != 0 || phase.diagnostic_excluded_nanos == 0)
        && (native_calls != Some(0) || phase.native_boundary_excluded_nanos == 0)
}

pub(super) fn report(
    setup: Option<AuthenticCostSnapshot>,
    running: Option<AuthenticCostSnapshot>,
) -> Option<AuthenticServiceCost> {
    let (Some(setup), Some(running)) = (setup, running) else {
        return None;
    };
    if setup.active != running.active || !setup.active.into_iter().any(|a| a) {
        return None;
    }
    let mut seats = Vec::new();
    for seat in grenadiers_core::game::SeatId::ALL {
        let index = seat.index();
        let phases = [setup.service[index], running.service[index]];
        if !setup.active[index] {
            if phases.into_iter().any(|p| p != PhaseServiceCost::default()) {
                return None;
            }
            continue;
        }
        if !phases.iter().all(balanced) {
            return None;
        }
        seats.push(AuthenticSeatServiceCost {
            seat: seat_name(seat),
            setup: phases[0],
            running: phases[1],
        });
    }
    Some(AuthenticServiceCost {
        scope: "authentic-service-v1",
        complete_controller_compute: false,
        memory: "unmeasured",
        resource_acceptance: "pending-threshold",
        seats,
    })
}
