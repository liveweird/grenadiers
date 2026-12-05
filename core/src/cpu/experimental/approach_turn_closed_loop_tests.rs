use crate::cpu::{ManualIntent, MovementIntent, WorkBudget};
use crate::game::{CellId, Direction, InputAction, Position, SeatId, SeatInput, Tick};

use super::approach_turn::approach_turn_programs;
use super::approach_turn_acceptance_tests::{JunctionRoute, advance, fixture, fixture_with_motion};
use super::foreign_escape_tests::{apply_three, observe, stopped_history};
use super::program::BendProgram;
use super::{History, OwnAdmission, TacticalScene, decide};

const OWN: SeatId = SeatId::Two;
const RIVAL: SeatId = SeatId::One;

#[test]
fn speed_residual_and_mirror_switches_match_native_turn_assistance() {
    let cases = [
        (
            JunctionRoute::EastThenNorth,
            crate::game::SpeedLevel::Base,
            0,
            [36, 39],
            153,
        ),
        (
            JunctionRoute::EastThenNorth,
            crate::game::SpeedLevel::One,
            1,
            [30, 33],
            179,
        ),
        (
            JunctionRoute::WestThenNorth,
            crate::game::SpeedLevel::Four,
            2,
            [21, 24],
            256,
        ),
    ];
    for (route, speed, priming, switches, prefix_distance) in cases {
        let (state, history) = fixture_with_motion(route, speed, priming);
        let observed = observe(&state, OWN);
        let scene = TacticalScene::new(&observed, &history, &mut WorkBudget::new(1_000)).unwrap();
        let programs =
            approach_turn_programs(&observed, &scene, &mut WorkBudget::new(1_000)).unwrap();
        for switch in switches {
            assert!(programs.contains(&BendProgram {
                root: route.root(),
                turn: route.turn(),
                switch_offset: switch,
                end_offset: switch + 60,
            }));

            let (mut real, _) = fixture_with_motion(route, speed, priming);
            let start = real.actors()[OWN.index()].position();
            advance(&mut real, route.root(), 3);
            let prefix = real.actors()[OWN.index()].position();
            assert_eq!(
                directional_distance(start, prefix, route.root()),
                prefix_distance
            );
            advance(&mut real, route.root(), u64::from(switch - 3));
            let arrival = real.actors()[OWN.index()].position();
            let junction = Position::center(CellId::new(7, 7));
            let tolerance = crate::cpu::rules_config(&observed)
                .unwrap()
                .turn_assist()
                .unsigned_abs();
            assert_eq!(arrival.cell(), Some(CellId::new(7, 7)));
            assert!(
                coordinate(arrival, route.root()).abs_diff(coordinate(junction, route.root()))
                    <= tolerance
            );

            advance(&mut real, route.turn(), 6);
            let turned = real.actors()[OWN.index()].position();
            assert_eq!(
                coordinate(turned, route.root()),
                coordinate(junction, route.root())
            );
            assert!(directional_distance(arrival, turned, route.turn()) > 0);
        }
    }
}

#[test]
fn held_three_replanning_reaches_the_real_turn_and_survives_the_blast() {
    let mut state = fixture(JunctionRoute::EastThenNorth);
    let mut observed = observe(&state, OWN);
    let mut history = stopped_history(&observed);
    let initial = state.actors()[OWN.index()].position();
    let first = publish_and_apply(&mut state, &mut observed, &mut history);

    assert_eq!(first.movement, MovementIntent::Direction(Direction::East));
    assert!(!first.plant);
    assert!(!first.retained);
    assert_eq!(
        state.actors()[OWN.index()].position(),
        Position {
            x: initial.x + 153,
            y: initial.y,
        },
        "the admitted held-3 prefix uses the native fixed-point cadence"
    );

    let junction = Position::center(CellId::new(7, 7));
    let clear_of_blast = Position::center(CellId::new(7, 6)).y;
    let mut saw_turn = false;
    let mut turn_publications = 0;
    while state.tick() < Tick(180) && state.actors()[OWN.index()].position().y >= clear_of_blast {
        let before = state.actors()[OWN.index()].position();
        let publication = publish_and_apply(&mut state, &mut observed, &mut history);
        match publication.movement {
            MovementIntent::Direction(Direction::East) if !saw_turn => {}
            MovementIntent::Direction(Direction::North) => {
                if !saw_turn {
                    assert_ne!(
                        before.x, junction.x,
                        "the selected turn must exercise native off-center assistance"
                    );
                }
                saw_turn = true;
                turn_publications += 1;
            }
            MovementIntent::Direction(Direction::East) => {
                panic!("the closed loop switched back to its approach after turning")
            }
            other => panic!("the forced junction route refused or oscillated: {other:?}"),
        }
    }

    let escaped = state.actors()[OWN.index()].position();
    assert!(saw_turn);
    assert!(turn_publications >= 2);
    assert_eq!(escaped.x, junction.x, "turn assistance restores centerline");
    assert!(escaped.y < clear_of_blast);
    assert!(escaped.cell().unwrap().row <= 6);

    while state.tick() < Tick(205) {
        state
            .step(&[
                SeatInput {
                    seat: OWN,
                    action: InputAction::Clear,
                },
                SeatInput {
                    seat: RIVAL,
                    action: InputAction::Clear,
                },
            ])
            .unwrap();
    }
    assert!(state.world().hazards().contains_key(&CellId::new(5, 7)));
    assert!(state.world().hazards().contains_key(&CellId::new(7, 7)));
    assert!(state.actors()[OWN.index()].alive());
    assert_eq!(state.result(), None);
}

fn publish_and_apply(
    state: &mut crate::game::State,
    observed: &mut crate::cpu::Observation,
    history: &mut History,
) -> Publication {
    let execution_tick = Tick(state.tick().0 + 1);
    let decision = decide(
        observed,
        history,
        execution_tick,
        &mut WorkBudget::new(65_536),
    );
    let proposal = decision
        .proposal
        .expect("the fresh approach-turn route replans every publication");
    let plant = proposal.intent.manual == Some(ManualIntent::Bomb);
    let retained = decision.continuation.is_some();
    history.remember_decision(&decision);
    history
        .admitted(OwnAdmission {
            key: history.key(),
            execution_tick,
            movement: Some(proposal.intent.movement),
            bomb_accepted: plant,
        })
        .unwrap();
    apply_three(state, OWN, RIVAL, proposal.intent.movement, plant);
    *observed = observe(state, OWN);
    history
        .observe(observed, &mut WorkBudget::new(1_000))
        .unwrap();
    Publication {
        movement: proposal.intent.movement,
        plant,
        retained,
    }
}

struct Publication {
    movement: MovementIntent,
    plant: bool,
    retained: bool,
}

fn coordinate(position: Position, direction: Direction) -> i32 {
    match direction {
        Direction::North | Direction::South => position.y,
        Direction::East | Direction::West => position.x,
    }
}

fn directional_distance(from: Position, to: Position, direction: Direction) -> u32 {
    let distance = match direction {
        Direction::North => from.y - to.y,
        Direction::East => to.x - from.x,
        Direction::South => to.y - from.y,
        Direction::West => from.x - to.x,
    };
    u32::try_from(distance).unwrap_or(0)
}
