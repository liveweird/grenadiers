use grenadiers_core::game::SeatId;
use serde::Serialize;
use serde_json::Value;

use super::{
    AuthenticSubmissionCost, Focal, LeagueCase, LeagueReport, ReferenceProfile,
    run_with_submission_cost,
};
use crate::game::rooms::roster_owner::driver::submission_cost::SubmissionSnapshot;

fn case(
    label: &'static str,
    focal: Focal,
    focal_seat: SeatId,
    reference: ReferenceProfile,
) -> LeagueCase {
    LeagueCase {
        label,
        arena_seed: 31,
        simulation_seed: 47,
        focal_seed: 59,
        reference_seed: 61,
        focal,
        focal_seat,
        reference,
    }
}

fn assert_nontiming_parity(enabled: &LeagueReport, disabled: &LeagueReport) {
    fn remove_timing_fields(report: &LeagueReport) -> Value {
        let mut value = serde_json::to_value(report).expect("serialize parity report");
        let root = value.as_object_mut().expect("league report object");
        root.remove("authenticSubmissionCost");
        root.remove("waitMetricStartCaptureTimeNanos");
        root["queue"]
            .as_object_mut()
            .expect("queue object")
            .remove("timeNanos");
        for side in root["sides"].as_array_mut().expect("sides array") {
            let side = side.as_object_mut().expect("side object");
            side.remove("controllerTimeNanos");
            if let Some(wait) = side
                .get_mut("finiteWaitMetrics")
                .and_then(Value::as_object_mut)
            {
                wait.remove("evaluatorTimeNanos");
            }
        }
        value
    }

    assert_eq!(
        remove_timing_fields(enabled),
        remove_timing_fields(disabled)
    );
}

fn assert_balanced(cost: &AuthenticSubmissionCost) {
    assert_eq!(cost.scope, "authentic-submission-v1");
    assert!(!cost.complete_controller_compute);
    assert_eq!(cost.resource_acceptance, "pending-threshold");
    assert_eq!(cost.memory, "unmeasured");
    for seat in &cost.seats {
        for lifecycle in [&seat.setup, &seat.running] {
            for phase in [&lifecycle.ordinary, &lifecycle.refuge] {
                assert_eq!(phase.attempts, phase.enqueued + phase.declined);
            }
        }
    }
}

fn enabled_and_disabled(case: LeagueCase) -> (LeagueReport, LeagueReport) {
    let enabled = run_with_submission_cost(case, 240).expect("submission-cost league");
    let disabled = super::run(case, 240).expect("ordinary league");
    assert_nontiming_parity(&enabled, &disabled);
    (enabled, disabled)
}

#[test]
fn mismatched_lifecycle_seat_coverage_disables_the_addon() {
    let setup = SubmissionSnapshot {
        active: [true, false, false, false],
        ..SubmissionSnapshot::default()
    };
    let running = SubmissionSnapshot {
        active: [false, true, false, false],
        ..SubmissionSnapshot::default()
    };

    assert!(super::submission_cost::report(Some(setup), Some(running)).is_none());
}

#[test]
fn hard70_standard62_reports_two_physical_seats_in_order_and_both_lifecycles() {
    let (enabled, disabled) = enabled_and_disabled(case(
        "submission-two-authentic",
        Focal::Hard70,
        SeatId::One,
        ReferenceProfile::Standard62,
    ));

    assert!(disabled.authentic_submission_cost.is_none());
    let cost = enabled
        .authentic_submission_cost
        .as_ref()
        .expect("two authentic seats");
    assert_balanced(cost);
    assert_eq!(
        cost.seats.iter().map(|seat| seat.seat).collect::<Vec<_>>(),
        ["one", "two"]
    );
    let setup_attempts = cost
        .seats
        .iter()
        .map(|seat| seat.setup.ordinary.attempts + seat.setup.refuge.attempts)
        .sum::<u64>();
    let running_attempts = cost
        .seats
        .iter()
        .map(|seat| seat.running.ordinary.attempts + seat.running.refuge.attempts)
        .sum::<u64>();
    assert_eq!(setup_attempts, 0);
    assert!(running_attempts > 0);
    assert!(enabled.shadow_exact && enabled.replay_exact);
}

#[test]
fn search_hard70_attributes_only_the_physical_reference_seat() {
    let (enabled, _) = enabled_and_disabled(case(
        "submission-reference-only",
        Focal::Search,
        SeatId::One,
        ReferenceProfile::Hard70,
    ));
    let cost = enabled
        .authentic_submission_cost
        .as_ref()
        .expect("authentic reference cost");
    assert_balanced(cost);
    assert_eq!(cost.seats.len(), 1);
    assert_eq!(cost.seats[0].seat, "two");
}

#[test]
fn hard70_reactive_attributes_only_the_physical_focal_seat() {
    let (enabled, _) = enabled_and_disabled(case(
        "submission-focal-only",
        Focal::Hard70,
        SeatId::One,
        ReferenceProfile::AggressiveReactive,
    ));
    let cost = enabled
        .authentic_submission_cost
        .as_ref()
        .expect("authentic focal cost");
    assert_balanced(cost);
    assert_eq!(cost.seats.len(), 1);
    assert_eq!(cost.seats[0].seat, "one");
}

#[test]
fn search_reactive_omits_the_inapplicable_addon() {
    let (enabled, disabled) = enabled_and_disabled(case(
        "submission-inapplicable",
        Focal::Search,
        SeatId::Two,
        ReferenceProfile::AggressiveReactive,
    ));
    assert!(enabled.authentic_submission_cost.is_none());
    assert!(disabled.authentic_submission_cost.is_none());
    let json = serde_json::to_value(enabled).expect("serialize inapplicable report");
    assert!(json.get("authenticSubmissionCost").is_none());
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProbeEpisode {
    measured: bool,
    pass: u8,
    order: usize,
    arena_seed: u8,
    simulation_seed: u8,
    focal_seat: &'static str,
    focal: &'static str,
    reference: &'static str,
    cost: AuthenticSubmissionCost,
    shadow_exact: bool,
    replay_exact: bool,
    physical_subset_fingerprint: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProbeSummary {
    scope: &'static str,
    complete_controller_compute: bool,
    resource_acceptance: &'static str,
    memory: &'static str,
    update_cap: u64,
    warmup_passes: u8,
    measured_passes: u8,
    alternating_order: bool,
    fresh_controllers_each_episode: bool,
    shadow_exact: bool,
    replay_exact: bool,
    attempt_balance: bool,
    episodes: Vec<ProbeEpisode>,
}

#[test]
#[ignore = "opt-in compact release submission-cost probe; run alone with one test thread"]
fn authentic_submission_cost_compact_release_probe() {
    const UPDATE_CAP: u64 = 1_200;
    let cases = [
        (11, 101, SeatId::One),
        (17, 211, SeatId::Two),
        (29, 211, SeatId::One),
        (31, 101, SeatId::Two),
    ]
    .map(|(arena_seed, simulation_seed, focal_seat)| LeagueCase {
        label: "development-authentic-submission-cost",
        arena_seed,
        simulation_seed,
        focal_seed: 47,
        reference_seed: 31,
        focal: Focal::Hard70,
        focal_seat,
        reference: ReferenceProfile::Standard62,
    });
    let mut episodes = Vec::with_capacity(24);
    let mut shadow_exact = true;
    let mut replay_exact = true;
    let mut attempt_balance = true;
    for pass in 0..=5 {
        let measured = pass != 0;
        let reversed = measured && pass % 2 == 0;
        for order in 0..cases.len() {
            let index = if reversed {
                cases.len() - 1 - order
            } else {
                order
            };
            let report = run_with_submission_cost(cases[index], UPDATE_CAP)
                .expect("submission-cost episode");
            shadow_exact &= report.shadow_exact;
            replay_exact &= report.replay_exact;
            let cost = report.authentic_submission_cost.expect("probe cost");
            assert_balanced(&cost);
            attempt_balance &= cost.seats.iter().all(|seat| {
                [&seat.setup, &seat.running].iter().all(|lifecycle| {
                    [&lifecycle.ordinary, &lifecycle.refuge]
                        .iter()
                        .all(|phase| phase.attempts == phase.enqueued + phase.declined)
                })
            });
            episodes.push(ProbeEpisode {
                measured,
                pass,
                order,
                arena_seed: cases[index].arena_seed,
                simulation_seed: cases[index].simulation_seed,
                focal_seat: super::seat_name(cases[index].focal_seat),
                focal: cases[index].focal.identity(),
                reference: cases[index].reference.identity(),
                cost,
                shadow_exact: report.shadow_exact,
                replay_exact: report.replay_exact,
                physical_subset_fingerprint: report.physical_subset_fingerprint,
            });
        }
    }
    let summary = ProbeSummary {
        scope: "authentic-submission-v1",
        complete_controller_compute: false,
        resource_acceptance: "pending-threshold",
        memory: "unmeasured",
        update_cap: UPDATE_CAP,
        warmup_passes: 1,
        measured_passes: 5,
        alternating_order: true,
        fresh_controllers_each_episode: true,
        shadow_exact,
        replay_exact,
        attempt_balance,
        episodes,
    };
    assert!(shadow_exact && replay_exact && attempt_balance);
    println!(
        "GRENADIERS_CPU_SUBMISSION_COST_SUMMARY={}",
        serde_json::to_string(&summary).expect("serialize compact probe summary")
    );
}
