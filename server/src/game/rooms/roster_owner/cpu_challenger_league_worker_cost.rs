use grenadiers_core::room::CpuProfile;
use serde::Serialize;

use super::seat_name;
use crate::game::rooms::cpu::{SeatWorkerCost, WorkerCostSnapshot};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct AuthenticSeatWorkerCost {
    pub seat: &'static str,
    pub profile: &'static str,
    pub setup: SeatWorkerCost,
    pub running: SeatWorkerCost,
    pub terminal_drain: SeatWorkerCost,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct UnattributedWorkerCost {
    pub setup: SeatWorkerCost,
    pub running: SeatWorkerCost,
    pub terminal_drain: SeatWorkerCost,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct AuthenticWorkerCost {
    pub scope: &'static str,
    pub complete_controller_compute: bool,
    pub memory: &'static str,
    pub resource_acceptance: &'static str,
    pub attribution_complete: bool,
    pub seats: Vec<AuthenticSeatWorkerCost>,
    pub unattributed: UnattributedWorkerCost,
}

pub(super) fn report(
    setup: Option<WorkerCostSnapshot>,
    running: Option<WorkerCostSnapshot>,
    terminal_drain: Option<WorkerCostSnapshot>,
) -> Option<AuthenticWorkerCost> {
    let (Some(setup), Some(running), Some(terminal_drain)) = (setup, running, terminal_drain)
    else {
        return None;
    };
    if setup.profiles != running.profiles || setup.profiles != terminal_drain.profiles {
        return None;
    }

    let mut seats = Vec::new();
    for seat in grenadiers_core::game::SeatId::ALL {
        let index = seat.index();
        let Some(profile) = setup.profiles[index] else {
            if setup.seats[index] != SeatWorkerCost::default()
                || running.seats[index] != SeatWorkerCost::default()
                || terminal_drain.seats[index] != SeatWorkerCost::default()
            {
                return None;
            }
            continue;
        };
        seats.push(AuthenticSeatWorkerCost {
            seat: seat_name(seat),
            profile: profile_identity(profile)?,
            setup: setup.seats[index],
            running: running.seats[index],
            terminal_drain: terminal_drain.seats[index],
        });
    }
    if seats.is_empty() {
        return None;
    }

    let unattributed = UnattributedWorkerCost {
        setup: setup.unattributed,
        running: running.unattributed,
        terminal_drain: terminal_drain.unattributed,
    };
    Some(AuthenticWorkerCost {
        scope: "authentic-worker-pump-v1",
        complete_controller_compute: false,
        memory: "unmeasured",
        resource_acceptance: "pending-threshold",
        attribution_complete: unattributed == UnattributedWorkerCost::default(),
        seats,
        unattributed,
    })
}

fn profile_identity(profile: CpuProfile) -> Option<&'static str> {
    if profile == CpuProfile::HARD_V70 {
        Some("hard-v70-authentic-driver")
    } else if profile == CpuProfile::RECOVERY_V62_STANDARD {
        Some("standard-v62-authentic-driver")
    } else {
        None
    }
}
