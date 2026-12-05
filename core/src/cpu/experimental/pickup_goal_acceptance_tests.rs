use std::collections::BTreeSet;

use crate::cpu::{ManualIntent, MovementIntent, ObservedPickup, WorkBudget};
use crate::game::{
    ActorInit, Arena, CellId, Direction, EntityId, PickupKind, Position, SeatId, SpeedLevel, State,
    Tick, World,
};

use super::foreign_escape_tests::{apply_three, observe, stopped_history};
use super::navigation::{StrategicGoal, TerrainCache};
use super::rollout::BranchResult;
use super::scoring::score;
use super::{Objective, OwnAdmission, TacticalScene, decide};

const OWN: SeatId = SeatId::Two;
const RIVAL: SeatId = SeatId::One;
const PICKUP: CellId = CellId::new(6, 7);

#[test]
fn useful_visible_upgrade_is_collected_while_the_rival_remains_reachable() {
    let mut state = fixture();
    state.insert_test_pickup(PICKUP, PickupKind::BombCapacity);
    let start = state.actor(OWN).unwrap().position();
    let mut observed = observe(&state, OWN);
    let mut history = stopped_history(&observed);
    let mut decisions = 0;

    while state.world().exposed_pickups().contains_key(&PICKUP) && decisions < 8 {
        let execution_tick = Tick(state.tick().0 + 1);
        let decision = decide(
            &observed,
            &history,
            execution_tick,
            &mut WorkBudget::new(65_536),
        );
        assert_eq!(decision.diagnostics.objective, Objective::Pickup);
        assert_eq!(decision.diagnostics.objective_target, Some(PICKUP));
        assert!(
            decision.diagnostics.rival_reachable,
            "pickup priority must not hide geometric rival reachability"
        );
        assert!(decision.diagnostics.completed_candidates > 0);

        let proposal = decision
            .proposal
            .expect("the useful adjacent upgrade has a completed approach");
        assert_eq!(proposal.hold_ticks, 3);
        assert_eq!(
            proposal.intent.movement,
            MovementIntent::Direction(Direction::West)
        );
        history.remember_decision(&decision);
        apply_three(
            &mut state,
            OWN,
            RIVAL,
            proposal.intent.movement,
            proposal.intent.manual == Some(ManualIntent::Bomb),
        );
        let bomb_accepted = state
            .world()
            .bombs()
            .values()
            .any(|bomb| bomb.owner() == EntityId(2) && bomb.placed_at() == execution_tick);
        history
            .admitted(OwnAdmission {
                key: history.key(),
                execution_tick,
                movement: Some(proposal.intent.movement),
                bomb_accepted,
            })
            .unwrap();
        observed = observe(&state, OWN);
        history
            .observe(&observed, &mut WorkBudget::new(1_000))
            .unwrap();
        decisions += 1;
    }

    assert!(
        !state.world().exposed_pickups().contains_key(&PICKUP),
        "the accepted held-three decisions must physically collect the upgrade"
    );
    let own = state.actor(OWN).unwrap();
    assert!(own.position().x < start.x, "the CPU must approach the drop");
    assert_eq!(own.bomb_capacity(), 2, "collection must yield real utility");
    assert!(decisions < 8);
}

#[test]
fn capped_basic_upgrades_do_not_displace_a_reachable_rival_goal() {
    for (kind, collections) in [
        (PickupKind::BombCapacity, 7),
        (PickupKind::BlastRange, 6),
        (PickupKind::MovementSpeed, 4),
    ] {
        let mut state = fixture();
        for _ in 0..collections {
            state.insert_test_pickup(CellId::new(7, 7), kind);
            state.step(&[]).unwrap();
        }
        let own = state.actor(OWN).unwrap();
        assert_eq!(
            own.bomb_capacity(),
            if kind == PickupKind::BombCapacity {
                8
            } else {
                1
            }
        );
        assert_eq!(
            own.bomb_range(),
            if kind == PickupKind::BlastRange { 8 } else { 2 }
        );
        assert_eq!(
            own.speed(),
            if kind == PickupKind::MovementSpeed {
                SpeedLevel::Four
            } else {
                SpeedLevel::Base
            }
        );

        state.insert_test_pickup(PICKUP, kind);
        let observed = observe(&state, OWN);
        let decision = decide(
            &observed,
            &stopped_history(&observed),
            Tick(state.tick().0 + 1),
            &mut WorkBudget::new(65_536),
        );
        assert_eq!(decision.diagnostics.objective, Objective::Rival, "{kind:?}");
        assert_eq!(decision.diagnostics.objective_target, None, "{kind:?}");
        assert!(decision.diagnostics.rival_reachable, "{kind:?}");
        assert!(decision.proposal.is_ok(), "{kind:?}");
    }
}

#[test]
fn completed_all_win_candidate_still_outranks_upgrade_collection() {
    let mut parts = super::tests::observation(12).into_parts();
    parts.pickups.push(ObservedPickup {
        cell: PICKUP,
        kind: PickupKind::BombCapacity,
    });
    let observed = super::tests::rebuild(parts);
    let scene = TacticalScene::new(
        &observed,
        &super::tests::confirmed_history(&observed),
        &mut WorkBudget::new(1_000),
    )
    .unwrap();
    let goal = StrategicGoal::select(&observed, &scene, &mut WorkBudget::new(2_000)).unwrap();
    assert_eq!(goal.objective, Objective::Pickup);
    assert_eq!(goal.target, Some(Position::center(PICKUP)));
    assert!(goal.rival_reachable);

    let start = scene.own.position;
    let rival = scene.rival.position;
    let safe_win = branch(true, 0, start, start, rival);
    let collecting_win = branch(
        true,
        1,
        Position::center(PICKUP),
        Position::center(PICKUP),
        rival,
    );
    let collecting_loss = BranchResult {
        win: false,
        ..collecting_win
    };
    let winning_score = score(
        &[safe_win, safe_win],
        &observed,
        goal,
        &mut TerrainCache::default(),
        &mut WorkBudget::new(10_000),
    )
    .unwrap();
    let collecting_score = score(
        &[collecting_win, collecting_loss],
        &observed,
        goal,
        &mut TerrainCache::default(),
        &mut WorkBudget::new(10_000),
    )
    .unwrap();

    assert!(
        winning_score > collecting_score,
        "a useful upgrade cannot displace a completed all-hypotheses win"
    );
}

fn fixture() -> State {
    let template = super::tests::observation(30);
    let terrain = template.parts().arena.terrain.clone().try_into().unwrap();
    let arena = Arena::new(
        terrain,
        BTreeSet::new(),
        [CellId::new(1, 1), CellId::new(13, 11)],
    )
    .unwrap();
    State::new_at_tick(
        super::model_differential_tests::rules(&template),
        World::new(arena),
        [
            actor(1, RIVAL, CellId::new(11, 7), Direction::West),
            actor(2, OWN, CellId::new(7, 7), Direction::West),
        ],
        Tick(30),
    )
    .unwrap()
}

fn actor(id: u32, seat: SeatId, cell: CellId, heading: Direction) -> ActorInit {
    ActorInit {
        id: EntityId(id),
        seat,
        position: Position::center(cell),
        heading,
        speed: SpeedLevel::Base,
    }
}

fn branch(
    win: bool,
    own_upgrade: u16,
    own_committed_endpoint: Position,
    own_endpoint: Position,
    rival_endpoint: Position,
) -> BranchResult {
    BranchResult {
        win,
        own_demolition: 0,
        own_upgrade,
        own_bomb_cell: None,
        own_bomb_range: None,
        own_bomb_detonation: None,
        own_speed_changed_during_escape: false,
        own_committed_endpoint,
        own_endpoint,
        rival_endpoint,
    }
}
