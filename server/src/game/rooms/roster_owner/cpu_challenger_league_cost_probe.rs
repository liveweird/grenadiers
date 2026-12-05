use grenadiers_core::game::SeatId;
use serde::Serialize;

use super::{
    AuthenticObservationCost, AuthenticProjectionCost, AuthenticServiceCost,
    AuthenticSubmissionCost, AuthenticWorkerCost, Focal, LeagueCase, QueueMetrics,
    ReferenceProfile, run_with_authentic_cost,
};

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
    observation_cost: AuthenticObservationCost,
    service_cost: AuthenticServiceCost,
    worker_cost: AuthenticWorkerCost,
    #[serde(skip_serializing_if = "Option::is_none")]
    update_cost: Option<super::update_series::UpdateCostReport>,
    queue: QueueMetrics,
    shadow_exact: bool,
    replay_exact: bool,
    physical_subset_fingerprint: String,
    running_updates: u64,
    pending_queue_after_drain: usize,
    outstanding_controllers: usize,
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
    worker_reconciliation: bool,
    observation_balance: bool,
    service_balance: bool,
    episodes: Vec<ProbeEpisode>,
}

fn assert_balanced(cost: &AuthenticSubmissionCost) {
    for seat in &cost.seats {
        for lifecycle in [&seat.setup, &seat.running] {
            for phase in [&lifecycle.ordinary, &lifecycle.refuge] {
                assert_eq!(phase.attempts, phase.enqueued + phase.declined);
            }
        }
    }
}

fn assert_projection_balanced(cost: &AuthenticProjectionCost) {
    for seat in &cost.seats {
        for phase in [&seat.setup, &seat.running] {
            assert_eq!(phase.attempts, phase.succeeded + phase.failed);
        }
    }
}

fn worker_reconciles(cost: &AuthenticWorkerCost, queue: &QueueMetrics) -> bool {
    let mut dequeued = 0;
    let mut delivered = 0;
    let mut cancelled = 0;
    let mut failed = 0;
    let mut dropped = 0;
    for phase in cost
        .seats
        .iter()
        .flat_map(|seat| [&seat.setup, &seat.running, &seat.terminal_drain])
        .chain([
            &cost.unattributed.setup,
            &cost.unattributed.running,
            &cost.unattributed.terminal_drain,
        ])
    {
        dequeued += phase.dequeue.jobs;
        delivered += phase.execution.delivered;
        cancelled += phase.execution.cancelled_before_plan + phase.execution.cancelled_after_plan;
        failed += phase.execution.failed;
        dropped += phase.execution.dropped_full + phase.execution.dropped_disconnected;
    }
    dequeued == queue.dequeued as u64
        && delivered == queue.delivered as u64
        && cancelled == queue.cancelled as u64
        && failed == queue.failed as u64
        && dropped == queue.dropped as u64
}

fn observation_balances(
    cost: &AuthenticObservationCost,
    running_updates: u64,
    terminal: bool,
) -> bool {
    let Some(measured_updates) = running_updates.checked_sub(u64::from(terminal)) else {
        return false;
    };
    let expected_running_calls = measured_updates / 3;
    cost.seats.iter().all(|seat| {
        seat.setup.calls == 1
            && seat.running.calls == expected_running_calls
            && [&seat.setup, &seat.running].iter().all(|phase| {
                let phase = **phase;
                phase.gross_nanos
                    == phase
                        .diagnostic_excluded_nanos
                        .saturating_add(phase.native_admission_excluded_nanos)
                        .saturating_add(phase.elapsed_nanos)
                    && (phase.calls != 0 || phase == Default::default())
                    && (phase.diagnostic_exclusions != 0 || phase.diagnostic_excluded_nanos == 0)
                    && phase.native_admission_exclusions <= phase.calls
                    && (phase.native_admission_exclusions != 0
                        || phase.native_admission_excluded_nanos == 0)
            })
    })
}

pub(super) fn run() {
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
    let mut worker_reconciliation = true;
    let mut observation_balance = true;
    let mut service_balance = true;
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
            let worker_cost = report.authentic_worker_cost.expect("probe worker cost");
            let observation_cost = report
                .authentic_observation_cost
                .expect("probe observation cost");
            let service_cost = report.authentic_service_cost.expect("probe service cost");
            let update_cost = report.update_cost;
            service_balance &= service_cost.seats.iter().all(|seat| {
                super::service_cost::balanced(&seat.setup)
                    && super::service_cost::balanced(&seat.running)
                    && seat.setup.calls == 0
                    && seat.running.calls == report.running_updates
            });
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
            worker_reconciliation &= worker_reconciles(&worker_cost, &report.queue);
            observation_balance &=
                observation_balances(&observation_cost, report.running_updates, report.terminal);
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
                observation_cost,
                service_cost,
                worker_cost,
                update_cost,
                queue: report.queue,
                shadow_exact: report.shadow_exact,
                replay_exact: report.replay_exact,
                physical_subset_fingerprint: report.physical_subset_fingerprint,
                running_updates: report.running_updates,
                pending_queue_after_drain: report.pending_queue_after_drain,
                outstanding_controllers: report.outstanding_controllers,
                terminal: report.terminal,
            });
        }
    }
    let summary = ProbeSummary {
        scope: "authentic-partial-cost-v6",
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
        worker_reconciliation,
        observation_balance,
        service_balance,
        episodes,
    };
    assert!(
        shadow_exact
            && replay_exact
            && attempt_balance
            && worker_reconciliation
            && observation_balance
            && service_balance
    );
    println!(
        "GRENADIERS_CPU_AUTHENTIC_COST_SUMMARY={}",
        serde_json::to_string(&summary).expect("serialize compact probe summary")
    );
}
