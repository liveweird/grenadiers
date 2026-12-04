use std::sync::Arc;

use grenadiers_core::{
    cpu::{Intent, ManualIntent, MovementIntent, WorldId},
    game::{Direction, RoundResult, SeatId},
    protocol::v21,
    room::{CpuDifficulty, CpuProfile},
};
use tokio::{sync::watch, time::Instant};

use super::super::super::{
    RandomFill,
    cpu::{CpuController, CpuPlanner, PumpReport},
    replay_v43,
    roster_runtime::RosterAction,
};
use super::super::{
    RosterOwnerNotice,
    driver::Driver,
    live_cpu_evaluation::{drain_trace, start_round},
    live_cpu_evaluation_recording::EvaluationRecording,
};
use super::{
    encoder,
    runner::{configuration, generation_seeds, merge_queue, settings},
};

const CHALLENGER: SeatId = SeatId::One;
const OPPONENT: SeatId = SeatId::Two;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SessionCase {
    pub arena_seed: u8,
    pub simulation_seed: u8,
    pub opponent_seed: u8,
    pub update_cap: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct SessionStep {
    pub features: Vec<f32>,
    pub reward: f32,
    pub terminated: bool,
    pub truncated: bool,
    pub physical_tick: u64,
    pub running_updates: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SessionError {
    InvalidUpdateCap,
    InvalidAction,
    ActionRequired,
    AdvanceRequired,
    EpisodeFinished,
    Engine,
    FairCoverage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SessionFinish {
    pub shadow_exact: bool,
    pub replay_exact: bool,
    pub outstanding_queue: usize,
}

pub(super) struct EpisodeSession {
    driver: Driver,
    shadow: replay_v43::RecordingRosterRuntime,
    planner: CpuPlanner,
    world: WorldId,
    update_cap: u64,
    manual_id: u32,
    queue: PumpReport,
    current: SessionStep,
    advance_required: bool,
    done: bool,
}

impl EpisodeSession {
    pub(super) fn new(case: SessionCase) -> Result<Self, SessionError> {
        if !(1..=10_800).contains(&case.update_cap) {
            return Err(SessionError::InvalidUpdateCap);
        }
        let mut shadow = replay_v43::RecordingRosterRuntime::new_for_evaluation(
            configuration(),
            settings(),
            generation_seeds(case.arena_seed),
            [case.simulation_seed; 32],
            vec![(OPPONENT, CpuDifficulty::Hard, [case.opponent_seed; 32])],
        )
        .map_err(|_| SessionError::Engine)?;
        start_round(&mut shadow).map_err(|_| SessionError::Engine)?;
        let mut runtime = shadow.runtime().clone();
        runtime.enable_evaluation_trace_for_test();
        let notice = runtime.current_notice().map_err(|_| SessionError::Engine)?;
        drain_trace(&mut runtime, &mut shadow).map_err(|_| SessionError::Engine)?;
        let room_instance = runtime.identity().registry_serial;
        let planner = CpuPlanner::without_workers();
        let cpu = CpuController::new(
            planner.clone(),
            OPPONENT,
            room_instance,
            [case.opponent_seed; 32],
            CpuProfile::HARD_V70,
        );
        let (notices, receiver) = watch::channel(RosterOwnerNotice::Publication(notice.clone()));
        drop(receiver);
        let arena_seed = case.arena_seed;
        let random_fill: Arc<RandomFill> = Arc::new(move |bytes| {
            bytes.fill(arena_seed);
            Ok(())
        });
        let mut driver = Driver::new(
            runtime,
            notice.clone(),
            notices,
            Instant::now() + std::time::Duration::from_secs(300),
            random_fill,
            vec![cpu],
        );
        driver.publish(notice);
        let world = WorldId {
            room_instance,
            physical_round: 1,
        };
        let current = observe(&driver, world)?;
        Ok(Self {
            driver,
            shadow,
            planner,
            world,
            update_cap: case.update_cap,
            manual_id: 0,
            queue: PumpReport::default(),
            current,
            advance_required: false,
            done: false,
        })
    }

    pub(super) fn snapshot(&self) -> Result<SessionStep, SessionError> {
        Ok(self.current.clone())
    }

    pub(super) fn apply_action(&mut self, action: u8) -> Result<(), SessionError> {
        if action >= 10 {
            return Err(SessionError::InvalidAction);
        }
        if self.done {
            return Err(SessionError::EpisodeFinished);
        }
        if self.advance_required {
            return Err(SessionError::AdvanceRequired);
        }
        let movement = match action % 5 {
            0 => MovementIntent::Stop,
            1 => MovementIntent::Direction(Direction::North),
            2 => MovementIntent::Direction(Direction::East),
            3 => MovementIntent::Direction(Direction::South),
            4 => MovementIntent::Direction(Direction::West),
            _ => unreachable!(),
        };
        let intent = Intent {
            movement,
            manual: (action >= 5).then_some(ManualIntent::Bomb),
        };
        let epoch = self.driver.runtime.lifecycle().round_attempt();
        let direction = match intent.movement {
            MovementIntent::Stop => None,
            MovementIntent::Direction(direction) => Some(direction),
        };
        self.driver
            .runtime
            .action(CHALLENGER, epoch, RosterAction::Movement(direction))
            .map_err(|_| SessionError::Engine)?;
        if intent.manual == Some(ManualIntent::Bomb) {
            self.manual_id = self.manual_id.checked_add(1).ok_or(SessionError::Engine)?;
            self.driver
                .runtime
                .action(CHALLENGER, epoch, RosterAction::Bomb(self.manual_id))
                .map_err(|_| SessionError::Engine)?;
        }
        self.advance_required = true;
        Ok(())
    }

    pub(super) fn advance_three(&mut self) -> Result<SessionStep, SessionError> {
        if self.done {
            return Err(SessionError::EpisodeFinished);
        }
        if !self.advance_required {
            return Err(SessionError::ActionRequired);
        }
        let mut advanced = 0;
        for _ in 0..3 {
            drain_trace(&mut self.driver.runtime, &mut self.shadow)
                .map_err(|_| SessionError::Engine)?;
            merge_queue(&mut self.queue, self.planner.pump_for_test(usize::MAX));
            self.driver
                .tick(Instant::now())
                .map_err(|_| SessionError::Engine)?;
            advanced += 1;
            drain_trace(&mut self.driver.runtime, &mut self.shadow)
                .map_err(|_| SessionError::Engine)?;
            let state = self
                .driver
                .runtime
                .state_for_test()
                .ok_or(SessionError::Engine)?;
            if state.result().is_some() || state.running_updates() >= self.update_cap {
                break;
            }
        }
        let state = self
            .driver
            .runtime
            .state_for_test()
            .ok_or(SessionError::Engine)?;
        let result = state.result();
        let running_updates = state.running_updates();
        let physical_tick = state.tick().0;
        let truncated = result.is_none() && running_updates >= self.update_cap;
        self.current = if result.is_none() {
            if advanced == 3 {
                observe(&self.driver, self.world)?
            } else {
                observe_current(&mut self.driver, self.world)?
            }
        } else {
            SessionStep {
                features: self.current.features.clone(),
                reward: reward(result),
                terminated: true,
                truncated: false,
                physical_tick,
                running_updates,
            }
        };
        self.current.reward = reward(result);
        self.current.terminated = result.is_some();
        self.current.truncated = truncated;
        self.advance_required = false;
        self.done = self.current.terminated || self.current.truncated;
        Ok(self.current.clone())
    }

    pub(super) fn finish(mut self) -> Result<SessionFinish, SessionError> {
        self.driver.runtime.stop_seat_inputs(CHALLENGER);
        drain_trace(&mut self.driver.runtime, &mut self.shadow)
            .map_err(|_| SessionError::Engine)?;
        for cpu in &mut self.driver.cpus {
            cpu.cancel();
        }
        merge_queue(&mut self.queue, self.planner.pump_for_test(usize::MAX));
        let final_drain = self.planner.pump_for_test(usize::MAX);
        if final_drain.dequeued != 0 {
            return Err(SessionError::Engine);
        }
        let outstanding_queue = self
            .driver
            .cpus
            .iter()
            .filter(|controller| controller.has_pending())
            .count();
        let actual = self.driver.runtime.replay_inspection();
        let shadow_exact = self.shadow.runtime().replay_inspection() == actual;
        self.shadow
            .verify(&actual)
            .map_err(|_| SessionError::Engine)?;
        Ok(SessionFinish {
            shadow_exact,
            replay_exact: true,
            outstanding_queue,
        })
    }
}

fn observe(driver: &Driver, world: WorldId) -> Result<SessionStep, SessionError> {
    let publication = driver
        .last
        .spike_v21_cpu_publication()
        .ok_or(SessionError::FairCoverage)?;
    let observation = v21::observe_cpu_recipient(publication, v21::Seat::One, world)
        .map_err(|_| SessionError::FairCoverage)?;
    let state = driver
        .runtime
        .state_for_test()
        .ok_or(SessionError::Engine)?;
    if observation.parts().tick != state.tick() {
        return Err(SessionError::FairCoverage);
    }
    Ok(SessionStep {
        features: encoder::encode(&observation).map_err(|_| SessionError::FairCoverage)?,
        reward: 0.0,
        terminated: false,
        truncated: false,
        physical_tick: state.tick().0,
        running_updates: state.running_updates(),
    })
}

fn observe_current(driver: &mut Driver, world: WorldId) -> Result<SessionStep, SessionError> {
    let notice = driver
        .runtime
        .current_notice()
        .map_err(|_| SessionError::FairCoverage)?;
    let publication = notice
        .spike_v21_cpu_publication()
        .ok_or(SessionError::FairCoverage)?;
    let observation = v21::observe_cpu_recipient(publication, v21::Seat::One, world)
        .map_err(|_| SessionError::FairCoverage)?;
    let state = driver
        .runtime
        .state_for_test()
        .ok_or(SessionError::Engine)?;
    if observation.parts().tick != state.tick() {
        return Err(SessionError::FairCoverage);
    }
    Ok(SessionStep {
        features: encoder::encode(&observation).map_err(|_| SessionError::FairCoverage)?,
        reward: 0.0,
        terminated: false,
        truncated: false,
        physical_tick: state.tick().0,
        running_updates: state.running_updates(),
    })
}

fn reward(result: Option<RoundResult>) -> f32 {
    match result {
        Some(RoundResult::Winner(CHALLENGER)) => 1.0,
        Some(RoundResult::Winner(_)) => -1.0,
        Some(RoundResult::Draw(_)) | None => 0.0,
    }
}

#[cfg(test)]
#[path = "cpu_challenger_session_tests.rs"]
mod tests;
