use grenadiers_core::{
    game::{SeatId, Tick},
    room::CpuProfile,
};
use serde::Serialize;

#[path = "cpu_challenger_league_submission_cost.rs"]
mod authentic_cost;
#[cfg(test)]
#[path = "cpu_challenger_league_submission_cost_tests.rs"]
mod authentic_cost_tests;
#[path = "cpu_challenger_league_cases.rs"]
mod cases;
#[path = "cpu_challenger_league_control_cost.rs"]
mod control_cost;
#[cfg(test)]
#[path = "cpu_challenger_league_control_cost_tests.rs"]
mod control_cost_tests;
#[path = "cpu_challenger_league_control_report.rs"]
mod control_report;
#[cfg(test)]
#[path = "cpu_challenger_league_cost_probe.rs"]
mod cost_probe;
#[path = "cpu_challenger_league_diagnostics.rs"]
mod diagnostics;
#[path = "cpu_challenger_league_diagnostics_format.rs"]
mod diagnostics_format;
#[cfg(test)]
#[path = "cpu_challenger_league_diagnostics_tests.rs"]
mod diagnostics_tests;
#[cfg(test)]
#[path = "cpu_challenger_league_goal_tests.rs"]
mod goal_tests;
#[path = "cpu_challenger_league_input.rs"]
mod input;
#[cfg(test)]
#[path = "cpu_challenger_league_input_tests.rs"]
mod input_tests;
#[path = "cpu_challenger_league_intervention.rs"]
mod intervention;
#[cfg(test)]
#[path = "cpu_challenger_league_intervention_acceptance_tests.rs"]
mod intervention_acceptance_tests;
#[path = "cpu_challenger_league_intervention_capture.rs"]
mod intervention_capture;
#[cfg(test)]
#[path = "cpu_challenger_league_intervention_capture_tests.rs"]
mod intervention_capture_tests;
#[path = "cpu_challenger_league_intervention_replay.rs"]
mod intervention_replay;
#[cfg(test)]
#[path = "cpu_challenger_league_intervention_replay_tests.rs"]
mod intervention_replay_tests;
#[path = "cpu_challenger_league_intervention_scope.rs"]
mod intervention_scope;
#[cfg(test)]
#[path = "cpu_challenger_league_intervention_tape_tests.rs"]
mod intervention_tape_tests;
#[path = "cpu_challenger_league_intervention_tapes.rs"]
mod intervention_tapes;
#[cfg(test)]
#[path = "cpu_challenger_league_intervention_test_support.rs"]
mod intervention_test_support;
#[cfg(test)]
#[path = "cpu_challenger_league_control_integration_tests.rs"]
mod laboratory_control_cost_tests;
#[cfg(test)]
#[path = "cpu_challenger_league_projection_cost_tests.rs"]
mod laboratory_projection_cost_tests;
#[path = "cpu_challenger_league_memory_probe.rs"]
mod memory_probe;
#[path = "cpu_challenger_league_memory_probe_tests.rs"]
mod memory_probe_tests;
#[path = "cpu_challenger_league_metrics.rs"]
mod metrics;
#[path = "cpu_challenger_league_observation_cost.rs"]
mod observation_cost;
#[cfg(test)]
#[path = "cpu_challenger_league_observation_cost_tests.rs"]
mod observation_cost_tests;
#[path = "cpu_challenger_league_program.rs"]
mod program;
#[path = "cpu_challenger_league_projection_cost.rs"]
mod projection_cost;
#[path = "cpu_challenger_league_publish.rs"]
mod publish;
#[path = "cpu_challenger_league_reactive.rs"]
mod reactive_side;
#[path = "cpu_challenger_league_report.rs"]
mod report;
#[path = "cpu_challenger_league_runtime.rs"]
mod runtime;
#[path = "cpu_challenger_league_search.rs"]
mod search_side;
#[path = "cpu_challenger_league_service_cost.rs"]
mod service_cost;
#[cfg(test)]
#[path = "cpu_challenger_league_service_cost_tests.rs"]
mod service_cost_tests;
#[cfg(test)]
#[path = "cpu_challenger_league_tests.rs"]
mod tests;
#[path = "cpu_challenger_league_trace.rs"]
mod trace;
#[path = "cpu_challenger_league_update_collector.rs"]
mod update_collector;
#[path = "cpu_challenger_league_update_collector_finish.rs"]
mod update_collector_finish;
#[path = "cpu_challenger_league_update_collector_snapshot.rs"]
mod update_collector_snapshot;
#[cfg(test)]
#[path = "cpu_challenger_league_update_collector_tests.rs"]
mod update_collector_tests;
#[path = "cpu_challenger_league_update_delta.rs"]
mod update_delta;
#[cfg(test)]
#[path = "cpu_challenger_league_update_delta_tests.rs"]
mod update_delta_tests;
#[cfg(test)]
#[path = "cpu_challenger_league_update_integration_tests.rs"]
mod update_integration_tests;
#[cfg(test)]
#[path = "cpu_challenger_league_update_legacy_tests.rs"]
mod update_legacy_tests;
#[path = "cpu_challenger_league_update_reconcile.rs"]
mod update_reconcile;
#[path = "cpu_challenger_league_update_series.rs"]
mod update_series;
#[cfg(test)]
#[path = "cpu_challenger_league_update_series_tests.rs"]
mod update_series_tests;
#[path = "cpu_challenger_league_update_setup.rs"]
mod update_setup;
#[path = "cpu_challenger_league_wait_metrics.rs"]
mod wait_metrics;
#[cfg(test)]
#[path = "cpu_challenger_league_wait_metrics_runtime_tests.rs"]
mod wait_metrics_runtime_tests;
#[cfg(test)]
#[path = "cpu_challenger_league_wait_metrics_tests.rs"]
mod wait_metrics_tests;
#[path = "cpu_challenger_league_worker_cost.rs"]
mod worker_cost;
#[cfg(test)]
#[path = "cpu_challenger_league_worker_cost_tests.rs"]
mod worker_cost_tests;

pub(super) use authentic_cost::{AuthenticProjectionCost, AuthenticSubmissionCost};
pub(super) use control_cost::PhaseControlCost;
pub(super) use control_report::LaboratoryControlCost;
pub(super) use metrics::{
    ControllerRefusalReasons, QueueMetrics, RouteTimingRecord, ScheduleRecord, SideMetrics,
    SpawnRecord,
};
pub(super) use observation_cost::AuthenticObservationCost;
pub(super) use projection_cost::LaboratoryProjectionCost;
pub(super) use service_cost::AuthenticServiceCost;
pub(super) use worker_cost::AuthenticWorkerCost;

pub(super) const LEAGUE_UPDATE_CAP: u64 = 10_800;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Focal {
    Search,
    Hard70,
}

impl Focal {
    pub(super) const fn identity(self) -> &'static str {
        match self {
            Self::Search => "experiment-search-v1",
            Self::Hard70 => "hard-v70-authentic-driver",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum ReferenceProfile {
    Hard70,
    Standard62,
    AggressiveReactive,
}

impl ReferenceProfile {
    pub(super) const fn authentic_profile(self) -> Option<CpuProfile> {
        match self {
            Self::Hard70 => Some(CpuProfile::HARD_V70),
            Self::Standard62 => Some(CpuProfile::RECOVERY_V62_STANDARD),
            Self::AggressiveReactive => None,
        }
    }

    pub(super) const fn identity(self) -> &'static str {
        match self {
            Self::Hard70 => "hard-v70-authentic-driver",
            Self::Standard62 => "standard-v62-authentic-driver",
            Self::AggressiveReactive => "aggressive-reactive-v2",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct LeagueCase {
    pub label: &'static str,
    pub arena_seed: u8,
    pub simulation_seed: u8,
    pub focal_seed: u8,
    pub reference_seed: u8,
    pub focal: Focal,
    pub focal_seat: SeatId,
    pub reference: ReferenceProfile,
}

impl LeagueCase {
    pub(super) fn reference_seat(self) -> SeatId {
        match self.focal_seat {
            SeatId::One => SeatId::Two,
            SeatId::Two => SeatId::One,
            SeatId::Three | SeatId::Four => unreachable!("league is two-player"),
        }
    }

    pub(super) fn authentic_profile(self, seat: SeatId) -> Option<CpuProfile> {
        if seat == self.focal_seat {
            match self.focal {
                Focal::Search => None,
                Focal::Hard70 => Some(CpuProfile::HARD_V70),
            }
        } else {
            self.reference.authentic_profile()
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct LeagueReport {
    pub experiment_identity: &'static str,
    pub delivery_mode: &'static str,
    pub case_label: &'static str,
    pub arena_seed: u8,
    pub simulation_seed: u8,
    pub focal_seed: u8,
    pub reference_seed: u8,
    pub focal: Focal,
    pub focal_seat: &'static str,
    pub reference_seat: &'static str,
    pub reference_identity: &'static str,
    pub controller_identities: [&'static str; 2],
    pub controller_rng_fingerprints: [Option<u8>; 2],
    pub observation_interval_updates: u64,
    pub shared_mailbox_delay_updates: u64,
    pub reference_delays_are_intrinsic: bool,
    pub controller_cost_attribution: &'static str,
    pub controller_cost_coverage: &'static str,
    pub non_exempt_stall_metrics_available: bool,
    pub finite_wait_metrics_available: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wait_metric_cost_coverage: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wait_metric_start_capture_time_nanos: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authentic_submission_cost: Option<AuthenticSubmissionCost>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authentic_projection_cost: Option<AuthenticProjectionCost>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authentic_observation_cost: Option<AuthenticObservationCost>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authentic_service_cost: Option<AuthenticServiceCost>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authentic_worker_cost: Option<AuthenticWorkerCost>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub laboratory_projection_cost: Option<LaboratoryProjectionCost>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub laboratory_control_cost: Option<LaboratoryControlCost>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update_cost: Option<update_series::UpdateCostReport>,
    pub spawns: [SpawnRecord; 2],
    pub schedule: Vec<ScheduleRecord>,
    pub sides: [SideMetrics; 2],
    pub queue: QueueMetrics,
    pub running_updates: u64,
    pub terminal: bool,
    pub censored: bool,
    pub round_result: Option<String>,
    pub human_actions: u64,
    pub cpu_actions: u64,
    pub empty_cpu_provenance: bool,
    pub outstanding_controllers: usize,
    pub pending_queue_after_drain: usize,
    pub shadow_exact: bool,
    pub replay_exact: bool,
    pub physical_subset_fingerprint: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decision_diagnostics: Option<Vec<diagnostics::DecisionDiagnostic>>,
}

pub(super) fn run(case: LeagueCase, update_cap: u64) -> Result<LeagueReport, String> {
    runtime::run(case, update_cap.min(LEAGUE_UPDATE_CAP), None, true)
}

pub(super) fn run_with_authentic_cost(
    case: LeagueCase,
    update_cap: u64,
) -> Result<LeagueReport, String> {
    runtime::run_with_authentic_cost(case, update_cap.min(LEAGUE_UPDATE_CAP))
}

fn run_with_death_intervention(
    case: LeagueCase,
    update_cap: u64,
) -> Result<(LeagueReport, intervention::DeathInterventionReport), String> {
    let (report, capture) =
        runtime::run_with_intervention_capture(case, update_cap.min(LEAGUE_UPDATE_CAP))?;
    Ok((report, intervention::evaluate_capture(capture)))
}

pub(super) fn run_with_diagnostics(
    case: LeagueCase,
    update_cap: u64,
    decision_limit: usize,
) -> Result<LeagueReport, String> {
    runtime::run(
        case,
        update_cap.min(LEAGUE_UPDATE_CAP),
        Some(decision_limit.clamp(1, 80)),
        true,
    )
}

pub(super) const fn seat_name(seat: SeatId) -> &'static str {
    match seat {
        SeatId::One => "one",
        SeatId::Two => "two",
        SeatId::Three => "three",
        SeatId::Four => "four",
    }
}

pub(super) fn execution_tick(observed: Tick) -> Result<Tick, String> {
    observed
        .0
        .checked_add(1)
        .map(Tick)
        .ok_or_else(|| "league observation clock overflow".to_owned())
}
