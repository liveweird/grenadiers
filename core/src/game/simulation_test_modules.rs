// Test-only child declarations stay in the simulation module's private namespace so
// these tests retain access to private implementation details and their existing names.
#[path = "bomb_order_acceptance_tests.rs"]
mod bomb_order_acceptance_tests;
#[path = "bomb_trigger_tests.rs"]
mod bomb_trigger_tests;
#[path = "bracelet_geometry_proof_tests.rs"]
mod bracelet_geometry_proof_tests;
#[path = "bracelet_history_proof_tests.rs"]
mod bracelet_history_proof_tests;
#[path = "bracelet_phase_proof_tests.rs"]
mod bracelet_phase_proof_tests;
#[path = "bracelet_test_support.rs"]
mod bracelet_test_support;
#[path = "bracelet_tests.rs"]
mod bracelet_tests;
#[path = "simulation_constructor_tests.rs"]
mod constructor_tests;
#[path = "cpu_punch_route_tests.rs"]
mod cpu_punch_route_tests;
#[path = "contact_punch_tests.rs"]
mod contact_punch_tests;
#[path = "contact_punch_edge_tests.rs"]
mod contact_punch_edge_tests;
#[path = "contact_punch_lifecycle_tests.rs"]
mod contact_punch_lifecycle_tests;
#[path = "contact_punch_latch_tests.rs"]
mod contact_punch_latch_tests;
#[path = "damage_tests.rs"]
mod damage_tests;
#[path = "flame_tests.rs"]
mod flame_tests;
#[path = "golden_flame_tests.rs"]
mod golden_flame_tests;
#[path = "simulation/invisibility_cloak_acceptance_tests.rs"]
mod invisibility_cloak_acceptance_tests;
#[path = "item_foundation_tests.rs"]
mod item_foundation_tests;
#[path = "kick_validation_tests.rs"]
mod kick_validation_tests;
#[path = "lair_foundation_tests.rs"]
mod lair_foundation_tests;
#[path = "lair_clearance_state_tests.rs"]
mod lair_clearance_state_tests;
#[path = "lair_review_tests.rs"]
mod lair_review_tests;
#[path = "lair_respawn_tests.rs"]
mod lair_respawn_tests;
#[path = "mob_navigation_policy_tests.rs"]
mod mob_navigation_policy_tests;
#[path = "mob_reward_tests.rs"]
mod mob_reward_tests;
#[path = "mob_reward_spike_tests.rs"]
mod mob_reward_spike_tests;
#[path = "simulation/landmine_acceptance_tests.rs"]
mod landmine_acceptance_tests;
#[path = "simulation/landmine_capacity_v9_tests.rs"]
mod landmine_capacity_v9_tests;
#[path = "simulation/landmine_route_tests.rs"]
mod landmine_route_tests;
#[path = "simulation/landmine_tests.rs"]
mod landmine_tests;
#[path = "multiplayer_headless_tests.rs"]
mod multiplayer_headless_tests;
#[path = "multiplayer_item_behavior_tests.rs"]
mod multiplayer_item_behavior_tests;
#[path = "multiplayer_item_tests.rs"]
mod multiplayer_item_tests;
#[path = "multiplayer_interaction_tests.rs"]
mod multiplayer_interaction_tests;
#[path = "multiplayer_teleporter_tests.rs"]
mod multiplayer_teleporter_tests;
#[path = "participation_tests.rs"]
mod participation_tests;
#[path = "multiplayer_kick_tests.rs"]
mod multiplayer_kick_tests;
#[path = "oil_proof_tests.rs"]
mod oil_proof_tests;
#[path = "pickup_tests.rs"]
mod pickup_tests;
#[path = "placement_tests.rs"]
mod placement_tests;
#[path = "projection_tests.rs"]
mod projection_tests;
#[path = "punch_claim_proof_tests.rs"]
mod punch_claim_proof_tests;
#[path = "punch_cooldown_proof_tests.rs"]
mod punch_cooldown_proof_tests;
#[path = "punch_interaction_proof_tests.rs"]
mod punch_interaction_proof_tests;
#[path = "punch_rollback_tests.rs"]
mod punch_rollback_tests;
#[path = "punch_target_tests.rs"]
mod punch_target_tests;
#[path = "punch_tests.rs"]
mod punch_tests;
#[path = "punch_validation_tests.rs"]
mod punch_validation_tests;
#[path = "punch_wave_proof_tests.rs"]
mod punch_wave_proof_tests;
#[path = "punch_wave_tests.rs"]
mod punch_wave_tests;
#[path = "round_result_tests.rs"]
mod round_result_tests;
#[path = "short_fuse_tests.rs"]
mod short_fuse_tests;
#[path = "step_event_tests.rs"]
mod step_event_tests;
#[path = "stopwatch_interaction_tests.rs"]
mod stopwatch_interaction_tests;
#[cfg(feature = "cpu-experiments")]
#[path = "simulation_next_freeze_tests.rs"]
mod simulation_next_freeze_tests;
#[path = "simulation/stopwatch_route_tests.rs"]
mod stopwatch_route_tests;
#[path = "stopwatch_tests.rs"]
mod stopwatch_tests;
#[path = "storm_cloud_tests.rs"]
mod storm_cloud_tests;
#[path = "storm_contact_tests.rs"]
mod storm_contact_tests;
#[path = "storm_golden_tests.rs"]
mod storm_golden_tests;
#[path = "storm_test_support.rs"]
mod storm_test_support;
#[path = "spike_pit_state_tests.rs"]
mod spike_pit_state_tests;
#[path = "spike_pit_contact_tests.rs"]
mod spike_pit_contact_tests;
#[path = "spike_pit_mob_tests.rs"]
mod spike_pit_mob_tests;
#[path = "simulation/teleporter_acceptance_tests.rs"]
mod teleporter_acceptance_tests;
#[path = "simulation/teleporter_route_tests.rs"]
mod teleporter_route_tests;
#[path = "teleporter_tests.rs"]
mod teleporter_tests;
#[path = "simulation_test_support.rs"]
mod test_support;
#[path = "simulation_tests.rs"]
mod tests;
#[path = "upgrade_tests.rs"]
mod upgrade_tests;
#[path = "simulation/wall_pass_contract_tests.rs"]
mod wall_pass_contract_tests;
#[path = "simulation/wall_pass_route_tests.rs"]
mod wall_pass_route_tests;
#[path = "wall_pass_tests.rs"]
mod wall_pass_tests;

#[path = "teleport_marker_tests.rs"]
mod teleport_marker_tests;
#[path = "rules9_player_collision_tests.rs"]
mod rules9_player_collision_tests;
