use crate::cpu::WorkBudget;
use crate::game::{CellId, Direction, Tick};

use super::TacticalScene;
use super::continuation_binding::bind_plant_continuation;
use super::program::BendProgram;
use super::rollout::BranchResult;
use super::tests::{confirmed_history, observation};

const BEND: BendProgram = BendProgram {
    root: Direction::West,
    turn: Direction::West,
    switch_offset: 75,
    end_offset: 75,
};

#[test]
fn six_branches_bind_one_actual_detonation_separate_from_the_requested_fuse() {
    let observed = observation(12);
    let scene = scene(&observed);
    let branch = branch(&scene, Tick(180));
    let continuation = bind_plant_continuation(&observed, &[branch; 6], &scene, Tick(13), BEND)
        .unwrap()
        .unwrap();
    assert_eq!(continuation.expected_detonation, Some(Tick(180)));
    assert_eq!(continuation.end_at, Tick(88));
    assert_eq!(continuation.retire_at, Tick(210));
    assert_eq!(continuation.observed_bomb, None);
}

#[test]
fn binding_rejects_disagreement_speed_change_and_invalid_actual_boundaries() {
    let observed = observation(12);
    let scene = scene(&observed);
    let accepted = branch(&scene, Tick(180));
    let mut cases = Vec::new();
    let mut disagreement = [accepted; 6];
    disagreement[5].own_bomb_detonation = Some(Tick(181));
    cases.push(disagreement);
    let mut speed = [accepted; 6];
    speed[2].own_speed_changed_during_escape = true;
    cases.push(speed);
    for actual in [Tick(15), Tick(80), Tick(194)] {
        cases.push([branch(&scene, actual); 6]);
    }
    for branches in cases {
        assert_eq!(
            bind_plant_continuation(&observed, &branches, &scene, Tick(13), BEND),
            Ok(None)
        );
    }
}

#[test]
fn canonical_detonation_keeps_the_legacy_retirement_contract() {
    let observed = observation(12);
    let scene = scene(&observed);
    let continuation = bind_plant_continuation(
        &observed,
        &[branch(&scene, Tick(193)); 6],
        &scene,
        Tick(13),
        BEND,
    )
    .unwrap()
    .unwrap();
    assert_eq!(continuation.expected_detonation, None);
    assert_eq!(continuation.retire_at, Tick(235));
}

fn scene(observed: &crate::cpu::Observation) -> TacticalScene {
    TacticalScene::new(
        observed,
        &confirmed_history(observed),
        &mut WorkBudget::new(1_000),
    )
    .unwrap()
}

fn branch(scene: &TacticalScene, actual: Tick) -> BranchResult {
    BranchResult {
        win: false,
        own_demolition: 1,
        own_upgrade: 0,
        own_bomb_cell: Some(CellId::new(7, 7)),
        own_bomb_range: Some(2),
        own_bomb_detonation: Some(actual),
        own_speed_changed_during_escape: false,
        own_committed_endpoint: scene.own.position,
        own_endpoint: scene.own.position,
        rival_endpoint: scene.rival.position,
    }
}
