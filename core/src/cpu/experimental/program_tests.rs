use crate::cpu::{MovementIntent, ObservedActor, WorkBudget};
use crate::game::{CellId, Direction, Position, Terrain};

use super::TacticalScene;
use super::program::{
    BendProgram, OwnProgram, RivalProgram, alignment_programs, approach_direction, bend_program,
    own_intent, retreat_direction, rival_intent,
};
use super::tests::{confirmed_history, observation, rebuild};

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
fn bent_plant_switches_once_on_three_update_boundaries() {
    let program = OwnProgram::BentPlant(BendProgram {
        root: Direction::West,
        turn: Direction::South,
        switch_offset: 21,
        end_offset: 60,
    });
    assert_eq!(
        own_intent(program, 20, None),
        MovementIntent::Direction(Direction::West)
    );
    assert_eq!(
        own_intent(program, 21, None),
        MovementIntent::Direction(Direction::South)
    );
    assert_eq!(
        own_intent(program, 59, None),
        MovementIntent::Direction(Direction::South)
    );
    assert_eq!(own_intent(program, 60, None), MovementIntent::Stop);
    assert_eq!(
        own_intent(program, 209, Some(Direction::East)),
        MovementIntent::Stop
    );
    assert_eq!(
        own_intent(program, 210, Some(Direction::East)),
        MovementIntent::Stop
    );
}

#[test]
fn seed17_frontier_derives_only_the_west_then_south_bend() {
    let mut parts = super::commitment_tests::seed17_stall_snapshot().into_parts();
    let crate::cpu::ObservedActor::Visible(own) = &mut parts.actors[1] else {
        unreachable!()
    };
    own.position = Position::center(CellId::new(2, 1));
    let observed = rebuild(parts);
    let scene = TacticalScene::new(
        &observed,
        &confirmed_history(&observed),
        &mut WorkBudget::new(1_000),
    )
    .unwrap();
    assert_eq!(
        bend_program(
            &observed,
            &scene,
            Direction::West,
            &mut WorkBudget::new(1_000)
        ),
        Ok(Some(BendProgram {
            root: Direction::West,
            turn: Direction::South,
            switch_offset: 21,
            end_offset: 60,
        }))
    );
    for direction in [Direction::North, Direction::East, Direction::South] {
        assert_eq!(
            bend_program(&observed, &scene, direction, &mut WorkBudget::new(1_000)),
            Ok(None)
        );
    }
}

#[test]
fn alignment_keeps_the_second_perpendicular_exit_when_the_first_is_blocked() {
    let mut parts = observation(20).into_parts();
    let ObservedActor::Visible(own) = &mut parts.actors[1] else {
        unreachable!()
    };
    own.position = Position {
        x: Position::center(CellId::new(7, 7)).x,
        y: Position::center(CellId::new(7, 7)).y + 345,
    };
    own.heading = Direction::North;
    parts.arena.blocks.push(CellId::new(6, 7));
    let observed = rebuild(parts);
    let scene = TacticalScene::new(
        &observed,
        &confirmed_history(&observed),
        &mut WorkBudget::new(1_000),
    )
    .unwrap();

    assert_eq!(
        alignment_programs(&observed, &scene, &mut WorkBudget::new(1_000)),
        Ok([
            None,
            Some(BendProgram {
                root: Direction::North,
                turn: Direction::East,
                switch_offset: 9,
                end_offset: 60,
            }),
        ])
    );
}

#[test]
fn upgraded_alignment_uses_the_earlier_safe_cadence_boundary() {
    let mut parts = observation(20).into_parts();
    let ObservedActor::Visible(own) = &mut parts.actors[1] else {
        unreachable!()
    };
    own.position = Position {
        x: Position::center(CellId::new(7, 7)).x,
        y: Position::center(CellId::new(7, 7)).y + 345,
    };
    own.heading = Direction::North;
    own.speed = crate::game::SpeedLevel::One;
    let observed = rebuild(parts);
    let scene = TacticalScene::new(
        &observed,
        &confirmed_history(&observed),
        &mut WorkBudget::new(1_000),
    )
    .unwrap();

    let programs = alignment_programs(&observed, &scene, &mut WorkBudget::new(1_000)).unwrap();
    assert_eq!(
        programs.map(|program| program.map(|program| program.switch_offset)),
        [Some(6), Some(6)]
    );
    assert_eq!(
        programs.map(|program| program.map(|program| program.turn)),
        [Some(Direction::West), Some(Direction::East)]
    );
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
