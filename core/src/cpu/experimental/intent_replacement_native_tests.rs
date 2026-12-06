use std::collections::BTreeSet;

use crate::cpu::MovementIntent;
use crate::game::{Arena, CellId, Direction, Position, SeatId, SpeedLevel, State, Tick, World};

use super::foreign_escape_tests::{actor, apply_three};

const OWN: SeatId = SeatId::One;
const RIVAL: SeatId = SeatId::Two;

#[test]
fn held_three_replaces_a_revisited_direction_and_preserves_motion_until_stop() {
    let mut state = fixture();
    let start = state.actors()[OWN.index()].position();

    apply_three(
        &mut state,
        OWN,
        RIVAL,
        MovementIntent::Direction(Direction::East),
        false,
    );
    assert_eq!(
        state.actors()[OWN.index()].position(),
        Position {
            x: start.x + 153,
            y: start.y
        }
    );

    apply_three(
        &mut state,
        OWN,
        RIVAL,
        MovementIntent::Direction(Direction::South),
        false,
    );
    assert_eq!(
        state.actors()[OWN.index()].position(),
        Position {
            x: start.x,
            y: start.y + 1
        }
    );

    apply_three(
        &mut state,
        OWN,
        RIVAL,
        MovementIntent::Direction(Direction::East),
        false,
    );
    let returned = Position {
        x: start.x + 152,
        y: start.y,
    };
    assert_eq!(state.actors()[OWN.index()].position(), returned);

    apply_three(&mut state, OWN, RIVAL, MovementIntent::Stop, false);
    assert_eq!(state.actors()[OWN.index()].position(), returned);
    apply_three(
        &mut state,
        OWN,
        RIVAL,
        MovementIntent::Direction(Direction::East),
        false,
    );
    assert_eq!(
        state.actors()[OWN.index()].position(),
        Position {
            x: returned.x + 153,
            y: start.y
        }
    );
    assert_eq!(state.tick(), Tick(115));
    assert!(state.actors().iter().all(|actor| actor.alive()));
}

fn fixture() -> State {
    let observed = super::tests::observation(100);
    let terrain = observed.parts().arena.terrain.clone().try_into().unwrap();
    let arena = Arena::new(
        terrain,
        BTreeSet::new(),
        [CellId::new(1, 1), CellId::new(13, 11)],
    )
    .unwrap();
    State::new_at_tick(
        super::model_differential_tests::rules(&observed),
        World::new(arena),
        [
            actor(
                1,
                OWN,
                Position::center(CellId::new(5, 5)),
                Direction::East,
                SpeedLevel::Base,
            ),
            actor(
                2,
                RIVAL,
                Position::center(CellId::new(11, 9)),
                Direction::North,
                SpeedLevel::Base,
            ),
        ],
        Tick(100),
    )
    .unwrap()
}
