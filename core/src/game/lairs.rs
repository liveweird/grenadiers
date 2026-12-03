use std::collections::BTreeSet;

use crate::room::{BoardSize, LairConfig, LairSettings};

use super::BombTrigger;
use super::MobNavigationPolicy;
use super::arena::Terrain;
use super::geometry::MovementTrace;
use super::input::Direction;
use super::movement;
use super::simulation::{Actor, StateError};
use super::types::{CellId, EntityId, Position, Tick};
use super::world::World;

pub const LAIR_LAYOUT_VERSION: u16 = 1;
pub const MAX_LAIRS: usize = 2;
pub const MAX_MOBS: usize = 16;
pub const MOB_UNITS_PER_SECOND: u16 = 1_536;

#[path = "lair_damage.rs"]
mod damage;
#[path = "lair_navigation.rs"]
mod navigation;
#[path = "lair_sight_navigation.rs"]
mod sight_navigation;
#[path = "lair_spike_navigation.rs"]
mod spike_navigation;
pub(crate) use navigation::{
    actor_position_contacts_mobs, actor_segment_contacts_mobs, actor_trace_contacts_mobs,
    traces_contact_actor,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LairView {
    pub cell: CellId,
    pub next_spawn_at: Tick,
    pub living_mobs: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LairStatusView {
    pub cell: CellId,
    pub next_spawn_at: Option<Tick>,
    pub living_mobs: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MobView {
    pub id: EntityId,
    pub lair: u8,
    pub position: Position,
    pub heading: Direction,
    pub frozen: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Mob {
    pub(crate) id: EntityId,
    pub(crate) lair: u8,
    pub(crate) position: Position,
    pub(crate) heading: Direction,
    pub(super) residual: u16,
    pub(super) leg_origin: Position,
    pub(super) retreat_anchor: Option<Position>,
    pub(super) hazard_escape_leg: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Lair {
    cell: CellId,
    next_spawn_at: Option<Tick>,
    priority: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LairLifecycle {
    Periodic,
    ReplaceOnDeath,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LairState {
    settings: LairSettings,
    lifecycle: LairLifecycle,
    lairs: [Lair; MAX_LAIRS],
    mobs: Vec<Mob>,
    navigation_policy: MobNavigationPolicy,
}

impl LairState {
    pub(crate) fn new(
        config: LairConfig,
        rules_version: u16,
        navigation_policy: MobNavigationPolicy,
        board: BoardSize,
        arena: &super::Arena,
        at: Tick,
    ) -> Result<Option<Self>, StateError> {
        let LairConfig::Enabled(settings) = config else {
            return Ok(None);
        };
        let cells = lair_layout_v1(board);
        for cell in cells {
            if arena.terrain(cell) != Some(Terrain::Wall) {
                return Err(StateError::InvalidLairCell(cell));
            }
        }
        let next = Tick(
            at.0.checked_add(settings.spawn_ticks())
                .ok_or(StateError::LairTimerOverflow)?,
        );
        Ok(Some(Self {
            settings,
            lifecycle: if rules_version >= 9 {
                LairLifecycle::ReplaceOnDeath
            } else {
                LairLifecycle::Periodic
            },
            lairs: cells.map(|cell| Lair {
                cell,
                next_spawn_at: Some(next),
                priority: 0,
            }),
            mobs: Vec::new(),
            navigation_policy,
        }))
    }

    pub(crate) fn views(&self) -> [LairView; MAX_LAIRS] {
        std::array::from_fn(|index| LairView {
            cell: self.lairs[index].cell,
            next_spawn_at: self.lairs[index]
                .next_spawn_at
                .expect("periodic lairs always have a next attempt"),
            living_mobs: self.living_mobs(index) as u8,
        })
    }

    pub(crate) fn status_views(&self) -> [LairStatusView; MAX_LAIRS] {
        std::array::from_fn(|index| LairStatusView {
            cell: self.lairs[index].cell,
            next_spawn_at: self.lairs[index].next_spawn_at,
            living_mobs: self.living_mobs(index) as u8,
        })
    }

    pub(crate) fn mob_views(&self, frozen: bool) -> Vec<MobView> {
        self.mobs
            .iter()
            .map(|mob| MobView {
                id: mob.id,
                lair: mob.lair,
                position: mob.position,
                heading: mob.heading,
                frozen,
            })
            .collect()
    }

    pub(crate) fn due(&self, tick: Tick) -> bool {
        self.lairs
            .iter()
            .any(|lair| lair.next_spawn_at.is_some_and(|at| at <= tick))
    }

    pub(crate) fn contains_id(&self, id: EntityId) -> bool {
        self.mobs.iter().any(|mob| mob.id == id)
    }

    pub(crate) fn advance(
        &mut self,
        world: &World,
        actors: &[Actor],
        target_order: &[usize],
        spike_pits: Option<&BTreeSet<CellId>>,
        frozen: bool,
        tick: Tick,
    ) -> Vec<MovementTrace> {
        let danger = super::explosions::bomb_danger_cells(world);
        let mut budget = super::mob_hazards::WorkBudget::new();
        let timed = if self.navigation_policy.has_timed_escape_navigation() && !frozen {
            super::mob_hazards::TimedMobHazards::build(world, tick, &mut budget)
        } else {
            None
        };
        let timed_danger = timed.as_ref().map(|hazards| {
            hazards
                .cells()
                .chain(world.oil.iter().filter_map(|(cell, state)| {
                    (state == super::oil::OilState::Pending).then_some(cell)
                }))
                .collect::<BTreeSet<_>>()
        });
        let navigation_danger = timed_danger.as_ref().unwrap_or(&danger);
        let sight_targets = if self.navigation_policy.has_sight_navigation() {
            sight_navigation::targets(actors, target_order, tick)
        } else {
            Vec::new()
        };
        let searches = if self.navigation_policy.has_sight_navigation() {
            Vec::new()
        } else {
            navigation::target_searches(
                world,
                actors,
                target_order,
                tick,
                navigation_danger,
                spike_pits,
            )
        };
        self.mobs
            .iter_mut()
            .map(|mob| {
                navigation::advance_mob(
                    mob,
                    world,
                    navigation::NavigationHazards::new(navigation_danger, spike_pits)
                        .with_timed(timed.as_ref()),
                    &searches,
                    frozen,
                    navigation::NavigationParameters {
                        tick,
                        policy: self.navigation_policy,
                        sight_targets: &sight_targets,
                    },
                    &mut budget,
                )
            })
            .collect()
    }

    pub(crate) fn mine_contacts(
        &self,
        world: &World,
        traces: &[MovementTrace],
    ) -> BTreeSet<EntityId> {
        world
            .bombs
            .values()
            .filter(|bomb| matches!(bomb.trigger(), BombTrigger::Contact))
            .filter(|bomb| {
                traces.iter().any(|trace| {
                    trace
                        .segments()
                        .any(|segment| segment.overlaps_cell(bomb.cell()))
                })
            })
            .map(|bomb| bomb.id())
            .collect()
    }

    pub(crate) fn spawn(
        &mut self,
        world: &World,
        actors: &[Actor],
        tick: Tick,
        ids: &mut impl Iterator<Item = EntityId>,
        forbidden: &BTreeSet<CellId>,
    ) -> Result<usize, ()> {
        let mut spawned = 0;
        for index in 0..MAX_LAIRS {
            if !self.lairs[index].next_spawn_at.is_some_and(|at| at <= tick) {
                continue;
            }
            let start = self.lairs[index].priority;
            if self.lifecycle == LairLifecycle::Periodic {
                self.lairs[index].next_spawn_at = Some(Tick(
                    tick.0
                        .checked_add(self.settings.spawn_ticks())
                        .expect("lair interval was preflight before mutation"),
                ));
                self.lairs[index].priority = (start + 1) % 4;
            }
            if self.mobs.len() >= MAX_MOBS
                || self.living_mobs(index) >= usize::from(self.settings.mobs_per_lair())
            {
                continue;
            }
            let Some(cell) = (0..4)
                .map(|offset| adjacent(self.lairs[index].cell, (start + offset) % 4))
                .find(|&cell| spawn_is_clear(cell, world, actors, &self.mobs, tick, forbidden))
            else {
                continue;
            };
            let Some(id) = ids.next() else { return Err(()) };
            self.mobs.push(Mob {
                id,
                lair: index as u8,
                position: Position::center(cell),
                heading: Direction::South,
                residual: 0,
                leg_origin: Position::center(cell),
                retreat_anchor: None,
                hazard_escape_leg: false,
            });
            if self.lifecycle == LairLifecycle::ReplaceOnDeath {
                self.lairs[index].next_spawn_at = None;
                self.lairs[index].priority = (start + 1) % 4;
            }
            spawned += 1;
        }
        Ok(spawned)
    }

    pub(crate) fn mobs(&self) -> &[Mob] {
        &self.mobs
    }

    pub(crate) fn overlaps_cell(&self, cell: CellId) -> bool {
        self.mobs
            .iter()
            .any(|mob| movement::position_overlaps_cell(mob.position, cell))
    }

    fn living_mobs(&self, index: usize) -> usize {
        self.mobs
            .iter()
            .filter(|mob| usize::from(mob.lair) == index)
            .count()
    }

    #[cfg(test)]
    pub(crate) fn insert_test_mob(
        &mut self,
        id: EntityId,
        lair: u8,
        position: Position,
        heading: Direction,
    ) {
        self.mobs.push(Mob {
            id,
            lair,
            position,
            heading,
            residual: 0,
            leg_origin: Position::center(position.cell().expect("test mob is on the board")),
            retreat_anchor: None,
            hazard_escape_leg: false,
        });
    }
}

/// Fixed pillar overlay for rules8, independent of arena-generation randomness.
#[must_use]
pub fn lair_layout_v1(board: BoardSize) -> [CellId; MAX_LAIRS] {
    match board {
        BoardSize::FifteenByThirteen => [CellId::new(6, 6), CellId::new(8, 6)],
        BoardSize::ThirteenByEleven => [CellId::new(6, 4), CellId::new(6, 6)],
        BoardSize::ElevenByNine => [CellId::new(4, 4), CellId::new(6, 4)],
    }
}

pub(crate) fn adjacent(cell: CellId, direction: u8) -> CellId {
    match direction {
        0 => CellId::new(cell.column, cell.row - 1),
        1 => CellId::new(cell.column + 1, cell.row),
        2 => CellId::new(cell.column, cell.row + 1),
        _ => CellId::new(cell.column - 1, cell.row),
    }
}

fn direction_toward(position: Position, target: Position) -> Direction {
    if position.x < target.x {
        Direction::East
    } else if position.x > target.x {
        Direction::West
    } else if position.y < target.y {
        Direction::South
    } else {
        Direction::North
    }
}

fn spawn_is_clear(
    cell: CellId,
    world: &World,
    actors: &[Actor],
    mobs: &[Mob],
    tick: Tick,
    forbidden: &BTreeSet<CellId>,
) -> bool {
    traversable(cell, world, &BTreeSet::new(), tick)
        && !forbidden.contains(&cell)
        && world.oil.state(cell).is_none()
        && !actors
            .iter()
            .any(|actor| actor.alive() && movement::position_overlaps_cell(actor.position(), cell))
        && !mobs
            .iter()
            .any(|mob| movement::position_overlaps_cell(mob.position, cell))
}

fn traversable(cell: CellId, world: &World, danger: &BTreeSet<CellId>, tick: Tick) -> bool {
    world.arena.terrain(cell) == Some(Terrain::Floor)
        && !world.arena.blocks().contains(&cell)
        && !world.bombs.values().any(|bomb| bomb.cell() == cell)
        && !world.oil.unlit(cell)
        && !world.has_fire(cell, tick)
        && !danger.contains(&cell)
}
