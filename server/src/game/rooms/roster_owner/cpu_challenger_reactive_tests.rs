use grenadiers_core::{
    cpu::{BombKnowledge, ManualIntent, MovementIntent},
    game::{CellId, Direction, PickupKind, SeatId, Tick},
};

use super::super::{AcceptedHistory, ChallengerController, ControllerDecision, ControllerRefusal};
use super::ReactiveController;

#[path = "cpu_challenger_reactive_test_support.rs"]
mod support;

#[test]
fn identity_is_frozen_and_work_starts_empty() {
    let controller = ReactiveController::new(SeatId::One);
    assert_eq!(controller.identity(), "aggressive-reactive-v1");
    assert_eq!(controller.work_spent(), 0);
}

#[test]
fn same_tick_hazard_changes_the_escape_declaration() {
    let clear_basis = support::observation(9);
    let clear = support::observation(12);
    let danger_basis = with_danger_bomb(support::observation(9), 27);
    let danger = with_danger_bomb(support::observation(12), 24);

    let clear_action = decide_after(clear_basis, clear);
    let danger_action = decide_after(danger_basis, danger);
    assert_ne!(clear_action, danger_action);
    assert_ne!(danger_action.0, MovementIntent::Direction(Direction::East));
}

fn with_danger_bomb(
    observation: grenadiers_core::cpu::Observation,
    remaining: u16,
) -> grenadiers_core::cpu::Observation {
    let mut parts = observation.into_parts();
    parts.bombs = BombKnowledge::Visible(vec![support::timed_bomb(
        9,
        2,
        CellId::new(7, 5),
        0,
        remaining,
        4,
    )]);
    support::rival_mut(&mut parts).live_bomb_count = 1;
    support::rebuild(parts)
}

#[test]
fn rival_range_changes_direct_approach_into_lateral_pressure() {
    let short = support::observation(12);
    let mut parts = short.clone().into_parts();
    support::rival_mut(&mut parts).bomb_range = 5;
    let long = support::rebuild(parts);

    let short_action = decide_once(short);
    let long_action = decide_once(long);
    assert_eq!(short_action.0, MovementIntent::Direction(Direction::East));
    assert!(matches!(
        long_action.0,
        MovementIntent::Direction(Direction::North | Direction::South)
    ));
}

#[test]
fn useful_frontier_demolition_promotes_a_real_bomb_request() {
    let clear = support::observation(12);
    let mut parts = clear.clone().into_parts();
    parts.arena.blocks.push(CellId::new(6, 5));
    let frontier = support::rebuild(parts);

    assert_eq!(decide_once(clear).1, None);
    assert_eq!(decide_once(frontier).1, Some(ManualIntent::Bomb));
}

#[test]
fn rival_position_and_visible_upgrade_change_the_same_tick_action() {
    let clear = support::observation(12);
    let mut near_parts = clear.clone().into_parts();
    support::rival_mut(&mut near_parts).position =
        grenadiers_core::game::Position::center(CellId::new(7, 5));
    let near = support::rebuild(near_parts);
    let mut pickup_parts = clear.clone().into_parts();
    pickup_parts.pickups.push(support::basic_pickup(
        CellId::new(5, 4),
        PickupKind::MovementSpeed,
    ));
    let pickup = support::rebuild(pickup_parts);

    assert_eq!(decide_once(near).1, Some(ManualIntent::Bomb));
    assert_eq!(
        decide_once(pickup).0,
        MovementIntent::Direction(Direction::North)
    );
}

#[test]
fn public_placement_confirmation_retains_escape_but_failed_placement_replans() {
    for (accepted_bomb, visible_bomb, expected_manual) in
        [(true, true, None), (false, false, Some(ManualIntent::Bomb))]
    {
        let mut controller = ReactiveController::new(SeatId::One);
        let mut accepted = AcceptedHistory::new(SeatId::One);
        let planted = demolition_observation(12);
        let first = proposal(controller.decide(&planted, &accepted));
        assert_eq!(first.intent.manual, Some(ManualIntent::Bomb));
        accepted.record_admission(Tick(13), Some(first.intent.movement), accepted_bomb);

        let mut parts = demolition_observation(15).into_parts();
        if visible_bomb {
            support::own_mut(&mut parts).live_bomb_count = 1;
            parts.bombs = BombKnowledge::Visible(vec![support::timed_bomb(
                30,
                1,
                CellId::new(5, 5),
                13,
                178,
                2,
            )]);
        }
        let next = proposal(controller.decide(&support::rebuild(parts), &accepted));
        assert_eq!(next.intent.manual, expected_manual);
        if visible_bomb {
            assert_ne!(next.intent.movement, MovementIntent::Stop);
        }
    }
}

#[test]
fn spare_capacity_can_pressure_plant_while_an_older_own_bomb_is_visible() {
    let mut parts = demolition_observation(12).into_parts();
    let own = support::own_mut(&mut parts);
    own.bomb_capacity = 2;
    own.live_bomb_count = 1;
    parts.bombs = BombKnowledge::Visible(vec![support::timed_bomb(
        29,
        1,
        CellId::new(2, 2),
        0,
        80,
        2,
    )]);
    assert_eq!(
        decide_once(support::rebuild(parts)).1,
        Some(ManualIntent::Bomb)
    );
}

#[test]
fn retained_escape_replans_to_a_horizon_safe_refuge_when_its_goal_turns_lethal() {
    let mut parts = support::observation(12).into_parts();
    support::rival_mut(&mut parts).live_bomb_count = 1;
    parts.bombs = BombKnowledge::Visible(vec![support::timed_bomb(
        41,
        2,
        CellId::new(6, 7),
        0,
        70,
        2,
    )]);
    let mut controller = ReactiveController::new(SeatId::One);
    controller.escape_goal = Some(CellId::new(6, 5));
    let accepted = AcceptedHistory::new(SeatId::One);

    let next = proposal(controller.decide(&support::rebuild(parts), &accepted));
    assert_eq!(next.intent.movement, MovementIntent::Stop);
    assert_eq!(next.intent.manual, None);
}

#[test]
fn earliest_arrival_relaxes_a_slower_direction_first_discovery() {
    let mut parts = support::observation(12).into_parts();
    support::own_mut(&mut parts).position.x += 400;
    support::rival_mut(&mut parts).position =
        grenadiers_core::game::Position::center(CellId::new(6, 4));

    assert_eq!(
        decide_once(support::rebuild(parts)).0,
        MovementIntent::Direction(Direction::East)
    );
}

#[test]
fn failed_hypothetical_escape_does_not_start_a_second_route_search() {
    let mut parts = support::observation(12).into_parts();
    parts.arena.blocks.extend([
        CellId::new(5, 4),
        CellId::new(6, 5),
        CellId::new(5, 6),
        CellId::new(4, 5),
    ]);
    let observation = support::rebuild(parts);
    let accepted = AcceptedHistory::new(SeatId::One);
    let mut controller = ReactiveController::new(SeatId::One);
    assert_eq!(
        controller.decide_with_limits(&observation, &accepted, 8_192, 828),
        ControllerDecision::Refusal(ControllerRefusal::Strategic)
    );
    assert_eq!(controller.work_spent(), 835);
    assert_eq!(
        ReactiveController::new(SeatId::One).decide_with_limits(
            &observation,
            &accepted,
            8_192,
            827
        ),
        ControllerDecision::Refusal(ControllerRefusal::WorkExhausted)
    );
}

#[test]
fn stale_wrong_world_wrong_seat_and_cadence_gaps_fail_closed() {
    let mut controller = ReactiveController::new(SeatId::One);
    let accepted = AcceptedHistory::new(SeatId::One);
    let basis = support::observation(12);
    assert!(matches!(
        controller.decide(&basis, &accepted),
        ControllerDecision::Proposal(_)
    ));

    for rejected in [
        basis.clone(),
        basis.clone().map_parts(|parts| parts.tick.0 += 6).unwrap(),
        basis
            .clone()
            .map_parts(|parts| parts.world.physical_round += 1)
            .unwrap(),
    ] {
        assert_eq!(
            controller.decide(&rejected, &accepted),
            ControllerDecision::Refusal(ControllerRefusal::UnsupportedScene)
        );
    }
    let wrong = AcceptedHistory::new(SeatId::Two);
    assert_eq!(
        ReactiveController::new(SeatId::One).decide(&basis, &wrong),
        ControllerDecision::Refusal(ControllerRefusal::UnsupportedScene)
    );
}

#[test]
fn unpaid_ingestion_and_planning_return_work_exhaustion() {
    let observed = support::observation(12);
    let accepted = AcceptedHistory::new(SeatId::One);
    assert_eq!(
        ReactiveController::new(SeatId::One).decide_with_limits(&observed, &accepted, 0, 65_536),
        ControllerDecision::Refusal(ControllerRefusal::WorkExhausted)
    );
    assert_eq!(
        ReactiveController::new(SeatId::One).decide_with_limits(&observed, &accepted, 8_192, 0),
        ControllerDecision::Refusal(ControllerRefusal::WorkExhausted)
    );
}

fn demolition_observation(tick: u64) -> grenadiers_core::cpu::Observation {
    let mut parts = support::observation(tick).into_parts();
    parts.arena.blocks.push(CellId::new(6, 5));
    support::rebuild(parts)
}

fn proposal(decision: ControllerDecision) -> super::super::ControllerProposal {
    let ControllerDecision::Proposal(proposal) = decision else {
        panic!("authored lifecycle step is supported: {decision:?}")
    };
    proposal
}

fn decide_once(
    observation: grenadiers_core::cpu::Observation,
) -> (MovementIntent, Option<ManualIntent>) {
    let accepted = AcceptedHistory::new(SeatId::One);
    let decision = ReactiveController::new(SeatId::One).decide(&observation, &accepted);
    let ControllerDecision::Proposal(proposal) = decision else {
        panic!("authored ordinary scene is supported: {decision:?}")
    };
    (proposal.intent.movement, proposal.intent.manual)
}

fn decide_after(
    basis: grenadiers_core::cpu::Observation,
    observation: grenadiers_core::cpu::Observation,
) -> (MovementIntent, Option<ManualIntent>) {
    let accepted = AcceptedHistory::new(SeatId::One);
    let mut controller = ReactiveController::new(SeatId::One);
    let _ = controller.decide(&basis, &accepted);
    let decision = controller.decide(&observation, &accepted);
    let ControllerDecision::Proposal(proposal) = decision else {
        panic!("authored stationary hazard is supported: {decision:?}")
    };
    (proposal.intent.movement, proposal.intent.manual)
}
