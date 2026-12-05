use std::collections::BTreeSet;

use crate::cpu::{MovementIntent, WorkBudget};
use crate::game::{
    ActorInit, Arena, BombTrigger, CellId, Direction, EntityId, Position, SeatId, SpeedLevel,
    State, Terrain, Tick, World,
};

use super::approach_turn::approach_turn_programs;
use super::foreign_escape_tests::{observe, stopped_history};
use super::program::BendProgram;
use super::{
    EscapeContinuation, History, OwnAdmission, RenewalDiagnostic, SelectionKind, TacticalScene,
    decide,
};

const OWN: SeatId = SeatId::Two;
const START: Tick = Tick(100);
const DETONATES_AT: Tick = Tick(205);

#[derive(Clone, Copy)]
pub(super) enum JunctionRoute {
    EastThenNorth,
    NorthThenWest,
    WestThenNorth,
}

impl JunctionRoute {
    pub(super) fn root(self) -> Direction {
        match self {
            Self::EastThenNorth => Direction::East,
            Self::NorthThenWest => Direction::North,
            Self::WestThenNorth => Direction::West,
        }
    }

    pub(super) fn turn(self) -> Direction {
        match self {
            Self::EastThenNorth => Direction::North,
            Self::NorthThenWest => Direction::West,
            Self::WestThenNorth => Direction::North,
        }
    }
}

#[test]
fn two_cell_junction_selects_the_nonplant_bend_after_straight_roots_fail() {
    assert_selected_bend(JunctionRoute::EastThenNorth);
}

#[test]
fn rotated_public_scene_selects_the_equivalent_nonplant_bend() {
    assert_selected_bend(JunctionRoute::NorthThenWest);
}

#[test]
fn mirrored_public_scene_selects_the_equivalent_nonplant_bend() {
    assert_selected_bend(JunctionRoute::WestThenNorth);
}

#[test]
fn failed_active_renewal_does_not_invoke_the_fresh_approach_fallback() {
    let state = fixture(JunctionRoute::EastThenNorth);
    let observed = observe(&state, OWN);
    let ordinary = decide(
        &observed,
        &stopped_history(&observed),
        Tick(START.0 + 1),
        &mut WorkBudget::new(65_536),
    );
    assert!(ordinary.proposal.is_ok());
    assert_eq!(
        ordinary.diagnostics.selected.unwrap().turn,
        Some(Direction::North)
    );

    let continuation = EscapeContinuation {
        owner: EntityId(1),
        bomb_cell: CellId::new(11, 7),
        bomb_range: 5,
        placed_at: Tick(25),
        started_at: START,
        root: Direction::West,
        turn: Direction::West,
        switch_at: Tick(160),
        end_at: Tick(160),
        retire_at: Tick(235),
        expected_detonation: Some(DETONATES_AT),
        observed_bomb: Some(EntityId(40)),
        speed: SpeedLevel::Base,
        initial_residual: 48,
    };
    let mut active = stopped_history(&observed);
    active.active_continuation = Some(continuation);
    let refused = decide(
        &observed,
        &active,
        Tick(START.0 + 1),
        &mut WorkBudget::new(65_536),
    );

    assert!(refused.proposal.is_err());
    assert_eq!(refused.continuation, Some(continuation));
    assert!(matches!(
        refused.diagnostics.renewal,
        RenewalDiagnostic::Refused(_)
    ));
    assert_eq!(refused.diagnostics.selected, None);
}

#[test]
fn off_center_arrival_offers_both_neighboring_cadence_three_switches() {
    for route in [
        JunctionRoute::EastThenNorth,
        JunctionRoute::NorthThenWest,
        JunctionRoute::WestThenNorth,
    ] {
        let state = fixture(route);
        let observed = observe(&state, OWN);
        let scene = TacticalScene::new(
            &observed,
            &stopped_history(&observed),
            &mut WorkBudget::new(1_000),
        )
        .unwrap();
        let programs =
            approach_turn_programs(&observed, &scene, &mut WorkBudget::new(1_000)).unwrap();
        let expected = [
            BendProgram {
                root: route.root(),
                turn: route.turn(),
                switch_offset: 36,
                end_offset: 96,
            },
            BendProgram {
                root: route.root(),
                turn: route.turn(),
                switch_offset: 39,
                end_offset: 99,
            },
        ];

        assert!(expected.iter().all(|program| programs.contains(program)));
        assert!(programs.len() <= 16);
    }
}

fn assert_selected_bend(route: JunctionRoute) {
    let state = fixture(route);
    let observed = observe(&state, OWN);
    let decision = decide(
        &observed,
        &stopped_history(&observed),
        Tick(START.0 + 1),
        &mut WorkBudget::new(65_536),
    );
    let proposal = decision
        .proposal
        .expect("the only survivable route bends at the junction");
    let selected = decision
        .diagnostics
        .selected
        .expect("the selected public route is diagnosed");

    assert_eq!(proposal.intent.manual, None);
    assert_eq!(
        proposal.intent.movement,
        MovementIntent::Direction(route.root())
    );
    assert_eq!(decision.continuation, None);
    assert_eq!(selected.kind, SelectionKind::ProjectedMove);
    assert_eq!(selected.manual, None);
    assert_eq!(selected.root, Some(route.root()));
    assert_eq!(selected.turn, Some(route.turn()));
    assert!(matches!(selected.switch_at, Some(Tick(137) | Tick(140))));
    assert!(matches!(selected.end_at, Some(Tick(197) | Tick(200))));
    assert_eq!(selected.bomb, None);
}

pub(super) fn fixture(route: JunctionRoute) -> State {
    fixture_with_motion(route, SpeedLevel::Base, 0).0
}

pub(super) fn fixture_with_motion(
    route: JunctionRoute,
    speed: SpeedLevel,
    priming_updates: u64,
) -> (State, History) {
    let template = super::tests::observation(START.0);
    let mut terrain: [Terrain; crate::game::arena::ARENA_CELL_COUNT] =
        template.parts().arena.terrain.clone().try_into().unwrap();
    let (own, walls, bomb) = match route {
        JunctionRoute::EastThenNorth => (
            Position {
                x: Position::center(CellId::new(5, 7)).x + 168,
                y: Position::center(CellId::new(5, 7)).y,
            },
            [
                CellId::new(4, 7),
                CellId::new(5, 6),
                CellId::new(5, 8),
                CellId::new(6, 6),
                CellId::new(6, 8),
                CellId::new(7, 8),
            ],
            CellId::new(11, 7),
        ),
        JunctionRoute::NorthThenWest => (
            Position {
                x: Position::center(CellId::new(7, 9)).x,
                y: Position::center(CellId::new(7, 9)).y - 168,
            },
            [
                CellId::new(7, 10),
                CellId::new(6, 9),
                CellId::new(8, 9),
                CellId::new(6, 8),
                CellId::new(8, 8),
                CellId::new(8, 7),
            ],
            CellId::new(7, 3),
        ),
        JunctionRoute::WestThenNorth => (
            Position {
                x: Position::center(CellId::new(9, 7)).x - 168,
                y: Position::center(CellId::new(9, 7)).y,
            },
            [
                CellId::new(10, 7),
                CellId::new(9, 6),
                CellId::new(9, 8),
                CellId::new(8, 6),
                CellId::new(8, 8),
                CellId::new(7, 8),
            ],
            CellId::new(3, 7),
        ),
    };
    for cell in walls {
        terrain[usize::from(cell.row) * usize::from(crate::game::arena::ARENA_WIDTH)
            + usize::from(cell.column)] = Terrain::Wall;
    }
    let arena = Arena::new(
        terrain,
        BTreeSet::new(),
        [CellId::new(1, 1), CellId::new(13, 11)],
    )
    .unwrap();
    let priming_distance =
        i32::try_from(priming_updates * u64::from(speed.units_per_second()) / 60).unwrap();
    let initial = offset(own, route.root(), -priming_distance);
    let mut state = State::new_at_tick(
        super::model_differential_tests::rules(&template),
        World::new(arena),
        [
            actor(
                1,
                SeatId::One,
                Position::center(CellId::new(13, 11)),
                Direction::East,
                SpeedLevel::Base,
            ),
            actor(2, OWN, initial, route.root(), speed),
        ],
        Tick(START.0 - priming_updates),
    )
    .unwrap();
    state
        .insert_test_bomb(
            EntityId(40),
            bomb,
            EntityId(1),
            6,
            Tick(DETONATES_AT.0 - 180),
            BombTrigger::Timed {
                detonates_at: DETONATES_AT,
            },
        )
        .unwrap();
    let before = observe(&state, OWN);
    let mut history = stopped_history(&before);
    if priming_updates > 0 {
        history
            .admitted(OwnAdmission {
                key: history.key(),
                execution_tick: Tick(state.tick().0 + 1),
                movement: Some(MovementIntent::Direction(route.root())),
                bomb_accepted: false,
            })
            .unwrap();
        advance(&mut state, route.root(), priming_updates);
        let observed = observe(&state, OWN);
        history
            .observe(&observed, &mut WorkBudget::new(1_000))
            .unwrap();
    }
    assert_eq!(state.actors()[OWN.index()].position(), own);
    (state, history)
}

fn actor(
    id: u32,
    seat: SeatId,
    position: Position,
    heading: Direction,
    speed: SpeedLevel,
) -> ActorInit {
    ActorInit {
        id: EntityId(id),
        seat,
        position,
        heading,
        speed,
    }
}

fn offset(position: Position, direction: Direction, distance: i32) -> Position {
    match direction {
        Direction::North => Position {
            y: position.y - distance,
            ..position
        },
        Direction::East => Position {
            x: position.x + distance,
            ..position
        },
        Direction::South => Position {
            y: position.y + distance,
            ..position
        },
        Direction::West => Position {
            x: position.x - distance,
            ..position
        },
    }
}

pub(super) fn advance(state: &mut State, direction: Direction, updates: u64) {
    for update in 0..updates {
        let inputs = (update == 0).then_some(crate::game::SeatInput {
            seat: OWN,
            action: crate::game::InputAction::Press(direction),
        });
        state.step(&inputs.into_iter().collect::<Vec<_>>()).unwrap();
    }
}
