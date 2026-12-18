//! Deterministic, bounded UtilityV1 policy.

mod equipment;
mod execution;
mod goals;
mod hazards;
mod movement;
mod pit_avoidance;
mod pit_planner;
mod placement;
mod planner;
mod pressure_mode;
mod teleporter_guidance;
mod teleporter_guidance_v50;
mod types;
pub(crate) use types::{MobGraphIntent, MobGraphPhase};

#[cfg(feature = "cpu-experiments")]
pub(crate) use goals::pickup_value;

pub use execution::{EscapeExecution, follow_checked_escape, follow_committed_escape};
pub use pit_planner::{
    plan_farm_pits_v52, plan_hard_farm_pits_v53, plan_hard_pits_cautious_v53,
    plan_spike_pits_cautious_v52,
};
pub(crate) use pit_planner::{
    plan_hard_farm_exit_pressure_v58, plan_hard_farm_yield_v59, plan_hard_opportunity_v70,
    plan_hard_pickup_contention_v66, plan_hard_pits_exit_pressure_v58, plan_hard_pits_yield_v59,
    plan_hard_prebirth_farm_v75, plan_hard_progress_v69,
};
pub use planner::plan;
pub(crate) use planner::{
    plan_farm_v38, plan_hard_farm_v39, plan_hard_v28, plan_lairs, plan_respawn, plan_respawn_v23,
    plan_respawn_v24, plan_respawn_v25, plan_spike_pits_v26,
};
pub(crate) use pressure_mode::{
    FarmOriginMode, GoalModes, OpeningMode, PickupMode, PressureMode, ProgressMode,
};
pub(crate) use teleporter_guidance::teleporter_guidance;
pub(crate) use teleporter_guidance_v50::teleporter_guidance_v50;
pub use types::{
    ControlPlan, FAILED_TARGET_DEFER_TICKS, GoalKind, GoalMemory, IntentDebugSummary,
    MAX_HOLD_TICKS, MAX_RECENT_CELLS, MAX_ROUTE_CELLS, PolicyError, STRATEGIC_COMMITMENT_TICKS,
    STRATEGIC_PROGRESS_TICKS, StrategicIntent, StrategicObjectiveKind, StrategicPhase,
    StrategicSwitchReason, StrategicTarget, UtilityMemory,
};

#[cfg(test)]
mod committed_execution_sim_tests;
#[cfg(test)]
mod equipment_goal_tests;
#[cfg(test)]
mod execution_tests;
#[cfg(test)]
mod goal_game_tests;
#[cfg(test)]
mod goal_tests;
#[cfg(test)]
mod hard_approach_progress_diagnostic_tests;
#[cfg(test)]
mod hard_opening_opportunity_tests;
#[cfg(test)]
mod hard_v28_goal_tests;
#[cfg(test)]
mod ordinary_turn_tests;
#[cfg(test)]
mod pit_avoidance_tests;
#[cfg(test)]
mod rules_v9_goal_tests;
#[cfg(test)]
mod simulation_tests;
#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod wall_pass_tests;
#[cfg(test)]
mod weapon_goal_tests;
