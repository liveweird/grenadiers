use grenadiers_core::{
    cpu::{
        BombKnowledge, MemoryKey, Observation, ObservedActor, WorkBudget,
        forecast::ObservedHazardMemory,
    },
    game::{CellId, EntityId, SeatId, Tick},
};

use super::{
    AcceptedAdmission, AcceptedHistory, ChallengerController, ControllerDecision, ControllerRefusal,
};

#[path = "cpu_challenger_reactive_alignment.rs"]
mod reactive_alignment;
#[path = "cpu_challenger_reactive_plan.rs"]
mod reactive_plan;
#[path = "cpu_challenger_reactive_route.rs"]
mod reactive_route;
#[path = "cpu_challenger_reactive_scene.rs"]
mod reactive_scene;

const INGESTION_LIMIT: u32 = 8_192;
const PLANNING_LIMIT: u32 = 65_536;

pub(super) struct ReactiveController {
    seat: SeatId,
    key: Option<MemoryKey>,
    memory: Option<ObservedHazardMemory>,
    accepted_snapshot: Vec<AcceptedAdmission>,
    last_tick: Option<Tick>,
    escape_goal: Option<reactive_plan::RetainedGoal>,
    pending_plant: Option<reactive_plan::PendingPlant>,
    origin_grace: Option<(EntityId, CellId)>,
    work_spent: u64,
}

impl ReactiveController {
    pub(super) const fn new(seat: SeatId) -> Self {
        Self {
            seat,
            key: None,
            memory: None,
            accepted_snapshot: Vec::new(),
            last_tick: None,
            escape_goal: None,
            pending_plant: None,
            origin_grace: None,
            work_spent: 0,
        }
    }

    pub(super) const fn work_spent(&self) -> u64 {
        self.work_spent
    }

    #[cfg(test)]
    fn decide_with_limits(
        &mut self,
        observation: &Observation,
        accepted: &AcceptedHistory,
        ingestion_limit: u32,
        planning_limit: u32,
    ) -> ControllerDecision {
        self.decide_bounded(observation, accepted, ingestion_limit, planning_limit)
    }

    fn decide_bounded(
        &mut self,
        observation: &Observation,
        accepted: &AcceptedHistory,
        ingestion_limit: u32,
        planning_limit: u32,
    ) -> ControllerDecision {
        if accepted.seat() != self.seat {
            return ControllerDecision::Refusal(ControllerRefusal::UnsupportedScene);
        }
        let mut ingestion = WorkBudget::new(ingestion_limit);
        let ingested = self.ingest(observation, accepted, &mut ingestion);
        self.work_spent = self.work_spent.saturating_add(u64::from(ingestion.spent()));
        if let Err(error) = ingested {
            return ControllerDecision::Refusal(error);
        }
        let mut planning = WorkBudget::new(planning_limit);
        let planned = self.plan(observation, &mut planning);
        self.work_spent = self.work_spent.saturating_add(u64::from(planning.spent()));
        match planned {
            Ok(plan) => {
                self.escape_goal = plan.escape_goal;
                self.pending_plant = plan.pending_plant;
                ControllerDecision::Proposal(plan.proposal)
            }
            Err(error) => ControllerDecision::Refusal(error),
        }
    }

    fn ingest(
        &mut self,
        observation: &Observation,
        accepted: &AcceptedHistory,
        work: &mut WorkBudget,
    ) -> Result<(), ControllerRefusal> {
        let parts = observation.parts();
        if parts.recipient != self.seat {
            return Err(ControllerRefusal::UnsupportedScene);
        }
        let key = MemoryKey {
            world: parts.world,
            cpu_seat: parts.recipient,
        };
        if self.key.is_some_and(|bound| bound != key) {
            return Err(ControllerRefusal::UnsupportedScene);
        }
        let recovering = match self.last_tick {
            None => false,
            Some(last) if last.0.checked_add(3).map(Tick) == Some(parts.tick) => false,
            Some(last) if parts.tick > last => true,
            Some(_) => return Err(ControllerRefusal::UnsupportedScene),
        };
        let comparisons = self
            .accepted_snapshot
            .len()
            .checked_mul(accepted.admissions().len())
            .and_then(|value| value.checked_add(accepted.admissions().len()))
            .ok_or(ControllerRefusal::WorkExhausted)?;
        let bomb_count = match &parts.bombs {
            BombKnowledge::Visible(bombs) => bombs.len(),
            BombKnowledge::Unavailable => return Err(ControllerRefusal::UnsupportedScene),
        };
        let scans = comparisons
            .checked_add(parts.actors.len())
            .and_then(|value| value.checked_add(bomb_count))
            .and_then(|value| value.checked_add(parts.flames.len()))
            .and_then(|value| value.checked_add(parts.pickups.len()))
            .and_then(|value| value.checked_add(parts.arena.blocks.len()))
            .and_then(|value| value.checked_add(parts.oil.len()))
            .and_then(|value| value.checked_add(1))
            .ok_or(ControllerRefusal::WorkExhausted)?;
        take(work, scans)?;
        let current = accepted.admissions().iter().copied().collect::<Vec<_>>();
        let overlap = queue_overlap(&self.accepted_snapshot, &current)
            .ok_or(ControllerRefusal::UnsupportedScene)?;
        let additions = &current[overlap..];
        if additions
            .windows(2)
            .any(|pair| pair[0].execution_tick > pair[1].execution_tick)
            || additions
                .last()
                .is_some_and(|entry| entry.execution_tick > parts.tick)
        {
            return Err(ControllerRefusal::UnsupportedScene);
        }
        let own = parts.actors.iter().find_map(|actor| match actor {
            ObservedActor::Visible(actor) if actor.seat == self.seat => Some(actor),
            _ => None,
        });
        let own = own.ok_or(ControllerRefusal::UnsupportedScene)?;
        let BombKnowledge::Visible(bombs) = &parts.bombs else {
            unreachable!("visible bombs checked before charged ingestion")
        };
        let mut memory = if recovering {
            ObservedHazardMemory::new(key)
        } else {
            self.memory
                .clone()
                .unwrap_or_else(|| ObservedHazardMemory::new(key))
        };
        memory
            .observe(observation)
            .map_err(|_| ControllerRefusal::UnsupportedScene)?;
        if recovering {
            self.escape_goal = None;
            self.pending_plant = None;
            self.origin_grace = None;
        } else {
            self.resolve_pending(parts.tick, own.id, own.position, bombs, accepted);
            if let Some((id, cell)) = self.origin_grace
                && (!grenadiers_core::game::geometry::position_overlaps_cell(own.position, cell)
                    || !bombs
                        .iter()
                        .any(|bomb| bomb.id == id && bomb.owner == own.id && bomb.cell == cell))
            {
                self.origin_grace = None;
            }
        }
        self.key = Some(key);
        self.memory = Some(memory);
        self.accepted_snapshot = current;
        self.last_tick = Some(parts.tick);
        Ok(())
    }

    fn resolve_pending(
        &mut self,
        tick: Tick,
        owner: EntityId,
        position: grenadiers_core::game::Position,
        bombs: &[grenadiers_core::cpu::ObservedBomb],
        accepted: &AcceptedHistory,
    ) {
        let Some(pending) = self.pending_plant else {
            return;
        };
        if tick
            .0
            .checked_sub(pending.execution_tick.0)
            .is_none_or(|elapsed| elapsed < 2)
        {
            return;
        }
        let admitted = accepted
            .admissions()
            .iter()
            .any(|record| record.execution_tick == pending.execution_tick && record.bomb_accepted);
        let placed = bombs.iter().find(|bomb| {
            bomb.owner == owner
                && bomb.placed_at == pending.execution_tick
                && bomb.cell == pending.cell
        });
        if admitted
            && let Some(bomb) = placed
            && grenadiers_core::game::geometry::position_overlaps_cell(position, pending.cell)
        {
            self.origin_grace = Some((bomb.id, bomb.cell));
        } else if placed.is_none() {
            self.escape_goal = None;
        }
        self.pending_plant = None;
    }

    fn plan(
        &mut self,
        observation: &Observation,
        work: &mut WorkBudget,
    ) -> Result<reactive_plan::Plan, ControllerRefusal> {
        let scene = reactive_scene::Scene::new(observation, self.seat, self.origin_grace, work)?;
        reactive_plan::decide(
            observation,
            self.memory
                .as_ref()
                .expect("successful ingestion binds memory"),
            &scene,
            self.escape_goal,
            work,
        )
    }
}

impl ChallengerController for ReactiveController {
    fn identity(&self) -> &'static str {
        "aggressive-reactive-v2"
    }

    fn decide(
        &mut self,
        observation: &Observation,
        accepted: &AcceptedHistory,
    ) -> ControllerDecision {
        self.decide_bounded(observation, accepted, INGESTION_LIMIT, PLANNING_LIMIT)
    }
}

fn queue_overlap(previous: &[AcceptedAdmission], current: &[AcceptedAdmission]) -> Option<usize> {
    let maximum = previous.len().min(current.len());
    (0..=maximum)
        .rev()
        .find(|&length| previous[previous.len() - length..] == current[..length])
}

fn take(work: &mut WorkBudget, units: usize) -> Result<(), ControllerRefusal> {
    work.try_take(u32::try_from(units).map_err(|_| ControllerRefusal::WorkExhausted)?)
        .map_err(|_| ControllerRefusal::WorkExhausted)
}

#[cfg(test)]
#[path = "cpu_challenger_reactive_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "cpu_challenger_reactive_test_support.rs"]
mod test_support;

#[cfg(test)]
#[path = "cpu_challenger_reactive_resilience_tests.rs"]
mod resilience_tests;

#[cfg(test)]
#[path = "cpu_challenger_reactive_physical_tests.rs"]
mod physical_tests;
