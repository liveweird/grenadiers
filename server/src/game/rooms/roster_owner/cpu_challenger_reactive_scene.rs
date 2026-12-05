use std::collections::BTreeSet;

use grenadiers_core::{
    cpu::{
        BombKnowledge, Observation, ObservedActor, ObservedBombTrigger, VisibleActor, WorkBudget,
    },
    game::{BlastKind, CellId, EnabledItems, EntityId, PickupKind, SeatId, Terrain},
};

use super::ControllerRefusal;

#[derive(Clone)]
pub(super) struct Scene {
    pub(super) own: VisibleActor,
    pub(super) rival: VisibleActor,
    pub(super) blocked: BTreeSet<CellId>,
    pub(super) soft_blocks: BTreeSet<CellId>,
    pub(super) origin: CellId,
    pub(super) width: u16,
    pub(super) height: u16,
}

impl Scene {
    pub(super) fn new(
        observation: &Observation,
        seat: SeatId,
        origin_grace: Option<(EntityId, CellId)>,
        work: &mut WorkBudget,
    ) -> Result<Self, ControllerRefusal> {
        let parts = observation.parts();
        let BombKnowledge::Visible(bombs) = &parts.bombs else {
            return Err(ControllerRefusal::UnsupportedScene);
        };
        let scans = parts
            .actors
            .len()
            .checked_add(parts.arena.terrain.len())
            .and_then(|value| value.checked_add(parts.arena.blocks.len()))
            .and_then(|value| value.checked_add(parts.oil.len()))
            .and_then(|value| value.checked_add(parts.pickups.len()))
            .and_then(|value| value.checked_add(parts.flames.len()))
            .and_then(|value| value.checked_add(bombs.len()))
            .ok_or(ControllerRefusal::WorkExhausted)?;
        take(work, scans)?;
        if parts.recipient != seat
            || parts.rules.version != 10
            || parts.rules.settings.enabled_items() != EnabledItems::EMPTY
            || parts.actors.len() != 2
            || !parts.oil.is_empty()
            || parts.arena.terrain.len() != parts.arena.cell_count()
        {
            return Err(ControllerRefusal::UnsupportedScene);
        }
        let mut own = None;
        let mut rival = None;
        for actor in &parts.actors {
            let ObservedActor::Visible(actor) = actor else {
                return Err(ControllerRefusal::UnsupportedScene);
            };
            if !supported_actor(actor) {
                return Err(ControllerRefusal::UnsupportedScene);
            }
            if actor.seat == seat {
                own = Some(actor.clone());
            } else if rival.is_none() {
                rival = Some(actor.clone());
            } else {
                return Err(ControllerRefusal::UnsupportedScene);
            }
        }
        let own = own.ok_or(ControllerRefusal::UnsupportedScene)?;
        let rival = rival.ok_or(ControllerRefusal::UnsupportedScene)?;
        let origin = own
            .position
            .cell()
            .filter(|cell| parts.arena.contains(*cell))
            .ok_or(ControllerRefusal::UnsupportedScene)?;
        if parts.pickups.iter().any(|pickup| {
            !matches!(
                pickup.kind,
                PickupKind::BombCapacity | PickupKind::BlastRange | PickupKind::MovementSpeed
            )
        }) || bombs.iter().any(|bomb| {
            bomb.blast != BlastKind::Standard
                || !matches!(
                    bomb.trigger,
                    ObservedBombTrigger::Timed { paused: false, .. }
                )
        }) {
            return Err(ControllerRefusal::UnsupportedScene);
        }
        for bomb in bombs {
            if grenadiers_core::game::geometry::position_overlaps_cell(own.position, bomb.cell)
                && (bomb.owner != own.id || origin_grace != Some((bomb.id, bomb.cell)))
            {
                return Err(ControllerRefusal::UnsupportedScene);
            }
        }
        let soft_blocks = parts.arena.blocks.iter().copied().collect::<BTreeSet<_>>();
        let mut blocked = soft_blocks.clone();
        blocked.extend(parts.oil.iter().map(|oil| oil.cell));
        blocked.extend(bombs.iter().map(|bomb| bomb.cell));
        Ok(Self {
            own,
            rival,
            blocked,
            soft_blocks,
            origin,
            width: parts.arena.width,
            height: parts.arena.height,
        })
    }

    pub(super) fn open(&self, observation: &Observation, cell: CellId) -> bool {
        observation.parts().arena.index(cell).is_some_and(|index| {
            observation.parts().arena.terrain[index] == Terrain::Floor
                && (!self.blocked.contains(&cell) || cell == self.origin)
        })
    }
}

fn supported_actor(actor: &VisibleActor) -> bool {
    actor.alive
        && actor.equipment.is_none()
        && actor.weapon.is_none()
        && actor.effects.is_empty()
        && actor.damage_grace_remaining_ticks == 0
        && !actor.voluntary_actions_frozen
        && actor.last_teleport_tick.is_none()
}

fn take(work: &mut WorkBudget, units: usize) -> Result<(), ControllerRefusal> {
    work.try_take(u32::try_from(units).map_err(|_| ControllerRefusal::WorkExhausted)?)
        .map_err(|_| ControllerRefusal::WorkExhausted)
}
