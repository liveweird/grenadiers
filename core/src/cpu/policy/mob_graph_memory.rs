use super::UtilityMemory;
use crate::game::{CellId, Direction, EntityId, Position, Tick};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MobGraphPhase {
    LeaveBranch,
    ReachShelter,
    LeaveStoppedCorridor,
    ReachStoppedShelter,
    Completed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MobGraphIntent {
    pub(crate) phase: MobGraphPhase,
    pub(crate) waypoint: CellId,
    pub(crate) direction: Direction,
    pub(crate) entry_cell: CellId,
    pub(crate) rejected_direction: Direction,
    pub(crate) mob: EntityId,
    pub(crate) expires: Tick,
    pub(crate) last_position: Position,
}

impl UtilityMemory {
    pub(crate) const fn mob_graph_intent(&self) -> Option<MobGraphIntent> {
        self.mob_graph_intent
    }

    pub(crate) const fn with_mob_graph_intent(mut self, next: Option<MobGraphIntent>) -> Self {
        self.mob_graph_intent = next;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cpu::{MemoryKey, WorldId};
    use crate::game::SeatId;

    #[test]
    fn revoking_execution_keeps_only_the_completed_branch_record() {
        let memory = UtilityMemory::new(MemoryKey {
            world: WorldId {
                room_instance: 1,
                physical_round: 1,
            },
            cpu_seat: SeatId::Two,
        });
        let intent = MobGraphIntent {
            phase: MobGraphPhase::ReachShelter,
            waypoint: CellId::new(5, 3),
            direction: Direction::West,
            entry_cell: CellId::new(7, 1),
            rejected_direction: Direction::East,
            mob: EntityId(5),
            expires: Tick(100),
            last_position: Position::center(CellId::new(6, 3)),
        };
        assert_eq!(
            memory
                .with_mob_graph_intent(Some(intent))
                .without_execution_authority()
                .mob_graph_intent(),
            None
        );
        let completed = MobGraphIntent {
            phase: MobGraphPhase::Completed,
            ..intent
        };
        assert_eq!(
            memory
                .with_mob_graph_intent(Some(completed))
                .without_execution_authority()
                .mob_graph_intent(),
            Some(completed)
        );
    }
}
