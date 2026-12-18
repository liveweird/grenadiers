use crate::cpu::policy::{FarmOriginMode, GoalModes};
use crate::cpu::{Observation, VisibleActor, WorkBudget};
use crate::game::arena::ARENA_CELL_COUNT;
use crate::game::{CellId, Position, Tick};

use super::super::{
    FAILED_TARGET_DEFER_TICKS, STRATEGIC_COMMITMENT_TICKS, STRATEGIC_PROGRESS_TICKS,
    StrategicIntent, StrategicObjectiveKind, StrategicPhase, StrategicSwitchReason,
    StrategicTarget, UtilityMemory,
};
use super::{cell_index, pickup_value, search_map};

#[path = "goals_v58_exit_pressure.rs"]
mod exit_pressure;
#[path = "goals_v70_farm_opportunity.rs"]
mod farm_opportunity;
#[path = "goals_v59_farm_yield.rs"]
mod farm_yield;
#[path = "goals_v66_pickup_contention.rs"]
mod pickup_contention;
#[path = "goals_v75_prebirth_farm.rs"]
mod prebirth_farm;
#[path = "goals_v28_pressure.rs"]
mod pressure;
#[path = "goals_v24_reachable.rs"]
mod reachability;
pub(in crate::cpu::policy) use reachability::reachable;

#[path = "goals_v24_order.rs"]
mod order;
use order::{add_ticks, fallback, position_distance, target_order};

#[path = "goals_v24_validation.rs"]
mod validation;
use validation::validate_previous;

#[path = "goals_v24_farm.rs"]
mod farm;

#[path = "goals_v24_versions.rs"]
mod versions;
pub(in crate::cpu::policy) use versions::{
    select, select_pits, select_pits_v59_modes, select_v25, select_v28, select_v38,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::cpu::policy) struct GuidanceV24 {
    pub first_step: CellId,
    pub intent: StrategicIntent,
    pub failed_target: Option<(StrategicTarget, Tick)>,
}

#[derive(Clone, Copy)]
pub(super) struct Candidate {
    pub objective: StrategicObjectiveKind,
    pub target: StrategicTarget,
    pub approach: CellId,
    pub score: u8,
    pub distance: u16,
    pub first_step: CellId,
}

pub(in crate::cpu::policy) type DistanceMap = [Option<u16>; ARENA_CELL_COUNT];
pub(in crate::cpu::policy) type FirstStepMap = [Option<CellId>; ARENA_CELL_COUNT];

#[allow(
    clippy::too_many_arguments,
    reason = "Keep archived goal and opt-in recovery switches explicit"
)]
fn select_inner(
    observation: &Observation,
    actor: &VisibleActor,
    current: CellId,
    memory: &UtilityMemory,
    work: &mut WorkBudget,
    failed_plant_recovery: bool,
    goal_modes: GoalModes,
    farm_origin_recovery: bool,
    avoid_pits: bool,
) -> Option<GuidanceV24> {
    let mut map = search_map(
        observation,
        actor,
        current,
        !goal_modes.pressure.enabled(),
        work,
    )?;
    let pit_sites = if avoid_pits {
        super::super::pit_avoidance::block_search_map(observation, &mut map, work)?
    } else {
        super::super::pit_avoidance::PitMask::EMPTY
    };
    let (distance, first_step) = reachable(observation, current, &map, work)?;
    let mut candidates = Vec::new();
    for pickup in &observation.parts().pickups {
        if pit_sites.contains(observation, pickup.cell) {
            continue;
        }
        let index = cell_index(observation, pickup.cell)?;
        let Some(score) = pickup_value(observation, actor, pickup.kind) else {
            continue;
        };
        if let Some(distance) = distance[index] {
            candidates.push(Candidate {
                objective: StrategicObjectiveKind::Collect,
                target: StrategicTarget::Pickup {
                    cell: pickup.cell,
                    kind: pickup.kind,
                },
                approach: pickup.cell,
                score,
                distance,
                first_step: first_step[index]?,
            });
        }
    }
    let failed_farm_approach = farm_origin_recovery
        .then(|| memory.failed_farm_approach())
        .flatten()
        .filter(|(_, until)| observation.parts().tick < *until)
        .map(|(cell, _)| cell);
    for &block in &observation.parts().arena.blocks {
        farm::add_firing_candidates(
            observation,
            block,
            StrategicObjectiveKind::Farm,
            StrategicTarget::Block { cell: block },
            2,
            &distance,
            &first_step,
            &pit_sites,
            &mut candidates,
            failed_farm_approach,
        );
    }
    let mut pressure_remainder = None;
    if goal_modes.pressure.enabled() {
        let pressure = pressure::candidates(
            observation,
            actor,
            pressure::PressureMaps {
                distance: &distance,
                first_step: &first_step,
                search: &map,
                pits: &pit_sites,
            },
            goal_modes.pressure,
            work,
        );
        candidates.extend(pressure.candidates);
        pressure_remainder = pressure.remainder;
    }
    pressure::add_legacy_candidates(
        observation,
        actor,
        &distance,
        &first_step,
        &pit_sites,
        &mut candidates,
    );
    candidates.sort_unstable_by_key(|candidate| {
        (
            std::cmp::Reverse(candidate.score),
            candidate.distance,
            candidate.approach.row,
            candidate.approach.column,
            target_order(candidate.target),
        )
    });
    candidates.dedup_by_key(|candidate| candidate.target);
    let retained_failure = memory
        .failed_target()
        .filter(|(_, until)| observation.parts().tick < *until);
    if let Some((failed, _)) = retained_failure {
        candidates.retain(|candidate| candidate.target != failed);
    }

    let previous = memory.strategic_intent();
    let mut reason = StrategicSwitchReason::Initial;
    let mut promote = |candidate, excluded| {
        farm_opportunity::promote_fresh(goal_modes.opening, candidate, &candidates, excluded, work)
    };
    let chosen = if let Some(previous) = previous {
        let valid = validate_previous(observation, previous.target);
        let retained = candidates
            .iter()
            .copied()
            .find(|candidate| candidate.target == previous.target);
        if let Some(mut retained) = retained.filter(|_| valid.is_ok()) {
            if goal_modes.farm_origin == FarmOriginMode::VisibleYield {
                retained = farm_yield::retain_previous(
                    observation,
                    previous,
                    retained,
                    pressure::PressureMaps {
                        distance: &distance,
                        first_step: &first_step,
                        search: &map,
                        pits: &pit_sites,
                    },
                    failed_farm_approach,
                );
            }
            let progress_approach = if goal_modes.farm_origin == FarmOriginMode::VisibleYield {
                Some(retained.approach)
            } else {
                previous.approach_cell
            };
            let progressed = (goal_modes.progress == super::super::ProgressMode::Legacy
                || actor.position != previous.last_cpu_position)
                && (retained.distance < previous.last_distance
                    || progress_approach.is_some_and(|approach| {
                        actor.position != previous.last_cpu_position
                            && position_distance(actor.position, Position::center(approach))
                                < position_distance(
                                    previous.last_cpu_position,
                                    Position::center(approach),
                                )
                    }));
            let suspended = matches!(
                previous.phase,
                StrategicPhase::Plant
                    | StrategicPhase::Escape
                    | StrategicPhase::Evade
                    | StrategicPhase::Waiting
            );
            let stalled =
                !suspended && observation.parts().tick >= previous.progress_deadline && !progressed;
            let better = candidates.first().copied().filter(|candidate| {
                candidate.target != previous.target
                    && observation.parts().tick >= previous.committed_until
                    && candidate.score >= previous.score.saturating_add(2)
            });
            if stalled {
                reason = StrategicSwitchReason::Stalled;
                candidates
                    .iter()
                    .copied()
                    .find(|candidate| candidate.target != previous.target)
                    .map(|candidate| promote(candidate, Some(previous.target)))
                    .or(Some(retained))
            } else if let Some(better) = better {
                reason = StrategicSwitchReason::BetterOpportunity;
                Some(better)
            } else {
                return Some(GuidanceV24 {
                    first_step: if previous.phase == StrategicPhase::Waiting {
                        current
                    } else {
                        retained.first_step
                    },
                    failed_target: retained_failure,
                    intent: StrategicIntent {
                        approach_cell: Some(retained.approach),
                        observation_tick: observation.parts().tick,
                        last_distance: retained.distance,
                        last_cpu_position: actor.position,
                        progress_deadline: if progressed {
                            add_ticks(observation.parts().tick, STRATEGIC_PROGRESS_TICKS)
                        } else {
                            previous.progress_deadline
                        },
                        phase: match previous.phase {
                            StrategicPhase::Reengage => StrategicPhase::Approach,
                            StrategicPhase::Evade => StrategicPhase::Reengage,
                            phase => phase,
                        },
                        last_switch_reason: if previous.phase == StrategicPhase::Evade {
                            StrategicSwitchReason::Resumed
                        } else {
                            previous.last_switch_reason
                        },
                        ..previous
                    },
                });
            }
        } else {
            reason = if failed_plant_recovery
                && retained_failure.is_some_and(|(target, _)| target == previous.target)
            {
                StrategicSwitchReason::Stalled
            } else {
                valid.err().unwrap_or(StrategicSwitchReason::TargetInvalid)
            };
            candidates
                .first()
                .copied()
                .map(|candidate| promote(candidate, None))
        }
    } else {
        candidates
            .first()
            .copied()
            .map(|candidate| promote(candidate, None))
    };

    if let Some(mut chosen) = chosen {
        if goal_modes.pickup == crate::cpu::policy::PickupMode::VisibleContention {
            chosen = pickup_contention::promote_fresh(
                observation,
                actor,
                chosen,
                &candidates,
                &pit_sites,
                work,
            );
        }
        if goal_modes.farm_origin == FarmOriginMode::VisibleYield
            && let Some(remainder) = &mut pressure_remainder
        {
            chosen = farm_yield::promote_fresh(
                observation,
                chosen,
                pressure::PressureMaps {
                    distance: &distance,
                    first_step: &first_step,
                    search: &map,
                    pits: &pit_sites,
                },
                failed_farm_approach,
                remainder,
                work,
            );
        }
        if goal_modes.opening == super::super::OpeningMode::PrebirthFarmOpportunity {
            chosen = prebirth_farm::prefer_safer_fresh_farm(
                observation,
                actor,
                chosen,
                &candidates,
                (reason == StrategicSwitchReason::Stalled)
                    .then(|| previous.map(|intent| intent.target))
                    .flatten(),
                work,
            );
        }
        let tick = observation.parts().tick;
        return Some(GuidanceV24 {
            first_step: chosen.first_step,
            failed_target: if reason == StrategicSwitchReason::Stalled {
                previous.map(|intent| (intent.target, add_ticks(tick, FAILED_TARGET_DEFER_TICKS)))
            } else {
                retained_failure
            },
            intent: StrategicIntent {
                objective: chosen.objective,
                target: chosen.target,
                approach_cell: Some(chosen.approach),
                phase: StrategicPhase::Approach,
                last_switch_reason: reason,
                observation_tick: tick,
                score: chosen.score,
                committed_until: add_ticks(tick, STRATEGIC_COMMITMENT_TICKS),
                progress_deadline: add_ticks(tick, STRATEGIC_PROGRESS_TICKS),
                last_distance: chosen.distance,
                last_cpu_position: actor.position,
                deferred_until: (reason == StrategicSwitchReason::Stalled)
                    .then(|| add_ticks(tick, FAILED_TARGET_DEFER_TICKS)),
            },
        });
    }

    let tick = observation.parts().tick;
    let fallback = fallback(current, observation, &map, work);
    Some(GuidanceV24 {
        first_step: fallback.unwrap_or(current),
        failed_target: retained_failure,
        intent: StrategicIntent {
            objective: if fallback.is_some() {
                StrategicObjectiveKind::Explore
            } else {
                StrategicObjectiveKind::Wait
            },
            target: fallback.map_or(StrategicTarget::None, |cell| StrategicTarget::Tile { cell }),
            approach_cell: fallback,
            phase: if fallback.is_some() {
                StrategicPhase::Approach
            } else {
                StrategicPhase::Waiting
            },
            last_switch_reason: if reason == StrategicSwitchReason::Initial {
                StrategicSwitchReason::NoTargets
            } else {
                reason
            },
            observation_tick: tick,
            score: 0,
            committed_until: add_ticks(tick, STRATEGIC_COMMITMENT_TICKS),
            progress_deadline: add_ticks(tick, STRATEGIC_PROGRESS_TICKS),
            last_distance: u16::from(fallback.is_some()),
            last_cpu_position: actor.position,
            deferred_until: None,
        },
    })
}

#[cfg(test)]
#[path = "goals_v24_tests.rs"]
mod tests;
