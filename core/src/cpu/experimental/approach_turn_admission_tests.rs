use crate::cpu::{MovementIntent, WorkBudget};
use crate::game::{Direction, InputAction, SeatId, SeatInput, Tick};

use super::approach_turn_acceptance_tests::{JunctionRoute, fixture};
use super::duel::DuelMotion;
use super::evaluation::evaluate;
use super::foreign_escape_tests::{apply_three, observe, stopped_history};
use super::navigation::{StrategicGoal, TerrainCache};
use super::pair::MovementOrder;
use super::program::{BendProgram, OwnProgram, retreat_direction};
use super::scenario_build::{ScenarioCache, build_scenario};
use super::{Diagnostics, TacticalScene};

const OWN: SeatId = SeatId::Two;
const RIVAL: SeatId = SeatId::One;

#[test]
fn zero_switch_selection_publishes_the_turn_and_matches_both_modeled_prefix_orders() {
    let mut state = fixture(JunctionRoute::EastThenNorth);
    for _ in 0..36 {
        state
            .step(&[
                SeatInput {
                    seat: OWN,
                    action: InputAction::Press(Direction::East),
                },
                SeatInput {
                    seat: RIVAL,
                    action: InputAction::Clear,
                },
            ])
            .unwrap();
    }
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

    let observed = observe(&state, OWN);
    let history = stopped_history(&observed);
    let execution_tick = Tick(state.tick().0 + 1);
    let scene = TacticalScene::new(&observed, &history, &mut WorkBudget::new(1_000)).unwrap();
    let mut work = WorkBudget::new(65_536);
    let scenario = build_scenario(&observed, &[], &mut work).unwrap();
    let goal = StrategicGoal::select(&observed, &scene, &mut work).unwrap();
    let retreat = retreat_direction(
        &observed,
        scene.own.position,
        scene.rival.position,
        &mut work,
    )
    .unwrap();
    let completed = evaluate(
        &observed,
        &scene,
        &scenario,
        execution_tick,
        OwnProgram::BentMove(BendProgram {
            root: Direction::East,
            turn: Direction::North,
            switch_offset: 0,
            end_offset: 60,
        }),
        retreat,
        goal,
        &mut ScenarioCache::default(),
        &mut TerrainCache::default(),
        &mut work,
        &mut Diagnostics::default(),
    )
    .unwrap()
    .expect("the assist-window projected turn completes");
    let proposal = completed.proposal;
    let selected = completed.selected;

    assert_eq!(selected.root, Some(Direction::East));
    assert_eq!(selected.turn, Some(Direction::North));
    assert_eq!(proposal.intent.manual, None);
    assert_eq!(completed.continuation, None);
    assert_eq!(selected.switch_at, Some(execution_tick));
    assert_eq!(
        proposal.intent.movement,
        MovementIntent::Direction(Direction::North)
    );

    let mut real = state.clone();
    apply_three(&mut real, OWN, RIVAL, proposal.intent.movement, false);
    let expected = real.actors()[OWN.index()].position();
    for order in [MovementOrder::OwnFirst, MovementOrder::RivalFirst] {
        let mut duel = DuelMotion::new(&scene, 0);
        for offset in 0..3 {
            duel.step(
                &observed,
                scenario.hazards(),
                scenario.timeline(),
                &scene,
                proposal.intent.movement,
                MovementIntent::Stop,
                order,
                Tick(execution_tick.0 + offset),
                &mut work,
            )
            .unwrap();
        }
        assert_eq!(duel.own.position, expected, "order {order:?}");
    }
}
