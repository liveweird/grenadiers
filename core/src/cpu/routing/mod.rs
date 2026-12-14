//! Bounded time-aware routing over recipient-visible hazard forecasts.

mod bracelet_guard;
mod contact_punch_guard;
mod continuation;
mod continuation_candidates;
mod continuation_contact;
mod continuation_proof;
mod continuation_renewal;
#[cfg(test)]
mod continuation_renewal_tests;
mod continuation_types;
mod motion;
mod pickup_pulse;
mod pit_avoidance;
mod plant;
mod plant_diagnostic;
mod plant_types;
mod pulse;
mod pulse_geometry;
mod pulse_suffix;
mod pulse_support;
mod punch;
mod punch_types;
mod respawn_pulse;
mod route;
mod route_checks;
mod route_expand;
mod route_hints;
mod route_priority;
mod route_replay;
mod route_time;
mod route_types;
mod safety;
mod spike_pits;
pub(crate) mod storm;
mod teleporter_step;
mod teleporter_step_geometry;
mod teleporter_step_proof;
mod teleporter_step_types;
mod types;
mod validation;

pub use plant_types::{PlannedBomb, PlantCertificate, PlantFailure, PlantPresence, PlantRequest};
pub use punch_types::{PunchCertificate, PunchFailure, PunchOutcome, PunchRequest};
pub use route_types::{
    MAX_ROUTE_EXPANSIONS, MAX_ROUTE_STEPS, RouteCertificate, RouteLane, RouteLimits, RouteRequest,
    RouteStep,
};
pub use spike_pits::SpikePitGuard;
pub use teleporter_step::{certify_teleporter_step, certify_teleporter_step_v50};
pub use teleporter_step_types::{TeleporterStep, TeleporterStepPhase, TeleporterStepRequest};
pub use types::{PoseBounds, PulseLease, PulseRequest, RouteAssurance, RouteFailure, RouteMode};

pub(crate) use bracelet_guard::BraceletGuard;
#[cfg(test)]
pub(crate) use continuation::certify_nominal_for_test;
pub(crate) use continuation::{certify_continuation, certify_continuation_v62};
pub(crate) use continuation_candidates::continuation_candidates;
pub(crate) use continuation_candidates::continuation_candidates_v62;
pub use continuation_renewal::CONTINUATION_RENEWAL_ALLOWANCE;
pub(crate) use continuation_renewal::{PreparedFrame, PreparedGrant, PreparedHold};
pub use continuation_types::ContinuationCertificate;
pub(crate) use continuation_types::{ContinuationRequest, NominalLeg};
pub(crate) use teleporter_step_geometry::max_travel as teleporter_max_travel;

pub(crate) use pickup_pulse::{certify_lair_contact_pulse, certify_pickup_pulse};
pub(crate) use pit_avoidance::avoids_new_pit_contact as pit_clear;
pub(crate) use plant::{
    derive_bomb_modifiers, plan_lair_ordinary_plant, plan_lair_ordinary_plant_to_refuge,
    plan_lair_reactive_ordinary_plant, plan_lair_timed_weapon_plant,
};
pub use plant::{plan_ordinary_plant, plan_timed_weapon_plant};
pub(crate) use plant_diagnostic::derive_lair_plant_placement;
pub(crate) use pulse::{
    PulseOriginGrace, STOPPED_PUBLICATION_TICKS, certify_escape_pulse, certify_lair_escape_pulse,
};
pub use pulse::{certify_lair_pulse, certify_pulse};
pub use punch::plan_punch;
pub(crate) use respawn_pulse::certify_respawn_pulse;
pub(crate) use route::plan_respawn_route;
pub use route::plan_route;

pub(crate) const CERTIFIED_MOVE_UPDATES: u8 = 12;
pub(crate) const MIN_FINAL_STOP_UPDATES: u64 = 10;

#[cfg(test)]
#[path = "tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "boundary_tests.rs"]
mod boundary_tests;

#[cfg(test)]
#[path = "route_tests.rs"]
mod route_tests;

#[cfg(test)]
mod route_terminal_tests;

#[cfg(test)]
#[path = "motion_regression_tests.rs"]
mod motion_regression_tests;

#[cfg(test)]
mod contact_punch_state_tests;

#[cfg(test)]
mod continuation_tests;

#[cfg(test)]
#[path = "plant_tests.rs"]
pub(crate) mod plant_tests;

#[cfg(test)]
#[path = "plant_failure_tests.rs"]
mod plant_failure_tests;

#[cfg(test)]
#[path = "punch_tests.rs"]
mod punch_tests;

#[cfg(test)]
mod multiplayer_punch_tests;

#[cfg(test)]
#[path = "weapon_plant_tests.rs"]
mod weapon_plant_tests;

#[cfg(test)]
#[path = "wall_pass_plant_tests.rs"]
mod wall_pass_plant_tests;

#[cfg(test)]
mod storm_tests;

#[cfg(test)]
mod storm_execution_tests;

#[cfg(test)]
mod teleporter_step_tests;

#[cfg(test)]
mod teleporter_step_outcome_tests;

#[cfg(test)]
mod teleporter_step_hazard_tests;

#[cfg(test)]
mod teleporter_step_disabled_tests;

#[cfg(test)]
pub(crate) mod teleporter_step_v50_fixture;

#[cfg(test)]
mod teleporter_step_v50_tests;
