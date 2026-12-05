use grenadiers_core::game::SeatId;

use super::{
    LeagueCase, PhaseControlCost, seat_name,
    update_collector::{CollectionError, CollectorInputs},
    update_delta::{self, PhaseSample},
    update_series::checked_delta,
};
use crate::game::rooms::roster_owner::driver::authentic_cost::PhaseProjectionCost;

pub(super) fn validate_baseline(
    case: LeagueCase,
    inputs: &CollectorInputs<'_>,
) -> Result<(), CollectionError> {
    validate_current(case, inputs)?;
    if inputs.authentic.is_some_and(|snapshot| {
        snapshot
            .seats
            .iter()
            .any(|value| *value != Default::default())
            || snapshot
                .projection
                .iter()
                .any(|value| *value != Default::default())
            || snapshot
                .observation
                .iter()
                .any(|value| *value != Default::default())
            || snapshot
                .service
                .iter()
                .any(|value| *value != Default::default())
    }) || inputs.worker.is_some_and(|snapshot| {
        snapshot
            .seats
            .iter()
            .any(|value| *value != Default::default())
            || snapshot.unattributed != Default::default()
    }) || lab_snapshot(inputs) != [LabSnapshot::default(); 4]
    {
        return Err(CollectionError::CoverageChanged);
    }
    Ok(())
}

pub(super) fn validate_current(
    case: LeagueCase,
    inputs: &CollectorInputs<'_>,
) -> Result<(), CollectionError> {
    let expected_profiles = [
        case.authentic_profile(SeatId::One),
        case.authentic_profile(SeatId::Two),
        None,
        None,
    ];
    let native_expected = expected_profiles.iter().any(Option::is_some);
    if inputs.authentic.is_some() != native_expected || inputs.worker.is_some() != native_expected {
        return Err(CollectionError::MissingSnapshot);
    }
    if let Some(snapshot) = inputs.authentic {
        for seat in SeatId::ALL {
            let index = seat.index();
            if snapshot.active[index] != expected_profiles[index].is_some() {
                return Err(CollectionError::CoverageChanged);
            }
            if snapshot.active[index] {
                update_delta::projection(snapshot.projection[index], snapshot.projection[index])?;
                update_delta::submission(
                    snapshot.seats[index].ordinary,
                    snapshot.seats[index].ordinary,
                )?;
                update_delta::submission(
                    snapshot.seats[index].refuge,
                    snapshot.seats[index].refuge,
                )?;
                update_delta::observation(
                    snapshot.observation[index],
                    snapshot.observation[index],
                )?;
                update_delta::service(snapshot.service[index], snapshot.service[index])?;
            } else if snapshot.seats[index] != Default::default()
                || snapshot.projection[index] != Default::default()
                || snapshot.observation[index] != Default::default()
                || snapshot.service[index] != Default::default()
            {
                return Err(CollectionError::CoverageChanged);
            }
        }
    }
    if let Some(snapshot) = inputs.worker {
        if snapshot.profiles != expected_profiles {
            return Err(CollectionError::CoverageChanged);
        }
        for seat in SeatId::ALL {
            let index = seat.index();
            if snapshot.profiles[index].is_some() {
                update_delta::worker(snapshot.seats[index], snapshot.seats[index])?;
            } else if snapshot.seats[index] != Default::default() {
                return Err(CollectionError::CoverageChanged);
            }
        }
        update_delta::worker(snapshot.unattributed, snapshot.unattributed)?;
    }
    validate_laboratory(case, inputs)?;
    Ok(())
}

fn validate_laboratory(
    case: LeagueCase,
    inputs: &CollectorInputs<'_>,
) -> Result<(), CollectionError> {
    let expected = SeatId::ALL
        .into_iter()
        .filter_map(|seat| {
            let identity = if case.focal == super::Focal::Search && seat == case.focal_seat {
                Some(case.focal.identity())
            } else if case.reference == super::ReferenceProfile::AggressiveReactive
                && seat == case.reference_seat()
            {
                Some(case.reference.identity())
            } else {
                None
            }?;
            Some((seat_name(seat), identity))
        })
        .collect::<Vec<_>>();
    let projections = inputs
        .laboratory_projection
        .map(|cost| {
            cost.seats
                .iter()
                .map(|row| (row.seat, row.controller_identity))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let controls = inputs
        .laboratory_control
        .map(|cost| {
            cost.seats
                .iter()
                .map(|row| (row.seat, row.controller_identity))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    if projections != expected || controls != expected {
        return Err(CollectionError::CoverageChanged);
    }
    for row in inputs
        .laboratory_projection
        .into_iter()
        .flat_map(|cost| &cost.seats)
    {
        if row.setup != PhaseProjectionCost::default() {
            return Err(CollectionError::CoverageChanged);
        }
        update_delta::projection(row.running, PhaseProjectionCost::default())?;
    }
    for row in inputs
        .laboratory_control
        .into_iter()
        .flat_map(|cost| &cost.seats)
    {
        if row.setup != Default::default() {
            return Err(CollectionError::CoverageChanged);
        }
        update_delta::control(row.running.apply, PhaseControlCost::default())?;
        update_delta::control(row.running.lease, PhaseControlCost::default())?;
    }
    for seat in SeatId::ALL {
        let expected_decision = expected.iter().any(|(name, _)| *name == seat_name(seat));
        let (elapsed, decisions) = inputs.laboratory_decisions[seat.index()];
        if !expected_decision && (elapsed != 0 || decisions != 0) {
            return Err(CollectionError::CoverageChanged);
        }
        pair(elapsed, 0, decisions, 0)?;
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct LabSnapshot {
    pub projection: PhaseProjectionCost,
    pub decision_nanos: u64,
    pub decisions: u64,
    pub apply: PhaseControlCost,
    pub lease: PhaseControlCost,
}

pub(super) fn pair(
    nanos_now: u64,
    nanos_before: u64,
    count_now: u64,
    count_before: u64,
) -> Result<PhaseSample, CollectionError> {
    Ok(PhaseSample {
        elapsed_nanos: checked_delta(nanos_now, nanos_before)?,
        events: checked_delta(count_now, count_before)?,
    })
}

pub(super) fn lab_snapshot(inputs: &CollectorInputs<'_>) -> [LabSnapshot; 4] {
    let mut result = [LabSnapshot::default(); 4];
    for seat in SeatId::ALL {
        let index = seat.index();
        if let Some(row) = inputs
            .laboratory_projection
            .and_then(|cost| cost.seats.iter().find(|row| row.seat == seat_name(seat)))
        {
            result[index].projection = row.running;
        }
        if let Some(row) = inputs
            .laboratory_control
            .and_then(|cost| cost.seats.iter().find(|row| row.seat == seat_name(seat)))
        {
            result[index].apply = row.running.apply;
            result[index].lease = row.running.lease;
        }
        (result[index].decision_nanos, result[index].decisions) =
            inputs.laboratory_decisions[index];
    }
    result
}

pub(super) fn laboratory_row_exists(inputs: &CollectorInputs<'_>, seat: SeatId) -> bool {
    laboratory_projection_row_exists(inputs, seat) || laboratory_control_row_exists(inputs, seat)
}

pub(super) fn laboratory_projection_row_exists(inputs: &CollectorInputs<'_>, seat: SeatId) -> bool {
    inputs
        .laboratory_projection
        .is_some_and(|cost| cost.seats.iter().any(|row| row.seat == seat_name(seat)))
}

pub(super) fn laboratory_control_row_exists(inputs: &CollectorInputs<'_>, seat: SeatId) -> bool {
    inputs
        .laboratory_control
        .is_some_and(|cost| cost.seats.iter().any(|row| row.seat == seat_name(seat)))
}

pub(super) fn nanos(value: u128) -> Result<u64, CollectionError> {
    u64::try_from(value)
        .ok()
        .filter(|value| *value != u64::MAX)
        .ok_or(CollectionError::Series(
            super::update_series::SeriesError::SaturatedSentinel,
        ))
}
