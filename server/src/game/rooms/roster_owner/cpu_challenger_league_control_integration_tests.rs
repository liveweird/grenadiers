use grenadiers_core::game::SeatId;

use super::{Focal, LeagueCase, PhaseControlCost, ReferenceProfile, run_with_authentic_cost};

fn case(focal: Focal, focal_seat: SeatId, reference: ReferenceProfile) -> LeagueCase {
    LeagueCase {
        label: "laboratory-control-test",
        arena_seed: 11,
        simulation_seed: 101,
        focal_seed: 47,
        reference_seed: 31,
        focal,
        focal_seat,
        reference,
    }
}

fn cases() -> [LeagueCase; 8] {
    [
        case(Focal::Search, SeatId::One, ReferenceProfile::Hard70),
        case(Focal::Search, SeatId::Two, ReferenceProfile::Hard70),
        case(Focal::Search, SeatId::One, ReferenceProfile::Standard62),
        case(Focal::Search, SeatId::Two, ReferenceProfile::Standard62),
        case(
            Focal::Search,
            SeatId::One,
            ReferenceProfile::AggressiveReactive,
        ),
        case(
            Focal::Search,
            SeatId::Two,
            ReferenceProfile::AggressiveReactive,
        ),
        case(
            Focal::Hard70,
            SeatId::One,
            ReferenceProfile::AggressiveReactive,
        ),
        case(
            Focal::Hard70,
            SeatId::Two,
            ReferenceProfile::AggressiveReactive,
        ),
    ]
}

fn expected_rows(case: LeagueCase) -> Vec<(&'static str, &'static str)> {
    let mut rows = Vec::new();
    if case.focal == Focal::Search {
        rows.push((super::seat_name(case.focal_seat), case.focal.identity()));
    }
    if case.reference == ReferenceProfile::AggressiveReactive {
        rows.push((
            super::seat_name(case.reference_seat()),
            case.reference.identity(),
        ));
    }
    rows.sort_unstable();
    rows
}

#[test]
fn explicit_cost_mode_reports_zero_work_rows_in_physical_order() {
    for league_case in cases() {
        let report = run_with_authentic_cost(league_case, 0).expect("zero-work control report");
        let cost = report
            .laboratory_control_cost
            .expect("laboratory control sidecar");
        assert_eq!(cost.scope, "laboratory-control-v1");
        assert!(!cost.complete_controller_compute);
        assert_eq!(cost.memory, "unmeasured");
        assert_eq!(cost.resource_acceptance, "pending-threshold");
        assert_eq!(
            cost.seats
                .iter()
                .map(|row| (row.seat, row.controller_identity))
                .collect::<Vec<_>>(),
            expected_rows(league_case)
        );
        assert!(cost.seats.iter().all(|row| {
            row.setup.apply == PhaseControlCost::default()
                && row.setup.lease == PhaseControlCost::default()
                && row.running.apply == PhaseControlCost::default()
                && row.running.lease == PhaseControlCost::default()
        }));
    }
}

#[test]
fn control_cadence_counts_update_zero_apply_and_every_update_lease() {
    let league_case = case(
        Focal::Search,
        SeatId::One,
        ReferenceProfile::AggressiveReactive,
    );
    for (cap, apply_calls, lease_calls) in [(1, 1, 1), (3, 1, 3), (4, 2, 4)] {
        let report = run_with_authentic_cost(league_case, cap).expect("control cadence report");
        let cost = report.laboratory_control_cost.unwrap();
        assert!(cost.seats.iter().all(|row| {
            row.running.apply.calls == apply_calls
                && row.running.lease.calls == lease_calls
                && row.running.apply.errors == 0
                && row.running.lease.errors == 0
        }));
    }
}

#[test]
fn censored_1200_update_pair_records_400_applies_and_1200_leases_per_side() {
    let mut league_case = case(
        Focal::Search,
        SeatId::One,
        ReferenceProfile::AggressiveReactive,
    );
    league_case.arena_seed = 29;
    let report =
        run_with_authentic_cost(league_case, 1_200).expect("bounded long-run control report");
    assert_eq!(report.running_updates, 1_200);
    assert!(report.censored && !report.terminal);
    let cost = report.laboratory_control_cost.unwrap();
    assert_eq!(cost.seats.len(), 2);
    assert!(cost.seats.iter().all(|row| {
        row.running.apply.calls == 400
            && row.running.lease.calls == 1_200
            && row.running.apply.errors == 0
            && row.running.lease.errors == 0
    }));
}

#[test]
fn control_cost_is_omitted_without_laboratory_sides_and_in_normal_runs() {
    let authentic_only = run_with_authentic_cost(
        case(Focal::Hard70, SeatId::One, ReferenceProfile::Hard70),
        0,
    )
    .expect("authentic-only report");
    let normal = super::run(
        case(
            Focal::Search,
            SeatId::One,
            ReferenceProfile::AggressiveReactive,
        ),
        0,
    )
    .expect("ordinary report");

    assert!(authentic_only.laboratory_control_cost.is_none());
    assert!(normal.laboratory_control_cost.is_none());
    assert!(
        serde_json::to_value(authentic_only)
            .unwrap()
            .get("laboratoryControlCost")
            .is_none()
    );
    assert!(
        serde_json::to_value(normal)
            .unwrap()
            .get("laboratoryControlCost")
            .is_none()
    );
}

#[test]
fn control_measurement_preserves_normal_report_state_rng_work_queue_and_replay() {
    for league_case in cases() {
        let enabled = run_with_authentic_cost(league_case, 24).expect("measured report");
        let disabled = super::run(league_case, 24).expect("baseline report");
        super::authentic_cost_tests::assert_nontiming_parity(&enabled, &disabled);
        assert!(enabled.shadow_exact && enabled.replay_exact);
    }
}
