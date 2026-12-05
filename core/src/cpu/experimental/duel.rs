use crate::cpu::forecast::HazardForecast;
use crate::cpu::forecast::scenario::PhaseTimeline;
use crate::cpu::{MovementIntent, Observation, ObservedPickup, WorkBudget};
use crate::game::{MovementTrace, PickupKind, SpeedLevel, Tick};

use super::NoPlan;
use super::damage::{resolve_existing_flame_damage, resolve_newborn_flame_damage};
use super::grace::BombGrace;
use super::motion::Motion;
use super::pair::MovementOrder;
use super::pair::advance_pair;
use super::scene::TacticalScene;

pub(super) struct DuelMotion {
    pub(super) own: Motion,
    pub(super) rival: Motion,
    pub(super) own_alive: bool,
    pub(super) rival_alive: bool,
    pub(super) own_grace: BombGrace,
    pub(super) rival_grace: BombGrace,
    pub(super) own_speed: SpeedLevel,
    pub(super) rival_speed: SpeedLevel,
    pub(super) own_capacity: u16,
    pub(super) rival_capacity: u16,
    pub(super) own_range: u16,
    pub(super) rival_range: u16,
    pub(super) own_upgrades: u16,
    pickups: Option<Vec<ObservedPickup>>,
}

pub(super) struct DuelTraces {
    own: MovementTrace,
    rival: MovementTrace,
}

impl DuelMotion {
    #[cfg(test)]
    pub(super) fn remaining_pickups(&self) -> usize {
        self.pickups.as_ref().map_or(0, Vec::len)
    }

    pub(super) fn new(scene: &TacticalScene, rival_residual: u16) -> Self {
        let mut duel = Self {
            own: Motion::own(scene, scene.own.heading),
            rival: Motion::rival(scene, scene.rival.heading, rival_residual),
            own_alive: true,
            rival_alive: true,
            own_grace: BombGrace::default(),
            rival_grace: BombGrace::default(),
            own_speed: scene.own.speed,
            rival_speed: scene.rival.speed,
            own_capacity: scene.own.bomb_capacity,
            rival_capacity: scene.rival.bomb_capacity,
            own_range: scene.own.bomb_range,
            rival_range: scene.rival.bomb_range,
            own_upgrades: 0,
            pickups: None,
        };
        if let Some((_, cell)) = scene.origin_grace {
            let _ = duel.own_grace.grant_if_overlapping(cell, duel.own.position);
        }
        if let Some(grace) = scene.rival_origin_grace {
            let _ = duel
                .rival_grace
                .grant_if_overlapping(grace.cell, duel.rival.position);
        }
        duel
    }

    pub(super) fn grant_bomb(&mut self, cell: crate::game::CellId) -> bool {
        let own = self.own_grace.grant_if_overlapping(cell, self.own.position);
        let rival = self
            .rival_grace
            .grant_if_overlapping(cell, self.rival.position);
        own || rival
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn step(
        &mut self,
        observation: &Observation,
        hazards: &HazardForecast,
        timeline: &PhaseTimeline,
        scene: &TacticalScene,
        own_intent: MovementIntent,
        rival_intent: MovementIntent,
        order: MovementOrder,
        tick: Tick,
        work: &mut WorkBudget,
    ) -> Result<(), NoPlan> {
        let traces = self.advance(
            observation,
            hazards,
            scene,
            own_intent,
            rival_intent,
            order,
            tick,
            work,
        )?;
        self.damage_existing(timeline, tick, &traces, work)?;
        self.damage_newborn(timeline, tick, work)?;
        self.finish_update(observation, timeline, order, tick, work)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn advance(
        &mut self,
        observation: &Observation,
        hazards: &HazardForecast,
        scene: &TacticalScene,
        own_intent: MovementIntent,
        rival_intent: MovementIntent,
        order: MovementOrder,
        tick: Tick,
        work: &mut WorkBudget,
    ) -> Result<DuelTraces, NoPlan> {
        let (own_trace, rival_trace) = match (self.own_alive, self.rival_alive) {
            (true, true) => advance_pair(
                observation,
                hazards,
                &mut self.own,
                &mut self.rival,
                own_intent,
                rival_intent,
                self.own_speed,
                self.rival_speed,
                scene.own.seat,
                scene.rival.seat,
                tick,
                self.own_grace,
                self.rival_grace,
                order,
                work,
            )
            .map_err(|_| NoPlan::WorkExhausted)?,
            (true, false) => (
                self.own
                    .advance(
                        observation,
                        hazards,
                        own_intent,
                        self.own_speed,
                        scene.own.seat,
                        &[],
                        tick,
                        self.own_grace,
                        work,
                    )
                    .map_err(|_| NoPlan::WorkExhausted)?,
                MovementTrace::new(self.rival.position),
            ),
            (false, true) => (
                MovementTrace::new(self.own.position),
                self.rival
                    .advance(
                        observation,
                        hazards,
                        rival_intent,
                        self.rival_speed,
                        scene.rival.seat,
                        &[],
                        tick,
                        self.rival_grace,
                        work,
                    )
                    .map_err(|_| NoPlan::WorkExhausted)?,
            ),
            (false, false) => (
                MovementTrace::new(self.own.position),
                MovementTrace::new(self.rival.position),
            ),
        };
        Ok(DuelTraces {
            own: own_trace,
            rival: rival_trace,
        })
    }

    pub(super) fn damage_existing(
        &mut self,
        timeline: &PhaseTimeline,
        tick: Tick,
        traces: &DuelTraces,
        work: &mut WorkBudget,
    ) -> Result<(), NoPlan> {
        let deaths =
            resolve_existing_flame_damage(timeline, tick, &traces.own, &traces.rival, work)?;
        self.apply_deaths(deaths);
        Ok(())
    }

    pub(super) fn damage_newborn(
        &mut self,
        timeline: &PhaseTimeline,
        tick: Tick,
        work: &mut WorkBudget,
    ) -> Result<(), NoPlan> {
        let deaths = resolve_newborn_flame_damage(
            timeline,
            tick,
            self.own.position,
            self.rival.position,
            work,
        )?;
        self.apply_deaths(deaths);
        Ok(())
    }

    fn apply_deaths(&mut self, deaths: super::damage::DuelDeaths) {
        self.own_alive &= !deaths.own;
        self.rival_alive &= !deaths.rival;
    }

    pub(super) fn finish_update(
        &mut self,
        observation: &Observation,
        timeline: &PhaseTimeline,
        order: MovementOrder,
        tick: Tick,
        work: &mut WorkBudget,
    ) -> Result<(), NoPlan> {
        self.collect_pickups(observation, timeline, order, tick, work)?;
        self.own_grace.retain_overlapping(self.own.position);
        self.rival_grace.retain_overlapping(self.rival.position);
        Ok(())
    }

    fn collect_pickups(
        &mut self,
        observation: &Observation,
        timeline: &PhaseTimeline,
        order: MovementOrder,
        tick: Tick,
        work: &mut WorkBudget,
    ) -> Result<(), NoPlan> {
        if self.pickups.is_none() {
            work.try_take(
                u32::try_from(observation.parts().pickups.len())
                    .map_err(|_| NoPlan::WorkExhausted)?,
            )
            .map_err(|_| NoPlan::WorkExhausted)?;
            self.pickups = Some(observation.parts().pickups.clone());
        }
        let mut pickups = self.pickups.take().expect("initialized");
        work.try_take(
            u32::try_from(pickups.len().saturating_mul(3)).map_err(|_| NoPlan::WorkExhausted)?,
        )
        .map_err(|_| NoPlan::WorkExhausted)?;
        pickups.retain(|pickup| {
            !timeline
                .cell(pickup.cell)
                .iter()
                .any(|flame| flame.birth == tick)
        });
        let mut index = 0;
        while index < pickups.len() {
            let pickup = pickups[index];
            let own = self.own_alive && self.own.position.cell() == Some(pickup.cell);
            let rival = self.rival_alive && self.rival.position.cell() == Some(pickup.cell);
            let collector = match (own, rival) {
                (true, false) => Some(true),
                (false, true) => Some(false),
                (true, true) => Some(
                    distance(self.own.position, pickup.cell)
                        < distance(self.rival.position, pickup.cell)
                        || (distance(self.own.position, pickup.cell)
                            == distance(self.rival.position, pickup.cell)
                            && order == MovementOrder::OwnFirst),
                ),
                _ => None,
            };
            if let Some(own) = collector {
                let progressed = self.apply_pickup(pickup.kind, own);
                if own && progressed {
                    self.own_upgrades = self.own_upgrades.saturating_add(1);
                }
                pickups.remove(index);
            } else {
                index += 1;
            }
        }
        self.pickups = Some(pickups);
        Ok(())
    }

    fn apply_pickup(&mut self, kind: PickupKind, own: bool) -> bool {
        let (speed, capacity, range) = if own {
            (
                &mut self.own_speed,
                &mut self.own_capacity,
                &mut self.own_range,
            )
        } else {
            (
                &mut self.rival_speed,
                &mut self.rival_capacity,
                &mut self.rival_range,
            )
        };
        match kind {
            PickupKind::MovementSpeed => {
                let old = *speed;
                *speed = speed.next();
                *speed != old
            }
            PickupKind::BombCapacity => {
                let old = *capacity;
                *capacity = capacity.saturating_add(1).min(8);
                *capacity != old
            }
            PickupKind::BlastRange => {
                let old = *range;
                *range = range.saturating_add(1).min(8);
                *range != old
            }
            _ => false,
        }
    }
}

fn distance(position: crate::game::Position, cell: crate::game::CellId) -> i64 {
    let center = crate::game::Position::center(cell);
    let dx = i64::from(position.x - center.x);
    let dy = i64::from(position.y - center.y);
    dx * dx + dy * dy
}
