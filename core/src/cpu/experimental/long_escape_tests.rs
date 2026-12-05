use crate::cpu::WorkBudget;
use crate::game::Direction;

use super::foreign_escape_tests::observe;
use super::long_escape::long_straight_program;
use super::map37_counterplay_tests::{OWN, fixture};
use super::program::{BendProgram, bend_program};
use super::tests::confirmed_history;
use super::{NoPlan, TacticalScene};

const EXPECTED: BendProgram = BendProgram {
    root: Direction::West,
    turn: Direction::West,
    switch_offset: 75,
    end_offset: 75,
};

#[test]
fn map37_derives_one_seventy_five_update_straight_refuge_when_no_bend_exists() {
    let observed = observe(&fixture(), OWN);
    let tactical = scene(&observed);
    let mut work = WorkBudget::new(65_536);
    assert_eq!(
        bend_program(&observed, &tactical, Direction::West, &mut work).unwrap(),
        None
    );
    assert_eq!(
        long_straight_program(&observed, &tactical, Direction::West, &mut work).unwrap(),
        Some(EXPECTED)
    );
}

#[test]
fn long_refuge_rejects_uncentered_transverse_motion_and_precharges_corridor_scans() {
    let observed = observe(&fixture(), OWN);
    let tactical = scene(&observed);
    let mut ample = WorkBudget::new(65_536);
    assert_eq!(
        long_straight_program(&observed, &tactical, Direction::West, &mut ample).unwrap(),
        Some(EXPECTED)
    );
    let exact = ample.spent();
    let mut below = WorkBudget::new(exact - 1);
    assert_eq!(
        long_straight_program(&observed, &tactical, Direction::West, &mut below),
        Err(NoPlan::WorkExhausted)
    );
    assert_eq!(below.spent(), 0);

    let uncentered = observe(&fixture(), OWN);
    let mut tactical = scene(&uncentered);
    tactical.own.position.y += 1;
    assert_eq!(
        long_straight_program(
            &uncentered,
            &tactical,
            Direction::West,
            &mut WorkBudget::new(65_536),
        )
        .unwrap(),
        None
    );

    let crossing = observe(&fixture(), OWN);
    let mut tactical = scene(&crossing);
    tactical.own.position.x = 12_290;
    assert_eq!(
        long_straight_program(
            &crossing,
            &tactical,
            Direction::West,
            &mut WorkBudget::new(65_536),
        )
        .unwrap(),
        None
    );
}

fn scene(observed: &crate::cpu::Observation) -> TacticalScene {
    TacticalScene::new(
        observed,
        &confirmed_history(observed),
        &mut WorkBudget::new(1_000),
    )
    .unwrap()
}
