use std::collections::BTreeSet;

use super::{State, StepError};
use crate::game::lairs::MobDeath;
use crate::game::{CellId, EntityId, MobRewardPolicy, Pickup, PickupKind, Terrain, Tick};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PendingMobReward {
    origin: CellId,
    kind: PickupKind,
}

pub(super) fn mob_reward_kind(draw: usize, capacity_multiplier: usize) -> PickupKind {
    let capacity_weight = 40 * capacity_multiplier;
    if draw < capacity_weight {
        PickupKind::BombCapacity
    } else if draw < capacity_weight + 40 {
        PickupKind::BlastRange
    } else {
        PickupKind::MovementSpeed
    }
}

impl State {
    pub(super) fn enqueue_mob_rewards(&mut self, deaths: Vec<MobDeath>) {
        if self.rules.version() != 10
            || self.rules.mob_reward_policy() != MobRewardPolicy::BasicUpgradeV1
        {
            return;
        }
        let multiplier = self.rules.room_settings().map_or(1, |settings| {
            settings.bomb_capacity_drop_multiplier().value()
        }) as usize;
        let upper = 40 * multiplier + 60;
        for death in deaths {
            let Some(origin) = death.position.cell() else {
                continue;
            };
            let draw = self
                .randomness
                .as_mut()
                .expect("reward randomness was validated")
                .bounded_index(upper);
            self.pending_mob_rewards.push_back(PendingMobReward {
                origin,
                kind: draw.map_or(PickupKind::BombCapacity, |value| {
                    mob_reward_kind(value, multiplier)
                }),
            });
        }
    }

    pub(super) fn kill_mobs_for_rewards(
        &mut self,
        killed: &BTreeSet<EntityId>,
        tick: Tick,
    ) -> Result<(), StepError> {
        let deaths = self
            .lairs
            .as_mut()
            .map_or(Ok(Vec::new()), |lairs| lairs.kill_mobs(killed, tick))
            .map_err(|()| StepError::LairTimerOverflow)?;
        self.enqueue_mob_rewards(deaths);
        Ok(())
    }

    pub(super) fn flush_pending_mob_rewards(&mut self, tick: Tick) {
        while let Some(reward) = self.pending_mob_rewards.front().copied() {
            let Some(cell) = self.reward_placement_cell(reward.origin) else {
                break;
            };
            let previous = if self.world.has_fire(cell, tick) {
                self.world
                    .pickups
                    .pending
                    .insert(cell, Pickup::new(reward.kind))
            } else {
                self.world
                    .pickups
                    .exposed
                    .insert(cell, Pickup::new(reward.kind))
            };
            debug_assert!(
                previous.is_none(),
                "reward placement checked every pickup layer"
            );
            self.pending_mob_rewards.pop_front();
        }
    }

    fn reward_placement_cell(&self, origin: CellId) -> Option<CellId> {
        let mut candidates = (0..self.world.arena.height())
            .flat_map(|row| {
                (0..self.world.arena.width()).map(move |column| CellId::new(column, row))
            })
            .collect::<Vec<_>>();
        candidates.sort_unstable_by_key(|cell| {
            (
                cell.column.abs_diff(origin.column) + cell.row.abs_diff(origin.row),
                cell.row,
                cell.column,
            )
        });
        let spike_pits = self
            .spike_pits
            .as_ref()
            .into_iter()
            .flat_map(|pits| pits.cells())
            .collect::<BTreeSet<_>>();
        candidates.into_iter().find(|&cell| {
            self.world.arena.terrain(cell) == Some(Terrain::Floor)
                && !self.world.arena.blocks().contains(&cell)
                && !self.world.bombs.values().any(|bomb| bomb.cell() == cell)
                && !self.world.oil.iter().any(|(oil, _)| oil == cell)
                && !spike_pits.contains(&cell)
                && !self.world.pickups.iter().any(|(pickup, _)| pickup == cell)
        })
    }
}
