use grenadiers_core::{
    cpu::{
        BombKnowledge, Intent, MemoryKey, Observation, ObservedActor, WorkBudget,
        experimental::{History, HistoryError, NoPlan, Objective, OwnAdmission, decide},
    },
    game::Tick,
};
use serde::Serialize;

use super::{
    AcceptedAdmission, AcceptedHistory, ChallengerController, ControllerDecision,
    ControllerProposal, ControllerRefusal,
    runner::{ChallengerCase, EpisodeReport, run},
};

#[path = "cpu_challenger_search_cases.rs"]
mod cases;
pub(super) use cases::{DEVELOPMENT_CASES, SMOKE_CASES};

#[path = "cpu_challenger_search_trace.rs"]
mod trace;
use trace::{MAX_STALL_TRACES, StallTrace};

#[cfg(test)]
#[path = "cpu_challenger_search_history_budget_tests.rs"]
mod search_history_budget_tests;

const HISTORY_WORK_LIMIT: u32 = 8_192;
const PLANNING_WORK_LIMIT: u32 = 65_536;
const HOLD_UPDATES: u8 = 3;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct SearchDiagnostics {
    pub bootstrap_stops: u64,
    pub basis_stops: u64,
    pub planning_decisions: u64,
    pub post_plant_planning_decisions: u64,
    pub history_records_ingested: u64,
    pub history_work_spent: u64,
    pub planning_work_spent: u64,
    pub combined_work_spent: u64,
    pub max_history_work_spent: u32,
    pub max_planning_work_spent: u32,
    pub completed_candidates: u64,
    pub model_updates: u64,
    pub unsupported_branches: u64,
    pub score_exhaustions: u64,
    pub rival_objectives: u64,
    pub pickup_objectives: u64,
    pub frontier_objectives: u64,
    pub no_objectives: u64,
    pub rival_unreachable_decisions: u64,
    pub unsupported_scene_refusals: u64,
    pub no_completed_candidate_refusals: u64,
    pub work_exhaustions: u64,
    pub history_failures: u64,
    pub stale_observation_resets: u64,
    pub world_resets: u64,
    pub admission_queue_resets: u64,
    pub chronology_resets: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct SearchEpisodeReport {
    pub episode: EpisodeReport,
    pub search: SearchDiagnostics,
    pub repeated_stall_traces: Vec<StallTrace>,
    pub limitation: &'static str,
}

#[derive(Default)]
pub(super) struct SearchController {
    key: Option<MemoryKey>,
    history: Option<History>,
    accepted_snapshot: Vec<AcceptedAdmission>,
    last_observation_tick: Option<Tick>,
    last_planned_position: Option<grenadiers_core::game::Position>,
    observed_physical_plant: bool,
    repeated_stall_traces: Vec<StallTrace>,
    diagnostics: SearchDiagnostics,
    last_core_diagnostics: Option<grenadiers_core::cpu::experimental::Diagnostics>,
    last_continuation: Option<bool>,
}

impl SearchController {
    pub(super) const fn diagnostics_for_test(&self) -> &SearchDiagnostics {
        &self.diagnostics
    }

    pub(super) const fn last_core_diagnostics_for_test(
        &self,
    ) -> Option<grenadiers_core::cpu::experimental::Diagnostics> {
        self.last_core_diagnostics
    }

    pub(super) const fn last_continuation_for_test(&self) -> Option<bool> {
        self.last_continuation
    }

    pub(super) const fn identity_for_test(&self) -> &'static str {
        "experiment-search-v1"
    }

    fn stop() -> ControllerDecision {
        ControllerDecision::Proposal(ControllerProposal {
            intent: Intent::STOP,
            hold_updates: HOLD_UPDATES,
        })
    }

    fn initialize(&mut self, key: MemoryKey, accepted: &AcceptedHistory, world_reset: bool) {
        self.key = Some(key);
        self.history = Some(History::new(key));
        self.anchor(accepted);
        self.last_observation_tick = None;
        self.last_planned_position = None;
        self.observed_physical_plant = false;
        self.last_core_diagnostics = None;
        self.last_continuation = None;
        if world_reset {
            self.diagnostics.world_resets += 1;
        } else {
            self.diagnostics.bootstrap_stops += 1;
        }
    }

    fn reset_after_failure(&mut self, key: MemoryKey, accepted: &AcceptedHistory) {
        self.key = Some(key);
        self.history = Some(History::new(key));
        self.anchor(accepted);
        self.last_observation_tick = None;
        self.last_planned_position = None;
        self.observed_physical_plant = false;
        self.last_core_diagnostics = None;
        self.last_continuation = None;
        self.diagnostics.history_failures += 1;
        self.diagnostics.basis_stops += 1;
    }

    fn anchor(&mut self, accepted: &AcceptedHistory) {
        let mut work = WorkBudget::new(HISTORY_WORK_LIMIT);
        let units = u32::try_from(accepted.admissions().len()).unwrap_or(HISTORY_WORK_LIMIT);
        let _ = work.try_take(units);
        self.accepted_snapshot = accepted.admissions().iter().copied().collect();
        self.record_history_work(work.spent());
    }

    fn ingest(
        &mut self,
        observation: &Observation,
        accepted: &AcceptedHistory,
    ) -> Result<(), HistoryError> {
        let mut work = WorkBudget::new(HISTORY_WORK_LIMIT);
        let result = self.ingest_with_work(observation, accepted, &mut work);
        self.record_history_work(work.spent());
        result
    }

    fn ingest_with_work(
        &mut self,
        observation: &Observation,
        accepted: &AcceptedHistory,
        work: &mut WorkBudget,
    ) -> Result<(), HistoryError> {
        let comparisons = self
            .accepted_snapshot
            .len()
            .saturating_mul(accepted.admissions().len())
            .saturating_add(accepted.admissions().len());
        work.try_take(u32::try_from(comparisons).map_err(|_| HistoryError::WorkExhausted)?)
            .map_err(|_| HistoryError::WorkExhausted)?;
        let current = accepted.admissions().iter().copied().collect::<Vec<_>>();
        let overlap =
            queue_overlap(&self.accepted_snapshot, &current).ok_or(HistoryError::RegressingTick)?;
        let additions = &current[overlap..];
        if additions
            .windows(2)
            .any(|pair| pair[0].execution_tick > pair[1].execution_tick)
            || additions
                .last()
                .is_some_and(|entry| entry.execution_tick > observation.parts().tick)
        {
            return Err(HistoryError::RegressingTick);
        }
        let key = self.key.expect("initialized search key");
        let history = self.history.as_mut().expect("initialized search history");
        for admission in additions {
            history.admitted(OwnAdmission {
                key,
                execution_tick: admission.execution_tick,
                movement: admission.movement,
                bomb_accepted: admission.bomb_accepted,
            })?;
        }
        history.observe(observation, work)?;
        let parts = observation.parts();
        let visible_bombs = match &parts.bombs {
            BombKnowledge::Visible(bombs) => bombs.as_slice(),
            BombKnowledge::Unavailable => &[],
        };
        work.try_take(
            u32::try_from(parts.actors.len().saturating_add(visible_bombs.len()))
                .map_err(|_| HistoryError::WorkExhausted)?,
        )
        .map_err(|_| HistoryError::WorkExhausted)?;
        let own_id = parts.actors.iter().find_map(|actor| match actor {
            ObservedActor::Visible(actor) if actor.seat == parts.recipient => Some(actor.id),
            _ => None,
        });
        self.observed_physical_plant |=
            own_id.is_some_and(|owner| visible_bombs.iter().any(|bomb| bomb.owner == owner));
        let addition_count = additions.len();
        self.accepted_snapshot = current;
        self.last_observation_tick = Some(parts.tick);
        self.diagnostics.history_records_ingested += addition_count as u64;
        Ok(())
    }

    fn record_history_work(&mut self, spent: u32) {
        self.diagnostics.history_work_spent += u64::from(spent);
        self.diagnostics.combined_work_spent += u64::from(spent);
        self.diagnostics.max_history_work_spent =
            self.diagnostics.max_history_work_spent.max(spent);
    }

    fn plan(&mut self, observation: &Observation) -> ControllerDecision {
        let execution_tick = Tick(observation.parts().tick.0 + 1);
        let mut work = WorkBudget::new(PLANNING_WORK_LIMIT);
        let current_position = trace::own_position(observation);
        let repeated_position =
            current_position.is_some() && current_position == self.last_planned_position;
        self.last_planned_position = current_position;
        let decision = decide(
            observation,
            self.history.as_ref().expect("ingested search history"),
            execution_tick,
            &mut work,
        );
        self.last_core_diagnostics = Some(decision.diagnostics);
        self.last_continuation = Some(decision.continuation.is_some());
        self.history
            .as_mut()
            .expect("ingested search history")
            .remember_decision(&decision);
        if repeated_position
            && decision.diagnostics.completed_candidates > 0
            && self.repeated_stall_traces.len() < MAX_STALL_TRACES
            && let Ok(proposal) = decision.proposal
            && let Some(units) = trace::required_work(observation)
            && work.try_take(units).is_ok()
            && let Some(trace) = trace::capture(
                observation,
                &proposal,
                decision.diagnostics,
                self.diagnostics.unsupported_scene_refusals,
                self.diagnostics.no_completed_candidate_refusals,
            )
        {
            self.repeated_stall_traces.push(trace);
        }
        self.diagnostics.planning_decisions += 1;
        self.diagnostics.post_plant_planning_decisions += u64::from(self.observed_physical_plant);
        self.diagnostics.planning_work_spent += u64::from(work.spent());
        self.diagnostics.combined_work_spent += u64::from(work.spent());
        self.diagnostics.max_planning_work_spent =
            self.diagnostics.max_planning_work_spent.max(work.spent());
        self.diagnostics.completed_candidates +=
            u64::from(decision.diagnostics.completed_candidates);
        self.diagnostics.model_updates += u64::from(decision.diagnostics.model_updates);
        self.diagnostics.unsupported_branches +=
            u64::from(decision.diagnostics.unsupported_branches);
        self.diagnostics.score_exhaustions += u64::from(decision.diagnostics.score_exhaustions);
        match decision.diagnostics.objective {
            Objective::None => self.diagnostics.no_objectives += 1,
            Objective::Rival => self.diagnostics.rival_objectives += 1,
            Objective::Pickup => self.diagnostics.pickup_objectives += 1,
            Objective::Frontier => self.diagnostics.frontier_objectives += 1,
        }
        self.diagnostics.rival_unreachable_decisions +=
            u64::from(!decision.diagnostics.rival_reachable);
        match decision.proposal {
            Ok(proposal) => ControllerDecision::Proposal(ControllerProposal {
                intent: proposal.intent,
                hold_updates: HOLD_UPDATES,
            }),
            Err(NoPlan::UnconfirmedStop) => {
                self.diagnostics.basis_stops += 1;
                Self::stop()
            }
            Err(NoPlan::UnsupportedScene) => {
                self.diagnostics.unsupported_scene_refusals += 1;
                ControllerDecision::Refusal(ControllerRefusal::UnsupportedScene)
            }
            Err(NoPlan::NoCompletedCandidate) => {
                self.diagnostics.no_completed_candidate_refusals += 1;
                ControllerDecision::Refusal(ControllerRefusal::Strategic)
            }
            Err(NoPlan::WorkExhausted) => {
                self.diagnostics.work_exhaustions += 1;
                ControllerDecision::Refusal(ControllerRefusal::WorkExhausted)
            }
        }
    }
}

impl ChallengerController for SearchController {
    fn identity(&self) -> &'static str {
        self.identity_for_test()
    }

    fn decide(
        &mut self,
        observation: &Observation,
        accepted: &AcceptedHistory,
    ) -> ControllerDecision {
        let key = MemoryKey {
            world: observation.parts().world,
            cpu_seat: observation.parts().recipient,
        };
        if self.key.is_none() {
            self.initialize(key, accepted, false);
            return Self::stop();
        }
        if self.key != Some(key) || accepted.seat() != key.cpu_seat {
            self.initialize(key, accepted, true);
            return Self::stop();
        }
        if self
            .last_observation_tick
            .is_some_and(|tick| observation.parts().tick <= tick)
        {
            self.diagnostics.stale_observation_resets += 1;
            self.reset_after_failure(key, accepted);
            return Self::stop();
        }
        if let Err(error) = self.ingest(observation, accepted) {
            self.diagnostics.admission_queue_resets += 1;
            if error == HistoryError::RegressingTick {
                self.diagnostics.chronology_resets += 1;
            }
            if error == HistoryError::WorkExhausted {
                self.diagnostics.work_exhaustions += 1;
            }
            self.reset_after_failure(key, accepted);
            return Self::stop();
        }
        self.plan(observation)
    }
}

pub(super) fn queue_overlap(
    previous: &[AcceptedAdmission],
    current: &[AcceptedAdmission],
) -> Option<usize> {
    if previous.len() == 32
        && previous == current
        && previous
            .first()
            .is_some_and(|first| previous.iter().all(|entry| entry == first))
    {
        return None;
    }
    (0..=previous.len().min(current.len()))
        .rev()
        .find(|&count| previous[previous.len() - count..] == current[..count])
        .filter(|&count| count > 0 || previous.is_empty())
}

pub(super) fn run_search(
    case: ChallengerCase,
    update_cap: usize,
) -> Result<SearchEpisodeReport, String> {
    let mut controller = SearchController::default();
    let episode = run(case, update_cap, &mut controller)?;
    Ok(SearchEpisodeReport {
        episode,
        search: controller.diagnostics_for_test().clone(),
        repeated_stall_traces: controller.repeated_stall_traces,
        limitation: "basic visible pickups are supported; fixed spawn, one opponent, no rotations, and no heldout make this capability evidence only",
    })
}
