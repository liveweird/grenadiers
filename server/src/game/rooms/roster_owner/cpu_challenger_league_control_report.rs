use grenadiers_core::game::{SeatId, Tick};
use serde::Serialize;

use super::super::super::driver::Driver;
use super::{
    LaboratoryProjectionCost, LeagueCase, PhaseControlCost, reactive_side::ReactiveSide,
    search_side::SearchSide, seat_name,
};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct LaboratoryControlPhases {
    pub apply: PhaseControlCost,
    pub lease: PhaseControlCost,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct LaboratorySeatControlCost {
    pub seat: &'static str,
    pub controller_identity: &'static str,
    pub setup: LaboratoryControlPhases,
    pub running: LaboratoryControlPhases,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct LaboratoryControlCost {
    pub scope: &'static str,
    pub complete_controller_compute: bool,
    pub memory: &'static str,
    pub resource_acceptance: &'static str,
    pub seats: Vec<LaboratorySeatControlCost>,
}

impl LaboratoryControlCost {
    fn new(case: LeagueCase, search: bool, reactive: bool) -> Option<Self> {
        let sides = [
            search.then_some((case.focal_seat, case.focal.identity())),
            reactive.then_some((case.reference_seat(), case.reference.identity())),
        ];
        let seats = SeatId::ALL
            .into_iter()
            .filter_map(|seat| {
                sides.iter().flatten().find_map(|(candidate, identity)| {
                    (*candidate == seat).then_some(LaboratorySeatControlCost {
                        seat: seat_name(seat),
                        controller_identity: identity,
                        setup: LaboratoryControlPhases::default(),
                        running: LaboratoryControlPhases::default(),
                    })
                })
            })
            .collect::<Vec<_>>();
        (!seats.is_empty()).then_some(Self {
            scope: "laboratory-control-v1",
            complete_controller_compute: false,
            memory: "unmeasured",
            resource_acceptance: "pending-threshold",
            seats,
        })
    }

    pub(super) fn apply_mut(&mut self, seat: SeatId) -> Option<&mut PhaseControlCost> {
        self.row_mut(seat).map(|row| &mut row.running.apply)
    }

    pub(super) fn lease_mut(&mut self, seat: SeatId) -> Option<&mut PhaseControlCost> {
        self.row_mut(seat).map(|row| &mut row.running.lease)
    }

    fn row_mut(&mut self, seat: SeatId) -> Option<&mut LaboratorySeatControlCost> {
        let name = seat_name(seat);
        self.seats.iter_mut().find(|row| row.seat == name)
    }
}

#[derive(Default)]
pub(super) struct LaboratoryCostRouting {
    pub projection: Option<LaboratoryProjectionCost>,
    pub control: Option<LaboratoryControlCost>,
}

impl LaboratoryCostRouting {
    pub(super) fn new(enabled: bool, case: LeagueCase, search: bool, reactive: bool) -> Self {
        if enabled {
            Self {
                projection: LaboratoryProjectionCost::new(case, search, reactive),
                control: LaboratoryControlCost::new(case, search, reactive),
            }
        } else {
            Self::default()
        }
    }

    pub(super) fn service_leases(
        &mut self,
        driver: &mut Driver,
        search: Option<&mut SearchSide>,
        reactive: Option<&mut ReactiveSide>,
        running_update: u64,
        physical_tick: Tick,
    ) -> Result<(), String> {
        if let Some(search) = search {
            let phase = self
                .control
                .as_mut()
                .and_then(|cost| cost.lease_mut(search.seat()));
            search.service_lease(driver, running_update, physical_tick, phase)?;
        }
        if let Some(reactive) = reactive {
            let phase = self
                .control
                .as_mut()
                .and_then(|cost| cost.lease_mut(reactive.seat()));
            reactive.service_lease(driver, running_update, physical_tick, phase)?;
        }
        Ok(())
    }
}
