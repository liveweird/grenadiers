//! Offline-only bounded challenger over fair CPU observations.

mod approach_turn;
mod continuation;
mod continuation_binding;
mod continuation_history;
mod damage;
mod diagnostics;
mod duel;
mod evaluation;
mod foreign_recovery;
mod grace;
mod hazard;
mod history;
mod long_escape;
mod motion;
mod navigation;
mod pair;
mod placement;
mod program;
mod recovery;
mod renewal_scenario;
mod rival_grace_history;
mod rollout;
mod scenario_build;
mod scene;
mod scoring;
mod search;

pub use continuation::EscapeContinuation;
pub use diagnostics::{
    CommandPhase, RenewalDiagnostic, SelectedBombDiagnostic, SelectedProgramDiagnostic,
    SelectionKind,
};
pub use history::{History, HistoryError, OwnAdmission};
pub(crate) use scene::{SceneError, TacticalScene};

use crate::cpu::{Intent, Observation, WorkBudget};
use crate::game::Tick;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Proposal {
    pub intent: Intent,
    pub hold_ticks: u8,
    pub execution_tick: Tick,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoPlan {
    UnsupportedScene,
    UnconfirmedStop,
    NoCompletedCandidate,
    WorkExhausted,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Objective {
    #[default]
    None,
    Rival,
    Pickup,
    Frontier,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Diagnostics {
    pub work_spent: u32,
    pub completed_candidates: u16,
    pub model_updates: u32,
    pub unsupported_branches: u16,
    pub score_exhaustions: u16,
    pub objective: Objective,
    pub objective_target: Option<crate::game::CellId>,
    pub rival_reachable: bool,
    pub selected: Option<SelectedProgramDiagnostic>,
    pub renewal: RenewalDiagnostic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decision {
    pub proposal: Result<Proposal, NoPlan>,
    pub continuation: Option<EscapeContinuation>,
    pub diagnostics: Diagnostics,
}

pub fn decide(
    observation: &Observation,
    history: &History,
    _execution_tick: Tick,
    work: &mut WorkBudget,
) -> Decision {
    let before = work.spent();
    if observation.parts().tick.0.checked_add(1).map(Tick) != Some(_execution_tick)
        || _execution_tick.0.checked_add(210).is_none()
        || observation.parts().tick.0.checked_add(256).is_none()
    {
        return Decision {
            proposal: Err(NoPlan::UnsupportedScene),
            continuation: None,
            diagnostics: Diagnostics::default(),
        };
    }
    let (proposal, continuation, mut diagnostics) = TacticalScene::new(observation, history, work)
        .map_or_else(
            |error| {
                (
                    Err(match error {
                        SceneError::Unsupported => NoPlan::UnsupportedScene,
                        SceneError::UnconfirmedStop => NoPlan::UnconfirmedStop,
                        SceneError::WorkExhausted => NoPlan::WorkExhausted,
                    }),
                    None,
                    Diagnostics::default(),
                )
            },
            |scene| {
                search::search(
                    observation,
                    &scene,
                    _execution_tick,
                    history.continuation(),
                    work,
                )
            },
        );
    diagnostics.work_spent = work.spent() - before;
    Decision {
        proposal,
        continuation,
        diagnostics,
    }
}

#[cfg(test)]
mod approach_turn_acceptance_tests;
#[cfg(test)]
mod approach_turn_admission_tests;
#[cfg(test)]
mod approach_turn_closed_loop_tests;
#[cfg(test)]
mod approach_turn_rollout_tests;
#[cfg(test)]
mod approach_turn_tests;
#[cfg(test)]
mod bend_motion_tests;
#[cfg(test)]
mod chain_continuation_history_tests;
#[cfg(test)]
mod commitment_tests;
#[cfg(test)]
mod continuation_binding_tests;
#[cfg(test)]
mod continuation_tests;
#[cfg(test)]
mod damage_tests;
#[cfg(test)]
mod diagnostics_tests;
#[cfg(test)]
mod duel_tests;
#[cfg(test)]
mod foreign_escape_tests;
#[cfg(test)]
mod goal_followthrough_tests;
#[cfg(test)]
mod goal_score_tests;
#[cfg(test)]
mod grace_tests;
#[cfg(test)]
mod history_budget_tests;
#[cfg(test)]
mod intent_replacement_native_tests;
#[cfg(test)]
mod joint_forecast_tests;
#[cfg(test)]
mod long_escape_tests;
#[cfg(test)]
mod map37_chain_escape_tests;
#[cfg(test)]
mod map37_counterplay_tests;
#[cfg(test)]
mod model_differential_tests;
#[cfg(test)]
mod motion_budget_tests;
#[cfg(test)]
mod navigation_tests;
#[cfg(test)]
mod occupied_phase_tests;
#[cfg(test)]
mod occupied_rollout_tests;
#[cfg(test)]
mod occupied_search_tests;
#[cfg(test)]
mod origin_history_tests;
#[cfg(test)]
mod own_bomb_safety_tests;
#[cfg(test)]
mod owned_context_executability_tests;
#[cfg(test)]
mod pickup_goal_acceptance_tests;
#[cfg(test)]
mod pickup_goal_tests;
#[cfg(test)]
mod program_tests;
#[cfg(test)]
mod recovery_tests;
#[cfg(test)]
mod renewal_chain_tests;
#[cfg(test)]
mod rival_grace_history_tests;
#[cfg(test)]
mod rollout_tests;
#[cfg(test)]
mod search_tests;
#[cfg(test)]
mod supported_recovery_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod turn_trace_tests;
