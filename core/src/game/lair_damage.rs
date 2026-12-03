use std::collections::BTreeSet;

use super::{LairLifecycle, LairState};
use crate::game::{EntityId, Position, Tick, World, movement};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MobDeath {
    pub(crate) id: EntityId,
    pub(crate) position: Position,
}

impl LairState {
    pub(crate) fn kill_on_fire(
        &mut self,
        world: &World,
        tick: Tick,
    ) -> Result<Vec<super::MobDeath>, ()> {
        let killed = self
            .mobs
            .iter()
            .filter(|mob| {
                world
                    .committed_fire_cells()
                    .any(|cell| movement::position_overlaps_cell(mob.position, cell))
            })
            .map(|mob| mob.id)
            .collect();
        self.kill_mobs(&killed, tick)
    }

    pub(crate) fn kill_mobs(
        &mut self,
        killed: &BTreeSet<EntityId>,
        tick: Tick,
    ) -> Result<Vec<super::MobDeath>, ()> {
        let killed_lairs = self
            .mobs
            .iter()
            .filter(|mob| killed.contains(&mob.id))
            .map(|mob| usize::from(mob.lair))
            .collect::<BTreeSet<_>>();
        let replacement =
            if self.lifecycle == LairLifecycle::ReplaceOnDeath && !killed_lairs.is_empty() {
                Some(Tick(
                    tick.0.checked_add(self.settings.spawn_ticks()).ok_or(())?,
                ))
            } else {
                None
            };
        let mut deaths = self
            .mobs
            .iter()
            .filter(|mob| killed.contains(&mob.id))
            .map(|mob| super::MobDeath {
                id: mob.id,
                position: mob.position,
            })
            .collect::<Vec<_>>();
        deaths.sort_unstable_by_key(|death| death.id);
        self.mobs.retain(|mob| !killed.contains(&mob.id));
        if let Some(next_spawn_at) = replacement {
            for index in killed_lairs {
                if self.living_mobs(index) == 0 {
                    self.lairs[index].next_spawn_at = Some(next_spawn_at);
                }
            }
        }
        Ok(deaths)
    }
}
