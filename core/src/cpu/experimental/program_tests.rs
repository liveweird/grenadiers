use crate::cpu::{MovementIntent, WorkBudget};
use crate::game::{CellId, Direction, Position, Terrain};

use super::program::{
    OwnProgram, RivalProgram, approach_direction, own_intent, retreat_direction, rival_intent,
};
use super::tests::{observation, rebuild};

#[test]
fn own_programs_have_exact_root_reengage_and_stop_boundaries() {
    let reengage = Some(Direction::West);
    for (program, last_root) in [
        (OwnProgram::Move(Direction::South), 11),
        (OwnProgram::Plant(Direction::South), 59),
    ] {
        assert_eq!(
            own_intent(program, 0, reengage),
            MovementIntent::Direction(Direction::South)
        );
        assert_eq!(
            own_intent(program, last_root, reengage),
            MovementIntent::Direction(Direction::South)
        );
        assert_eq!(
            own_intent(program, last_root + 1, reengage),
            MovementIntent::Stop
        );
        assert_eq!(
            own_intent(program, 210, reengage),
            MovementIntent::Direction(Direction::West)
        );
        assert_eq!(
            own_intent(program, 221, reengage),
            MovementIntent::Direction(Direction::West)
        );
        assert_eq!(own_intent(program, 222, reengage), MovementIntent::Stop);
    }
}

#[test]
fn rival_programs_have_exact_continue_and_counter_retreat_boundaries() {
    assert_eq!(
        rival_intent(
            RivalProgram::Continue,
            59,
            Direction::East,
            Direction::North
        ),
        MovementIntent::Direction(Direction::East)
    );
    assert_eq!(
        rival_intent(
            RivalProgram::Continue,
            60,
            Direction::East,
            Direction::North
        ),
        MovementIntent::Stop
    );
    assert_eq!(
        rival_intent(RivalProgram::Counter, 0, Direction::East, Direction::North),
        MovementIntent::Direction(Direction::East)
    );
    assert_eq!(
        rival_intent(RivalProgram::Counter, 1, Direction::East, Direction::North),
        MovementIntent::Direction(Direction::North)
    );
    assert_eq!(
        rival_intent(RivalProgram::Counter, 60, Direction::East, Direction::North),
        MovementIntent::Direction(Direction::North)
    );
    assert_eq!(
        rival_intent(RivalProgram::Counter, 61, Direction::East, Direction::North),
        MovementIntent::Stop
    );
}

#[test]
fn approach_uses_dominant_axis_and_fixed_cardinal_ties() {
    let own = Position::center(CellId::new(5, 5));
    assert_eq!(
        approach_direction(own, Position::center(CellId::new(7, 6))),
        Some(Direction::East)
    );
    assert_eq!(
        approach_direction(own, Position::center(CellId::new(6, 4))),
        Some(Direction::North)
    );
    assert_eq!(approach_direction(own, own), None);
}

#[test]
fn counter_retreat_uses_only_public_basis_corridor_then_distance_then_cardinal_tie() {
    let mut parts = observation(12).into_parts();
    let rival = Position::center(CellId::new(7, 5));
    let own = Position::center(CellId::new(5, 5));
    for actor in &mut parts.actors {
        let crate::cpu::ObservedActor::Visible(actor) = actor else {
            unreachable!()
        };
        if actor.id == crate::game::EntityId(1) {
            actor.position = rival;
        } else {
            actor.position = own;
        }
    }
    parts
        .arena
        .blocks
        .extend([CellId::new(7, 3), CellId::new(9, 5), CellId::new(7, 7)]);
    assert_eq!(
        retreat_direction(&rebuild(parts), own, rival, &mut WorkBudget::new(100)),
        Ok(Direction::West)
    );

    let mut tie = observation(12).into_parts();
    for cell in [
        CellId::new(7, 4),
        CellId::new(8, 5),
        CellId::new(7, 6),
        CellId::new(6, 5),
    ] {
        let index = tie.arena.index(cell).unwrap();
        tie.arena.terrain[index] = Terrain::Floor;
    }
    let center = Position::center(CellId::new(7, 5));
    assert_eq!(
        retreat_direction(&rebuild(tie), center, center, &mut WorkBudget::new(100)),
        Ok(Direction::North)
    );
}
