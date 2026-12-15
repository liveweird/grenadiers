use super::*;
use crate::game::Direction;

#[test]
fn same_tile_bounds_require_margin_but_exited_bounds_do_not() {
    let entry = crate::game::CellId::new(5, 5);
    assert!(rectangle_overlaps_cell(
        Position { x: 5_610, y: 5_632 },
        Position { x: 5_917, y: 5_632 },
        entry,
    ));
    assert!(!rectangle_overlaps_cell(
        Position { x: 5_610, y: 6_234 },
        Position { x: 5_917, y: 6_234 },
        entry,
    ));
}

#[test]
fn both_entry_departure_phases_require_the_same_tile_margin() {
    assert!(leaving_entry_phase(MobGraphPhase::LeaveBranch));
    assert!(leaving_entry_phase(MobGraphPhase::LeaveStoppedCorridor));
    assert!(!leaving_entry_phase(MobGraphPhase::ReachShelter));
    assert!(!leaving_entry_phase(MobGraphPhase::ReachStoppedShelter));
}

#[test]
fn completed_stopped_escape_suppresses_only_the_same_entry_mob_and_direction() {
    let entry = crate::game::CellId::new(5, 5);
    let completed = MobGraphIntent {
        phase: MobGraphPhase::Completed,
        waypoint: crate::game::CellId::new(7, 5),
        direction: Direction::East,
        entry_cell: entry,
        rejected_direction: Direction::South,
        mob: crate::game::EntityId(9),
        expires: Tick(100),
        last_position: Position::center(entry),
        retry_shorter_after_invalidation: false,
    };
    let first = super::super::mob_graph_geometry::GraphPursuit {
        waypoint: GraphWaypoint {
            direction: Direction::South,
            cell: crate::game::CellId::new(5, 6),
        },
        mob: crate::game::EntityId(9),
    };
    assert!(completed_rejects_stopped(completed, entry, first));
    assert!(!completed_rejects_stopped(
        MobGraphIntent {
            rejected_direction: Direction::North,
            ..completed
        },
        entry,
        first,
    ));
    assert!(!completed_rejects_stopped(
        completed,
        entry,
        super::super::mob_graph_geometry::GraphPursuit {
            mob: crate::game::EntityId(10),
            ..first
        },
    ));
}

#[test]
fn only_retention_selectors_enable_shorter_guidance_retries() {
    let intent = MobGraphIntent {
        phase: MobGraphPhase::ReachStoppedShelter,
        waypoint: crate::game::CellId::new(5, 5),
        direction: Direction::West,
        entry_cell: crate::game::CellId::new(7, 5),
        rejected_direction: Direction::South,
        mob: crate::game::EntityId(9),
        expires: Tick(100),
        last_position: Position::center(crate::game::CellId::new(6, 5)),
        retry_shorter_after_invalidation: true,
    };
    assert!(!GraphEgressSelector::MovingBranch.retries_retained_guidance(intent));
    assert!(!GraphEgressSelector::MovingBranchAndStoppedOneTurn.retries_retained_guidance(intent));
    assert!(GraphEgressSelector::RetainedStoppedOneTurn.retries_retained_guidance(intent));
    assert!(GraphEgressSelector::JunctionSightlineV74.retries_retained_guidance(intent));
    assert!(
        !GraphEgressSelector::RetainedStoppedOneTurn.retries_retained_guidance(MobGraphIntent {
            retry_shorter_after_invalidation: false,
            ..intent
        })
    );
    assert!(!GraphEgressSelector::MovingBranch.permits_stopped_one_turn());
    assert!(GraphEgressSelector::MovingBranchAndStoppedOneTurn.permits_stopped_one_turn());
    assert!(GraphEgressSelector::RetainedStoppedOneTurn.permits_stopped_one_turn());
    assert!(GraphEgressSelector::JunctionSightlineV74.permits_stopped_one_turn());
}
