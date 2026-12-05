use crate::cpu::{
    BombKnowledge, ObservedActor, ObservedBomb, ObservedBombTrigger, ObservedPickup,
    UnknownBombFacts, WorkBudget,
};
use crate::game::{BlastKind, CellId, Direction, EntityId, PickupKind, Position, Tick};

use super::Diagnostics;
use super::pair::MovementOrder;
use super::program::{BendProgram, OwnProgram, RivalProgram};
use super::rollout::{BranchResult, rollout_branch};
use super::scenario_build::{ScenarioCache, build_scenario};
use super::scene::TacticalScene;
use super::tests::{confirmed_history, observation, rebuild};

const BEND: BendProgram = BendProgram {
    root: Direction::South,
    turn: Direction::South,
    switch_offset: 60,
    end_offset: 60,
};

fn occupied_rival_bomb_fixture(
    trap_own: bool,
    rival_bomb_remaining: u16,
    speed_pickup: bool,
) -> crate::cpu::Observation {
    let mut parts = observation(459).into_parts();
    let ObservedActor::Visible(rival) = &mut parts.actors[0] else {
        unreachable!()
    };
    rival.position = Position::center(CellId::new(10, 9));
    rival.heading = Direction::South;
    rival.bomb_capacity = 2;
    rival.live_bomb_count = 1;
    let rival_id = rival.id;
    let ObservedActor::Visible(own) = &mut parts.actors[1] else {
        unreachable!()
    };
    own.position = Position::center(CellId::new(3, 3));
    own.heading = Direction::South;
    parts
        .arena
        .blocks
        .extend([CellId::new(11, 9), CellId::new(10, 10), CellId::new(9, 9)]);
    if trap_own {
        parts.arena.blocks.push(CellId::new(3, 4));
    }
    if speed_pickup {
        parts.pickups.push(ObservedPickup {
            cell: CellId::new(3, 4),
            kind: PickupKind::MovementSpeed,
        });
    }
    parts.bombs = BombKnowledge::Visible(vec![ObservedBomb {
        id: EntityId(40),
        placed_at: Tick(300),
        cell: CellId::new(10, 8),
        owner: rival_id,
        range: 2,
        trigger: ObservedBombTrigger::Timed {
            remaining_ticks: rival_bomb_remaining,
            paused: false,
        },
        blast: BlastKind::Standard,
        unknown: UnknownBombFacts::ALL,
    }]);
    rebuild(parts)
}

fn all_six_branches(observed: &crate::cpu::Observation) -> Vec<Option<BranchResult>> {
    let scene = TacticalScene::new(
        observed,
        &confirmed_history(observed),
        &mut WorkBudget::new(1_000),
    )
    .unwrap();
    let mut work = WorkBudget::new(65_536);
    let empty = build_scenario(observed, &[], &mut work).unwrap();
    let mut cache = ScenarioCache::default();
    let mut diagnostics = Diagnostics::default();
    let mut branches = Vec::new();
    for rival in [
        RivalProgram::Continue,
        RivalProgram::Counter,
        RivalProgram::Stationary,
    ] {
        for order in [MovementOrder::OwnFirst, MovementOrder::RivalFirst] {
            branches.push(
                rollout_branch(
                    observed,
                    &scene,
                    &empty,
                    Tick(460),
                    OwnProgram::BentPlant(BEND),
                    rival,
                    Direction::North,
                    order,
                    true,
                    None,
                    &mut cache,
                    &mut work,
                    &mut diagnostics,
                )
                .unwrap(),
            );
        }
    }
    assert!(work.spent() <= 65_536, "spent {}", work.spent());
    branches
}

#[test]
fn predicted_rival_death_does_not_certify_six_trapped_own_plant_branches() {
    let branches = all_six_branches(&occupied_rival_bomb_fixture(true, 160, false));

    assert_eq!(branches, vec![None; 6]);
}

#[test]
fn predicted_rival_death_remains_a_win_after_six_safe_own_plant_suffixes() {
    let branches = all_six_branches(&occupied_rival_bomb_fixture(false, 160, false));

    assert_eq!(branches.len(), 6);
    assert!(
        branches
            .iter()
            .all(|branch| branch.is_some_and(|result| result.win))
    );
}

#[test]
fn same_update_predicted_rival_death_still_rejects_a_trapped_own_plant() {
    let branches = all_six_branches(&occupied_rival_bomb_fixture(true, 1, false));

    assert_eq!(branches, vec![None; 6]);
}

#[test]
fn safety_suffix_retains_speed_change_evidence_but_not_late_upgrade_value() {
    let branches = all_six_branches(&occupied_rival_bomb_fixture(false, 1, true));

    assert!(branches.iter().all(|branch| {
        branch.is_some_and(|result| {
            result.win
                && result.own_speed_changed_during_escape
                && result.own_upgrade == 0
                && result.own_committed_endpoint == result.own_endpoint
        })
    }));
}
