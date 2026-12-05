use serde::Serialize;

use super::{program, wait_metrics};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct SideMetrics {
    pub movement_admitted: u64,
    pub bombs_admitted: u64,
    pub rejected_actions: u64,
    pub lease_stops: u64,
    pub fallback_stops: u64,
    pub refusals: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub controller_refusal_reasons: Option<ControllerRefusalReasons>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_program_diagnostics: Option<program::SearchProgramDiagnostics>,
    pub decisions: u64,
    pub alive_updates: u64,
    pub raw_stationary_updates: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finite_wait_metrics: Option<wait_metrics::FiniteWaitMetrics>,
    pub bombs_placed: u64,
    pub bombs_detonated: u64,
    pub alive_at_detonation: u64,
    pub pickups: u64,
    pub final_x: i32,
    pub final_y: i32,
    pub controller_work: Option<u64>,
    pub controller_time_nanos: Option<u64>,
    pub planner_jobs_dequeued: u64,
    pub planner_jobs_timed: u64,
    pub rng_draws: u64,
    pub route_timing: Vec<RouteTimingRecord>,
    pub continuation_first_admission_tick: Option<u64>,
    pub continuation_first_movement_tick: Option<u64>,
    pub continuation_first_completion_tick: Option<u64>,
    pub continuation_later_admission_observed: bool,
    pub continuation_cumulative_renewal_commits: u32,
    pub continuation_cumulative_maximum_renewal_work: u32,
    pub continuation_cumulative_command_commits: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct ControllerRefusalReasons {
    pub unsupported_scene: u64,
    pub strategic: u64,
    pub work_exhausted: u64,
    pub boundary_other: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct RouteTimingRecord {
    pub tick: u64,
    pub phase: String,
    pub status: String,
    pub invalidator: Option<String>,
    pub reactive_support: bool,
    pub escape_origin_after: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct SpawnRecord {
    pub seat: &'static str,
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct ScheduleRecord {
    pub seat: &'static str,
    pub publication_tick: u64,
    pub observed_tick: u64,
    pub earliest_mailbox_tick: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct QueueMetrics {
    pub dequeued: usize,
    pub delivered: usize,
    pub cancelled: usize,
    pub failed: usize,
    pub dropped: usize,
    pub work: u64,
    pub time_nanos: u64,
}
