use std::collections::BTreeSet;

use crate::cpu::forecast::scenario::{PhaseTimeline, ScenarioFlame};
use crate::cpu::{
    BombKnowledge, ObservedActor, ObservedBomb, ObservedBombTrigger, ObservedPickup,
    UnknownBombFacts, WorkBudget,
};
use crate::game::arena::{ARENA_CELL_COUNT, ARENA_HEIGHT, ARENA_WIDTH};
use crate::game::{
    ActorInit, Arena, BlastKind, CellId, Direction, EntityId, InputAction, MovementTrace,
    PickupKind, Position, RulesConfig, SeatId, SeatInput, SpeedLevel, State, Terrain, Tick, World,
};

use super::Diagnostics;
use super::damage::{resolve_existing_flame_damage, resolve_newborn_flame_damage};
use super::duel::DuelMotion;
use super::pair::MovementOrder;
use super::placement::resolve_placements;
use super::program::{BendProgram, OwnProgram, RivalProgram, retreat_direction};
use super::rollout::rollout_branch;
use super::scenario_build::{ScenarioCache, build_scenario};
use super::scene::TacticalScene;
use super::tests::{confirmed_history, observation, rebuild};

fn make_scene(observed: &crate::cpu::Observation) -> TacticalScene {
    TacticalScene::new(
        observed,
        &confirmed_history(observed),
        &mut WorkBudget::new(1_000),
    )
    .unwrap()
}

fn placements(
    observed: &crate::cpu::Observation,
    scene: &TacticalScene,
    duel: &DuelMotion,
    own: OwnProgram,
    rival: RivalProgram,
) -> super::placement::PlacementResult {
    resolve_placements(
        observed,
        scene,
        duel,
        own,
        rival,
        true,
        duel.own_range,
        duel.rival_range,
        Tick(13),
        &mut WorkBudget::new(1_000),
    )
    .unwrap()
}

#[test]
fn old_flames_hit_swept_traces_new_flames_hit_only_endpoints_and_expired_flames_do_not_hit() {
    let start = Position::center(CellId::new(4, 4));
    let end = Position::center(CellId::new(5, 4));
    let safe = Position::center(CellId::new(9, 9));
    let mut moving = MovementTrace::new(start);
    moving.push(crate::game::MovementSegment::new(start, end));
    let stationary = MovementTrace::new(safe);
    let timeline = PhaseTimeline::for_test(&[
        ScenarioFlame {
            cell: CellId::new(4, 4),
            birth: Tick(12),
            expiry: Some(Tick(14)),
        },
        ScenarioFlame {
            cell: CellId::new(5, 4),
            birth: Tick(13),
            expiry: Some(Tick(43)),
        },
        ScenarioFlame {
            cell: CellId::new(9, 9),
            birth: Tick(12),
            expiry: Some(Tick(13)),
        },
    ]);
    let existing = resolve_existing_flame_damage(
        &timeline,
        Tick(13),
        &moving,
        &stationary,
        &mut WorkBudget::new(1_000),
    )
    .unwrap();
    let newborn =
        resolve_newborn_flame_damage(&timeline, Tick(13), end, safe, &mut WorkBudget::new(1_000))
            .unwrap();
    assert!(existing.own);
    assert!(!existing.rival);
    assert!(newborn.own);
    assert!(!newborn.rival);
}

#[test]
fn counter_failure_for_dead_full_or_occupied_rival_is_no_placement_not_an_error() {
    for case in 0..3 {
        let mut parts = observation(12).into_parts();
        if case == 1 {
            let ObservedActor::Visible(rival) = &mut parts.actors[0] else {
                unreachable!()
            };
            rival.live_bomb_count = rival.bomb_capacity;
        }
        if case == 2 {
            parts.bombs = BombKnowledge::Visible(vec![ObservedBomb {
                id: EntityId(40),
                placed_at: Tick(1),
                cell: CellId::new(1, 1),
                owner: EntityId(1),
                range: 2,
                trigger: ObservedBombTrigger::Timed {
                    remaining_ticks: 100,
                    paused: false,
                },
                blast: BlastKind::Standard,
                unknown: UnknownBombFacts::ALL,
            }]);
        }
        let observed = rebuild(parts);
        let scene = if case == 2 {
            make_scene(&observation(12))
        } else {
            make_scene(&observed)
        };
        let mut duel = DuelMotion::new(&scene, 0);
        if case == 0 {
            duel.rival_alive = false;
        }
        let result = placements(
            &observed,
            &scene,
            &duel,
            OwnProgram::Move(Direction::North),
            RivalProgram::Counter,
        );
        assert!(result.placements.is_empty(), "case {case}");
    }
}

#[test]
fn e0_pickups_cannot_enable_or_enlarge_a_placement() {
    let mut parts = observation(12).into_parts();
    let own_cell = CellId::new(7, 7);
    let ObservedActor::Visible(own) = &mut parts.actors[1] else {
        unreachable!()
    };
    own.live_bomb_count = own.bomb_capacity;
    parts.pickups.push(ObservedPickup {
        cell: own_cell,
        kind: PickupKind::BombCapacity,
    });
    let observed = rebuild(parts);
    let scene = make_scene(&observed);
    let duel = DuelMotion::new(&scene, 0);
    let result = placements(
        &observed,
        &scene,
        &duel,
        OwnProgram::Plant(Direction::West),
        RivalProgram::Continue,
    );
    assert!(!result.own_placed);
    assert!(result.placements.is_empty());
    let mut parts = observation(12).into_parts();
    parts.pickups.push(ObservedPickup {
        cell: own_cell,
        kind: PickupKind::BlastRange,
    });
    let observed = rebuild(parts);
    let scene = make_scene(&observed);
    let duel = DuelMotion::new(&scene, 0);
    let result = placements(
        &observed,
        &scene,
        &duel,
        OwnProgram::Plant(Direction::West),
        RivalProgram::Continue,
    );
    assert_eq!(result.placements[0].range, scene.own.bomb_range);
}

#[test]
fn two_eligible_same_cell_requests_veto_both_like_the_real_state() {
    let shared = Position::center(CellId::new(5, 5));
    let observed = observation(12);
    let scene = make_scene(&observed);
    let mut duel = DuelMotion::new(&scene, 0);
    duel.own.position = shared;
    duel.rival.position = shared;
    let result = placements(
        &observed,
        &scene,
        &duel,
        OwnProgram::Plant(Direction::West),
        RivalProgram::Counter,
    );
    assert!(!result.own_placed);
    assert!(result.placements.is_empty());

    let mut terrain = [Terrain::Floor; ARENA_CELL_COUNT];
    for row in 0..ARENA_HEIGHT {
        for column in 0..ARENA_WIDTH {
            if column == 0 || row == 0 || column == ARENA_WIDTH - 1 || row == ARENA_HEIGHT - 1 {
                terrain[usize::from(row) * usize::from(ARENA_WIDTH) + usize::from(column)] =
                    Terrain::Wall;
            }
        }
    }
    let arena = Arena::new(
        terrain,
        BTreeSet::new(),
        [CellId::new(1, 1), CellId::new(13, 11)],
    )
    .unwrap();
    let actor = |id, seat| ActorInit {
        id: EntityId(id),
        seat,
        position: shared,
        heading: Direction::West,
        speed: SpeedLevel::Base,
    };
    let mut real = State::new(
        RulesConfig::classic_v1(),
        World::new(arena),
        [actor(1, SeatId::One), actor(2, SeatId::Two)],
    )
    .unwrap();
    real.step(&[
        SeatInput {
            seat: SeatId::One,
            action: InputAction::PlaceBomb,
        },
        SeatInput {
            seat: SeatId::Two,
            action: InputAction::PlaceBomb,
        },
    ])
    .unwrap();
    assert!(real.world().bombs().is_empty());
}

#[test]
fn rival_motion_order_is_preserved_when_counter_placement_fails() {
    let mut parts = observation(12).into_parts();
    let ObservedActor::Visible(rival) = &mut parts.actors[0] else {
        unreachable!()
    };
    rival.live_bomb_count = rival.bomb_capacity;
    let observed = rebuild(parts);
    let scene = make_scene(&observed);
    for order in [MovementOrder::OwnFirst, MovementOrder::RivalFirst] {
        let mut duel = DuelMotion::new(&scene, 59);
        let before = duel.rival.position;
        let forecast = super::model_differential_tests::base_forecast(&observed);
        let traces = duel
            .advance(
                &observed,
                &forecast,
                &scene,
                crate::cpu::MovementIntent::Stop,
                crate::cpu::MovementIntent::Direction(Direction::East),
                order,
                Tick(13),
                &mut WorkBudget::new(2_000),
            )
            .unwrap();
        duel.damage_existing(
            &PhaseTimeline::for_test(&[]),
            Tick(13),
            &traces,
            &mut WorkBudget::new(100),
        )
        .unwrap();
        let result = placements(
            &observed,
            &scene,
            &duel,
            OwnProgram::Move(Direction::North),
            RivalProgram::Counter,
        );
        assert!(result.placements.is_empty());
        assert!(duel.rival.position.x > before.x);
    }
}

#[test]
fn occupied_rollout_finishes_a_useful_plant_with_all_four_fair_branches_under_budget() {
    let mut parts = observation(12).into_parts();
    let ObservedActor::Visible(rival) = &mut parts.actors[0] else {
        unreachable!()
    };
    rival.bomb_capacity = 2;
    rival.live_bomb_count = 1;
    parts.bombs = BombKnowledge::Visible(vec![ObservedBomb {
        id: EntityId(40),
        placed_at: Tick(1),
        cell: CellId::new(2, 2),
        owner: rival.id,
        range: 2,
        trigger: ObservedBombTrigger::Timed {
            remaining_ticks: 169,
            paused: false,
        },
        blast: BlastKind::Standard,
        unknown: UnknownBombFacts::ALL,
    }]);
    parts.arena.blocks.push(CellId::new(8, 7));
    let observed = rebuild(parts);
    let scene = make_scene(&observed);
    let mut work = WorkBudget::new(65_536);
    let empty = build_scenario(&observed, &[], &mut work).unwrap();
    let retreat = retreat_direction(
        &observed,
        scene.own.position,
        scene.rival.position,
        &mut work,
    )
    .unwrap();
    let mut cache = ScenarioCache::default();
    let mut diagnostics = Diagnostics::default();
    let mut branches = Vec::new();
    for rival in [RivalProgram::Continue, RivalProgram::Counter] {
        for order in [MovementOrder::OwnFirst, MovementOrder::RivalFirst] {
            branches.push(
                rollout_branch(
                    &observed,
                    &scene,
                    &empty,
                    Tick(13),
                    OwnProgram::Plant(Direction::North),
                    rival,
                    retreat,
                    order,
                    true,
                    None,
                    &mut cache,
                    &mut work,
                    &mut diagnostics,
                )
                .unwrap()
                .unwrap(),
            );
        }
    }
    assert_eq!(branches.len(), 4);
    assert!(branches.iter().all(|branch| branch.own_demolition > 0));
    assert!(work.spent() <= 65_536, "spent {}", work.spent());
}

#[test]
fn bent_root_rejects_an_own_bomb_chained_before_its_canonical_deadline() {
    let mut parts = observation(12).into_parts();
    let ObservedActor::Visible(rival) = &mut parts.actors[0] else {
        unreachable!()
    };
    rival.live_bomb_count = 1;
    parts.bombs = BombKnowledge::Visible(vec![ObservedBomb {
        id: EntityId(40),
        placed_at: Tick(1),
        cell: CellId::new(5, 7),
        owner: rival.id,
        range: 2,
        trigger: ObservedBombTrigger::Timed {
            remaining_ticks: 20,
            paused: false,
        },
        blast: BlastKind::Standard,
        unknown: UnknownBombFacts::ALL,
    }]);
    let observed = rebuild(parts);
    let scene = make_scene(&observed);
    let mut work = WorkBudget::new(65_536);
    let empty = build_scenario(&observed, &[], &mut work).unwrap();
    let result = rollout_branch(
        &observed,
        &scene,
        &empty,
        Tick(13),
        OwnProgram::BentPlant(BendProgram {
            root: Direction::North,
            turn: Direction::East,
            switch_offset: 21,
            end_offset: 60,
        }),
        RivalProgram::Continue,
        Direction::South,
        MovementOrder::OwnFirst,
        true,
        None,
        &mut ScenarioCache::default(),
        &mut work,
        &mut Diagnostics::default(),
    )
    .unwrap();
    assert_eq!(result, None);
}
