use std::collections::VecDeque;

use grenadiers_core::{
    cpu::{Intent, ManualIntent, MovementIntent},
    game::{Direction, SeatId, Tick},
};

pub(super) const OBSERVATION_INTERVAL_UPDATES: u64 = 3;
const MAX_ACCEPTED_HISTORY: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ControllerProposal {
    pub intent: Intent,
    pub hold_updates: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ControllerRefusal {
    UnsupportedScene,
    Strategic,
    WorkExhausted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ControllerDecision {
    Proposal(ControllerProposal),
    Refusal(ControllerRefusal),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ScheduledDecision {
    pub sampled_running_update: u64,
    pub observed_tick: Tick,
    pub execution_tick: Tick,
    pub decision: ControllerDecision,
}

impl ScheduledDecision {
    pub(super) fn at_cadence(
        running_update: Tick,
        observed_tick: Tick,
        proposal: ControllerProposal,
    ) -> Option<Self> {
        running_update
            .0
            .is_multiple_of(OBSERVATION_INTERVAL_UPDATES)
            .then(|| Self {
                sampled_running_update: running_update.0,
                observed_tick,
                execution_tick: Tick(observed_tick.0 + 1),
                decision: ControllerDecision::Proposal(proposal),
            })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct MovementLease {
    stop_before_running_update: u64,
}

impl MovementLease {
    pub(super) fn new(sampled_running_update: u64, hold_updates: u8) -> Option<Self> {
        (1..=12).contains(&hold_updates).then(|| Self {
            stop_before_running_update: sampled_running_update + u64::from(hold_updates),
        })
    }

    pub(super) const fn stop_due(self, running_update: u64) -> bool {
        running_update >= self.stop_before_running_update
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct AcceptedAdmission {
    pub execution_tick: Tick,
    pub movement: Option<MovementIntent>,
    pub bomb_accepted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct AcceptedHistory {
    seat: SeatId,
    admissions: VecDeque<AcceptedAdmission>,
    ordinary_input_rejections: u64,
}

impl AcceptedHistory {
    pub(super) fn new(seat: SeatId) -> Self {
        Self {
            seat,
            admissions: VecDeque::with_capacity(MAX_ACCEPTED_HISTORY),
            ordinary_input_rejections: 0,
        }
    }

    pub(super) const fn seat(&self) -> SeatId {
        self.seat
    }

    pub(super) fn admissions(&self) -> &VecDeque<AcceptedAdmission> {
        &self.admissions
    }

    pub(super) fn record_admission(
        &mut self,
        execution_tick: Tick,
        movement: Option<MovementIntent>,
        bomb_accepted: bool,
    ) {
        if self.admissions.len() == MAX_ACCEPTED_HISTORY {
            self.admissions.pop_front();
        }
        self.admissions.push_back(AcceptedAdmission {
            execution_tick,
            movement,
            bomb_accepted,
        });
    }

    pub(super) fn record_rejection(&mut self) {
        self.ordinary_input_rejections += 1;
    }

    pub(super) const fn ordinary_input_rejections(&self) -> u64 {
        self.ordinary_input_rejections
    }
}

pub(super) trait ChallengerController {
    fn identity(&self) -> &'static str;

    fn decide(
        &mut self,
        observation: &grenadiers_core::cpu::Observation,
        accepted: &AcceptedHistory,
    ) -> ControllerDecision;
}

#[derive(Default)]
pub(super) struct ReferenceController;

impl ReferenceController {
    pub(super) fn proposal_for(tick: Tick) -> ControllerProposal {
        let phase = (tick.0 / OBSERVATION_INTERVAL_UPDATES) % 4;
        let movement = match phase {
            0 => MovementIntent::Stop,
            1 => MovementIntent::Direction(Direction::East),
            2 => MovementIntent::Direction(Direction::South),
            _ => MovementIntent::Direction(Direction::West),
        };
        let manual = (tick.0 == 0).then_some(ManualIntent::Bomb);
        ControllerProposal {
            intent: Intent { movement, manual },
            hold_updates: 3,
        }
    }
}

impl ChallengerController for ReferenceController {
    fn identity(&self) -> &'static str {
        "reference-controller-v1"
    }

    fn decide(
        &mut self,
        observation: &grenadiers_core::cpu::Observation,
        accepted: &AcceptedHistory,
    ) -> ControllerDecision {
        debug_assert_eq!(accepted.seat(), SeatId::One);
        let proposal = if accepted.admissions().is_empty() {
            ControllerProposal {
                intent: Intent::STOP.with_manual(ManualIntent::Bomb),
                hold_updates: 3,
            }
        } else {
            Self::proposal_for(observation.parts().tick)
        };
        ControllerDecision::Proposal(proposal)
    }
}

#[path = "cpu_challenger_runner.rs"]
pub(super) mod runner;

#[path = "cpu_challenger_metrics.rs"]
mod metrics;

#[path = "cpu_challenger_admission.rs"]
mod admission;

#[path = "cpu_challenger_encoder.rs"]
mod encoder;

#[path = "cpu_challenger_session.rs"]
mod session;

#[path = "cpu_challenger_bridge.rs"]
mod bridge;

#[cfg(feature = "cpu-experiments")]
#[path = "cpu_challenger_search.rs"]
mod search;

#[cfg(feature = "cpu-experiments")]
#[path = "cpu_challenger_reactive.rs"]
mod reactive;

#[cfg(all(test, feature = "cpu-experiments"))]
#[path = "cpu_challenger_search_tests.rs"]
mod search_tests;

#[cfg(all(test, feature = "cpu-experiments"))]
#[path = "cpu_challenger_league.rs"]
mod league;

#[cfg(test)]
#[path = "cpu_challenger_tests.rs"]
mod tests;
