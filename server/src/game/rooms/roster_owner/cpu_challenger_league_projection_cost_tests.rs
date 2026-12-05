use std::{
    cell::Cell,
    time::{Duration, Instant},
};

use grenadiers_core::{cpu::WorldId, game::SeatId};
use serde::Serialize;

use super::{Focal, LeagueCase, LeagueReport, ReferenceProfile, run_with_authentic_cost};
use crate::game::rooms::roster_owner::driver::authentic_cost::PhaseProjectionCost;

fn case(focal: Focal, focal_seat: SeatId, reference: ReferenceProfile) -> LeagueCase {
    LeagueCase {
        label: "laboratory-projection-test",
        arena_seed: 11,
        simulation_seed: 101,
        focal_seed: 47,
        reference_seed: 31,
        focal,
        focal_seat,
        reference,
    }
}

fn measured_cases() -> [LeagueCase; 6] {
    [
        case(Focal::Search, SeatId::One, ReferenceProfile::Hard70),
        case(Focal::Search, SeatId::Two, ReferenceProfile::Hard70),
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

#[test]
fn measure_with_times_exact_success_and_failure_closures() {
    let epoch = Instant::now();
    let ticks = Cell::new(0_u64);
    let mut clock = || {
        let tick = ticks.get();
        ticks.set(tick + 1);
        epoch + Duration::from_nanos([5, 12, 20, 31][tick as usize])
    };
    let mut phase = PhaseProjectionCost::default();
    let success = super::projection_cost::measure_with(
        Some(&mut phase),
        || Ok::<_, &'static str>("view"),
        &mut clock,
    );
    let failure = super::projection_cost::measure_with(
        Some(&mut phase),
        || Err::<&'static str, _>("projection failed"),
        &mut clock,
    );

    assert_eq!(success, Ok("view"));
    assert_eq!(failure, Err("projection failed"));
    assert_eq!(
        phase,
        PhaseProjectionCost {
            elapsed_nanos: 18,
            attempts: 2,
            succeeded: 1,
            failed: 1,
        }
    );
}

#[test]
fn measure_with_ineligible_work_does_not_read_the_clock_or_change_the_result() {
    let calls = Cell::new(0);
    let result = super::projection_cost::measure_with(
        None,
        || {
            calls.set(calls.get() + 1);
            Ok::<_, &'static str>(29)
        },
        || panic!("ineligible projection must not read the clock"),
    );

    assert_eq!(result, Ok(29));
    assert_eq!(calls.get(), 1);
}

#[test]
fn measure_with_saturates_elapsed_totals_and_a_backwards_clock_adds_zero() {
    let epoch = Instant::now();
    let ticks = Cell::new(0_usize);
    let times = [
        epoch + Duration::from_nanos(10),
        epoch,
        epoch,
        epoch + Duration::from_nanos(5),
    ];
    let mut phase = PhaseProjectionCost {
        elapsed_nanos: u64::MAX - 1,
        ..PhaseProjectionCost::default()
    };
    for _ in 0..2 {
        super::projection_cost::measure_with(
            Some(&mut phase),
            || Ok::<_, ()>(()),
            || {
                let index = ticks.get();
                ticks.set(index + 1);
                times[index]
            },
        )
        .unwrap();
    }

    assert_eq!(phase.elapsed_nanos, u64::MAX);
    assert_eq!(phase.attempts, 2);
    assert_eq!(phase.succeeded, 2);
}

#[test]
fn actual_protocol_failures_still_attempt_both_eager_recipient_projections() {
    let driver = super::input_tests::driver();
    let wrong_world = WorldId {
        room_instance: u64::MAX,
        physical_round: 2,
    };
    for (seat, reference, reactive) in [
        (SeatId::One, ReferenceProfile::AggressiveReactive, true),
        (SeatId::Two, ReferenceProfile::Hard70, false),
    ] {
        let league_case = case(Focal::Search, seat, reference);
        let mut cost = super::LaboratoryProjectionCost::new(league_case, true, reactive).unwrap();
        let result = super::publish::observations(&driver, wrong_world, Some(&mut cost));
        assert!(result.is_err());
        assert_eq!(cost.seats.len(), if reactive { 2 } else { 1 });
        assert!(cost.seats.iter().all(|seat| {
            seat.running.attempts == 1 && seat.running.succeeded == 0 && seat.running.failed == 1
        }));
    }
}

#[test]
fn explicit_cost_mode_reports_lab_seats_in_physical_order_with_setup_zero() {
    let search_reactive = run_with_authentic_cost(
        case(
            Focal::Search,
            SeatId::Two,
            ReferenceProfile::AggressiveReactive,
        ),
        0,
    )
    .expect("search/reactive zero-work report");
    let cost = search_reactive
        .laboratory_projection_cost
        .expect("laboratory-only pair remains measurable");

    assert_eq!(cost.scope, "laboratory-projection-v1");
    assert!(!cost.complete_controller_compute);
    assert_eq!(cost.memory, "unmeasured");
    assert_eq!(cost.resource_acceptance, "pending-threshold");
    assert_eq!(
        cost.seats
            .iter()
            .map(|seat| (seat.seat, seat.controller_identity))
            .collect::<Vec<_>>(),
        [
            ("one", "aggressive-reactive-v2"),
            ("two", "experiment-search-v1")
        ]
    );
    assert!(cost.seats.iter().all(|seat| {
        seat.setup == PhaseProjectionCost::default()
            && seat.running == PhaseProjectionCost::default()
    }));
}

#[test]
fn update_zero_work_is_running_and_mixed_or_paired_sides_keep_physical_identity() {
    let expected = [
        vec![("one", "experiment-search-v1")],
        vec![("two", "experiment-search-v1")],
        vec![
            ("one", "experiment-search-v1"),
            ("two", "aggressive-reactive-v2"),
        ],
        vec![
            ("one", "aggressive-reactive-v2"),
            ("two", "experiment-search-v1"),
        ],
        vec![("two", "aggressive-reactive-v2")],
        vec![("one", "aggressive-reactive-v2")],
    ];
    for (league_case, expected_rows) in measured_cases().into_iter().zip(expected) {
        let report = run_with_authentic_cost(league_case, 1).expect("update-zero report");
        let cost = report
            .laboratory_projection_cost
            .expect("laboratory projection rows");
        assert_eq!(
            cost.seats
                .iter()
                .map(|seat| (seat.seat, seat.controller_identity))
                .collect::<Vec<_>>(),
            expected_rows
        );
        assert!(cost.seats.iter().all(|seat| {
            seat.setup == PhaseProjectionCost::default()
                && seat.running.attempts == 1
                && seat.running.succeeded == 1
                && seat.running.failed == 0
        }));
    }
}

#[test]
fn search_standard62_orientations_attribute_only_the_laboratory_search_seat() {
    for focal_seat in [SeatId::One, SeatId::Two] {
        let report = run_with_authentic_cost(
            case(Focal::Search, focal_seat, ReferenceProfile::Standard62),
            1,
        )
        .expect("search/standard62 report");
        let cost = report.laboratory_projection_cost.unwrap();
        assert_eq!(cost.seats.len(), 1);
        assert_eq!(cost.seats[0].seat, super::seat_name(focal_seat));
        assert_eq!(cost.seats[0].controller_identity, "experiment-search-v1");
        assert_eq!(cost.seats[0].running.attempts, 1);
    }
}

#[test]
fn projection_cadence_includes_update_zero_and_then_every_third_update() {
    let league_case = case(
        Focal::Search,
        SeatId::One,
        ReferenceProfile::AggressiveReactive,
    );
    let cap_three = run_with_authentic_cost(league_case, 3).unwrap();
    let cap_four = run_with_authentic_cost(league_case, 4).unwrap();

    assert!(
        cap_three
            .laboratory_projection_cost
            .unwrap()
            .seats
            .iter()
            .all(|seat| seat.running.attempts == 1)
    );
    assert!(
        cap_four
            .laboratory_projection_cost
            .unwrap()
            .seats
            .iter()
            .all(|seat| seat.running.attempts == 2)
    );
}

#[test]
fn laboratory_projection_cost_is_omitted_without_lab_sides_and_in_normal_runs() {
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
    .expect("normal report");

    assert!(authentic_only.laboratory_projection_cost.is_none());
    assert!(normal.laboratory_projection_cost.is_none());
    assert!(
        serde_json::to_value(authentic_only)
            .unwrap()
            .get("laboratoryProjectionCost")
            .is_none()
    );
    assert!(
        serde_json::to_value(normal)
            .unwrap()
            .get("laboratoryProjectionCost")
            .is_none()
    );
}

#[test]
fn lab_projection_measurement_preserves_normal_report_state_rng_work_queue_and_replay() {
    for league_case in measured_cases() {
        let enabled = run_with_authentic_cost(league_case, 24).expect("measured report");
        let disabled = super::run(league_case, 24).expect("baseline report");
        super::authentic_cost_tests::assert_nontiming_parity(&enabled, &disabled);
        assert!(enabled.shadow_exact && enabled.replay_exact);
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProbeEpisode {
    measured: bool,
    pass: u8,
    order: usize,
    report: LeagueReport,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProbeSummary {
    scope: &'static str,
    complete_controller_compute: bool,
    memory: &'static str,
    resource_acceptance: &'static str,
    update_cap: u64,
    warmup_passes: u8,
    measured_passes: u8,
    alternating_order: bool,
    fresh_controllers_each_episode: bool,
    episodes: Vec<ProbeEpisode>,
}

#[test]
#[ignore = "opt-in compact release laboratory-projection probe; run alone with one test thread"]
fn compact_laboratory_projection_cost_probe() {
    const UPDATE_CAP: u64 = 1_200;
    let mut cases = measured_cases();
    for (case, (arena_seed, simulation_seed)) in cases.iter_mut().zip([
        (11, 101),
        (17, 211),
        (29, 101),
        (31, 211),
        (11, 211),
        (17, 101),
    ]) {
        case.label = "development-laboratory-projection";
        case.arena_seed = arena_seed;
        case.simulation_seed = simulation_seed;
    }
    let mut episodes = Vec::with_capacity(36);
    for pass in 0..=5 {
        let measured = pass != 0;
        let reversed = measured && pass % 2 == 0;
        for order in 0..cases.len() {
            let index = if reversed {
                cases.len() - 1 - order
            } else {
                order
            };
            let report = run_with_authentic_cost(cases[index], UPDATE_CAP)
                .expect("laboratory-projection episode");
            assert!(report.laboratory_projection_cost.is_some());
            assert!(report.shadow_exact && report.replay_exact);
            episodes.push(ProbeEpisode {
                measured,
                pass,
                order,
                report,
            });
        }
    }
    let summary = ProbeSummary {
        scope: "laboratory-projection-partial-v1",
        complete_controller_compute: false,
        memory: "unmeasured",
        resource_acceptance: "pending-threshold",
        update_cap: UPDATE_CAP,
        warmup_passes: 1,
        measured_passes: 5,
        alternating_order: true,
        fresh_controllers_each_episode: true,
        episodes,
    };
    println!(
        "GRENADIERS_CPU_LABORATORY_PROJECTION_SUMMARY={}",
        serde_json::to_string(&summary).expect("serialize compact probe summary")
    );
}
