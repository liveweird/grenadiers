use crate::cpu::{
    BombKnowledge, MovementIntent, ObservedActor, ObservedBomb, ObservedBombTrigger,
    UnknownBombFacts, WorkBudget,
};
use crate::game::{BlastKind, CellId, Direction, EntityId, Position, Tick};

use super::Diagnostics;
use super::evaluation::all_bent_move_prefixes_progress;
use super::pair::MovementOrder;
use super::program::RivalProgram;
use super::program::{BendProgram, OwnProgram, own_intent};
use super::rollout::{BranchResult, rollout_branch};
use super::scenario_build::{ScenarioCache, build_scenario};
use super::scene::TacticalScene;
use super::tests::{confirmed_history, observation, rebuild};

#[test]
fn bent_move_switches_once_stops_after_the_second_leg_and_never_reengages() {
    let program = OwnProgram::BentMove(BendProgram {
        root: Direction::North,
        turn: Direction::West,
        switch_offset: 42,
        end_offset: 102,
    });

    assert_eq!(
        own_intent(program, 41, Some(Direction::South)),
        MovementIntent::Direction(Direction::North)
    );
    assert_eq!(
        own_intent(program, 42, Some(Direction::South)),
        MovementIntent::Direction(Direction::West)
    );
    assert_eq!(
        own_intent(program, 101, Some(Direction::South)),
        MovementIntent::Direction(Direction::West)
    );
    assert_eq!(
        own_intent(program, 102, Some(Direction::South)),
        MovementIntent::Stop
    );
    assert_eq!(
        own_intent(program, 210, Some(Direction::South)),
        MovementIntent::Stop
    );
}

#[test]
fn zero_switch_bent_move_starts_in_the_turn_phase() {
    let program = OwnProgram::BentMove(BendProgram {
        root: Direction::East,
        turn: Direction::South,
        switch_offset: 0,
        end_offset: 60,
    });

    assert_eq!(
        own_intent(program, 0, None),
        MovementIntent::Direction(Direction::South)
    );
}

#[test]
fn early_predicted_rival_death_cannot_hide_a_later_bent_move_hazard() {
    let mut parts = observation(459).into_parts();
    let ObservedActor::Visible(rival) = &mut parts.actors[0] else {
        unreachable!()
    };
    rival.position = Position::center(CellId::new(10, 9));
    rival.live_bomb_count = 2;
    rival.bomb_capacity = 3;
    let rival_id = rival.id;
    let ObservedActor::Visible(own) = &mut parts.actors[1] else {
        unreachable!()
    };
    own.position = Position::center(CellId::new(3, 3));
    own.heading = Direction::South;
    parts
        .arena
        .blocks
        .extend([CellId::new(3, 4), CellId::new(4, 3)]);
    parts.bombs = BombKnowledge::Visible(vec![
        bomb(40, rival_id, CellId::new(10, 8), 1),
        bomb(41, rival_id, CellId::new(3, 1), 160),
    ]);
    let observed = rebuild(parts);
    let scene = TacticalScene::new(
        &observed,
        &confirmed_history(&observed),
        &mut WorkBudget::new(1_000),
    )
    .unwrap();
    let mut work = WorkBudget::new(65_536);
    let empty = build_scenario(&observed, &[], &mut work).unwrap();
    let result = rollout_branch(
        &observed,
        &scene,
        &empty,
        Tick(460),
        OwnProgram::BentMove(BendProgram {
            root: Direction::South,
            turn: Direction::East,
            switch_offset: 60,
            end_offset: 120,
        }),
        RivalProgram::Continue,
        Direction::North,
        MovementOrder::OwnFirst,
        true,
        None,
        &mut ScenarioCache::default(),
        &mut work,
        &mut Diagnostics::default(),
    )
    .unwrap();

    assert_eq!(result, None);
    assert!(work.spent() <= 65_536);
}

#[test]
fn bent_move_prefix_gate_requires_progress_in_every_fair_branch() {
    let start = Position::center(CellId::new(7, 7));
    let progressed = BranchResult {
        win: false,
        own_demolition: 0,
        own_upgrade: 0,
        own_bomb_cell: None,
        own_bomb_range: None,
        own_bomb_detonation: None,
        own_speed_changed_during_escape: false,
        own_committed_endpoint: Position {
            x: start.x + 1,
            ..start
        },
        own_endpoint: start,
        rival_endpoint: start,
    };
    let blocked = BranchResult {
        own_committed_endpoint: start,
        ..progressed
    };

    assert!(!all_bent_move_prefixes_progress(
        &[progressed, blocked],
        start
    ));
    assert!(all_bent_move_prefixes_progress(
        &[progressed, progressed],
        start
    ));
}

fn bomb(id: u32, owner: EntityId, cell: CellId, remaining_ticks: u16) -> ObservedBomb {
    ObservedBomb {
        id: EntityId(id),
        placed_at: Tick(300),
        cell,
        owner,
        range: 2,
        trigger: ObservedBombTrigger::Timed {
            remaining_ticks,
            paused: false,
        },
        blast: BlastKind::Standard,
        unknown: UnknownBombFacts::ALL,
    }
}
