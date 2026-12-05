use grenadiers_core::game::SeatId;
use serde::Serialize;
use serde_json::Value;

use super::{
    AuthenticProjectionCost, AuthenticSubmissionCost, Focal, LeagueCase, LeagueReport,
    ReferenceProfile, run_with_authentic_cost,
};
use crate::game::rooms::roster_owner::driver::authentic_cost::AuthenticCostSnapshot;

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
        root.remove("authenticProjectionCost");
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

fn assert_projection_balanced(cost: &AuthenticProjectionCost) {
    assert_eq!(cost.scope, "authentic-projection-v1");
    assert!(!cost.complete_controller_compute);
    assert_eq!(cost.resource_acceptance, "pending-threshold");
    assert_eq!(cost.memory, "unmeasured");
    for seat in &cost.seats {
        for phase in [&seat.setup, &seat.running] {
            assert_eq!(phase.attempts, phase.succeeded + phase.failed);
        }
    }
}

fn enabled_and_disabled(case: LeagueCase) -> (LeagueReport, LeagueReport) {
    let enabled = run_with_authentic_cost(case, 240).expect("authentic-cost league");
    let disabled = super::run(case, 240).expect("ordinary league");
    assert_nontiming_parity(&enabled, &disabled);
    (enabled, disabled)
}

#[test]
fn mismatched_lifecycle_seat_coverage_disables_the_addon() {
    let setup = AuthenticCostSnapshot {
        active: [true, false, false, false],
        ..AuthenticCostSnapshot::default()
    };
    let running = AuthenticCostSnapshot {
        active: [false, true, false, false],
        ..AuthenticCostSnapshot::default()
    };

    let reports = super::authentic_cost::reports(Some(setup), Some(running));
    assert!(reports.submission.is_none());
    assert!(reports.projection.is_none());
    let missing = super::authentic_cost::reports(None, Some(running));
    assert!(missing.submission.is_none());
    assert!(missing.projection.is_none());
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
    assert!(disabled.authentic_projection_cost.is_none());
    let cost = enabled
        .authentic_submission_cost
        .as_ref()
        .expect("two authentic seats");
    assert_balanced(cost);
    let projection = enabled
        .authentic_projection_cost
        .as_ref()
        .expect("two authentic projection seats");
    assert_projection_balanced(projection);
    assert_eq!(
        cost.seats.iter().map(|seat| seat.seat).collect::<Vec<_>>(),
        ["one", "two"]
    );
    assert_eq!(
        projection
            .seats
            .iter()
            .map(|seat| seat.seat)
            .collect::<Vec<_>>(),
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
    assert!(projection.seats.iter().all(|seat| {
        seat.setup.attempts > 0
            && seat.running.attempts > 0
            && seat.setup.attempts == seat.setup.succeeded + seat.setup.failed
            && seat.running.attempts == seat.running.succeeded + seat.running.failed
    }));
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
    let projection = enabled
        .authentic_projection_cost
        .as_ref()
        .expect("authentic reference projection cost");
    assert_projection_balanced(projection);
    assert_eq!(projection.seats.len(), 1);
    assert_eq!(projection.seats[0].seat, "two");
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
    let projection = enabled
        .authentic_projection_cost
        .as_ref()
        .expect("authentic focal projection cost");
    assert_projection_balanced(projection);
    assert_eq!(projection.seats.len(), 1);
    assert_eq!(projection.seats[0].seat, "one");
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
    assert!(enabled.authentic_projection_cost.is_none());
    assert!(disabled.authentic_submission_cost.is_none());
    assert!(disabled.authentic_projection_cost.is_none());
    let json = serde_json::to_value(enabled).expect("serialize inapplicable report");
    assert!(json.get("authenticSubmissionCost").is_none());
    assert!(json.get("authenticProjectionCost").is_none());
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
    submission_cost: AuthenticSubmissionCost,
    projection_cost: AuthenticProjectionCost,
    shadow_exact: bool,
    replay_exact: bool,
    physical_subset_fingerprint: String,
    running_updates: u64,
    terminal: bool,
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
#[ignore = "opt-in compact release authentic-cost probe; run alone with one test thread"]
fn authentic_cost_compact_release_probe() {
    const UPDATE_CAP: u64 = 1_200;
    let cases = [
        (11, 101, SeatId::One),
        (17, 211, SeatId::Two),
        (29, 211, SeatId::One),
        (31, 101, SeatId::Two),
    ]
    .map(|(arena_seed, simulation_seed, focal_seat)| LeagueCase {
        label: "development-authentic-partial-cost",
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
            let report =
                run_with_authentic_cost(cases[index], UPDATE_CAP).expect("authentic-cost episode");
            shadow_exact &= report.shadow_exact;
            replay_exact &= report.replay_exact;
            let cost = report.authentic_submission_cost.expect("probe cost");
            assert_balanced(&cost);
            let projection_cost = report
                .authentic_projection_cost
                .expect("probe projection cost");
            assert_projection_balanced(&projection_cost);
            let submission_balanced = cost.seats.iter().all(|seat| {
                [&seat.setup, &seat.running].iter().all(|lifecycle| {
                    [&lifecycle.ordinary, &lifecycle.refuge]
                        .iter()
                        .all(|phase| phase.attempts == phase.enqueued + phase.declined)
                })
            });
            let projection_balanced = projection_cost.seats.iter().all(|seat| {
                [&seat.setup, &seat.running]
                    .iter()
                    .all(|phase| phase.attempts == phase.succeeded + phase.failed)
            });
            attempt_balance &= submission_balanced && projection_balanced;
            episodes.push(ProbeEpisode {
                measured,
                pass,
                order,
                arena_seed: cases[index].arena_seed,
                simulation_seed: cases[index].simulation_seed,
                focal_seat: super::seat_name(cases[index].focal_seat),
                focal: cases[index].focal.identity(),
                reference: cases[index].reference.identity(),
                submission_cost: cost,
                projection_cost,
                shadow_exact: report.shadow_exact,
                replay_exact: report.replay_exact,
                physical_subset_fingerprint: report.physical_subset_fingerprint,
                running_updates: report.running_updates,
                terminal: report.terminal,
            });
        }
    }
    let summary = ProbeSummary {
        scope: "authentic-partial-cost-v2",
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
        "GRENADIERS_CPU_AUTHENTIC_COST_SUMMARY={}",
        serde_json::to_string(&summary).expect("serialize compact probe summary")
    );
}
