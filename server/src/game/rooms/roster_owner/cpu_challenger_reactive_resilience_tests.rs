use grenadiers_core::{
    cpu::BombKnowledge,
    game::{CellId, EntityId, SeatId, Tick},
};

use super::super::{AcceptedHistory, ChallengerController, ControllerDecision, ControllerRefusal};
use super::{ReactiveController, test_support as support};

#[test]
fn unsafe_spawn_plant_advances_to_a_safe_frontier_and_sustains_activity() {
    for focal_seat in [SeatId::One, SeatId::Two] {
        let report = super::super::league::run(
            super::super::league::LeagueCase {
                label: "reactive-resilience-diagnostic",
                arena_seed: 11,
                simulation_seed: 101,
                focal_seed: 47,
                reference_seed: 31,
                focal: super::super::league::Focal::Search,
                focal_seat,
                reference: super::super::league::ReferenceProfile::AggressiveReactive,
            },
            480,
        )
        .unwrap();
        let reactive_seat = if focal_seat == SeatId::One {
            SeatId::Two
        } else {
            SeatId::One
        };
        let reactive = &report.sides[reactive_seat.index()];
        assert!(reactive.decisions >= 80, "{reactive:?}");
        assert!(reactive.movement_admitted >= 20, "{reactive:?}");
        assert!(reactive.bombs_admitted >= 2, "{reactive:?}");
        assert!(reactive.bombs_detonated >= 2, "{reactive:?}");
        assert!(reactive.alive_at_detonation >= 2, "{reactive:?}");
        assert!(reactive.refusals < reactive.decisions, "{reactive:?}");
    }
}

#[test]
fn transient_unavailable_view_reestablishes_from_later_supported_public_facts() {
    let accepted = AcceptedHistory::new(SeatId::One);
    let mut controller = ReactiveController::new(SeatId::One);
    let observed = |tick, remaining| {
        let mut parts = support::observation(tick).into_parts();
        support::rival_mut(&mut parts).live_bomb_count = 1;
        parts.bombs = BombKnowledge::Visible(vec![support::timed_bomb(
            42,
            2,
            CellId::new(2, 2),
            0,
            remaining,
            2,
        )]);
        support::rebuild(parts)
    };
    assert!(matches!(
        controller.decide(&observed(12, 100), &accepted),
        ControllerDecision::Proposal(_)
    ));
    controller.escape_goal = Some(super::reactive_plan::RetainedGoal::refuge(CellId::new(
        6, 5,
    )));
    controller.pending_plant = Some(super::reactive_plan::PendingPlant {
        execution_tick: Tick(13),
        cell: CellId::new(5, 5),
    });
    controller.origin_grace = Some((EntityId(91), CellId::new(5, 5)));
    let mut unavailable = support::observation(15).into_parts();
    unavailable.bombs = BombKnowledge::Unavailable;
    assert_eq!(
        controller.decide(&support::rebuild(unavailable), &accepted),
        ControllerDecision::Refusal(ControllerRefusal::UnsupportedScene)
    );
    assert!(matches!(
        controller.decide(&observed(18, 94), &accepted),
        ControllerDecision::Proposal(_)
    ));
    assert!(controller.escape_goal.is_none());
    assert!(controller.pending_plant.is_none());
    assert!(controller.origin_grace.is_none());
    assert_eq!(
        controller
            .memory
            .as_ref()
            .unwrap()
            .retained_samples(EntityId(42)),
        1
    );
    assert!(matches!(
        controller.decide(&observed(21, 91), &accepted),
        ControllerDecision::Proposal(_)
    ));
    assert_eq!(
        controller
            .memory
            .as_ref()
            .unwrap()
            .retained_samples(EntityId(42)),
        2
    );
}

#[test]
fn recovery_does_not_invent_grace_for_a_foreign_overlap() {
    let accepted = AcceptedHistory::new(SeatId::One);
    let mut controller = ReactiveController::new(SeatId::One);
    let _ = controller.decide(&support::observation(12), &accepted);
    let mut unavailable = support::observation(15).into_parts();
    unavailable.bombs = BombKnowledge::Unavailable;
    let _ = controller.decide(&support::rebuild(unavailable), &accepted);
    let mut overlap = support::observation(18).into_parts();
    support::rival_mut(&mut overlap).live_bomb_count = 1;
    overlap.bombs = BombKnowledge::Visible(vec![support::timed_bomb(
        43,
        2,
        CellId::new(5, 5),
        0,
        94,
        2,
    )]);
    assert_eq!(
        controller.decide(&support::rebuild(overlap), &accepted),
        ControllerDecision::Refusal(ControllerRefusal::UnsupportedScene)
    );
}

#[test]
fn wrong_recipient_first_view_does_not_bind_the_controller_key() {
    let accepted = AcceptedHistory::new(SeatId::One);
    let mut controller = ReactiveController::new(SeatId::One);
    let wrong = support::observation(12)
        .map_parts(|parts| parts.recipient = SeatId::Two)
        .unwrap();
    assert_eq!(
        controller.decide(&wrong, &accepted),
        ControllerDecision::Refusal(ControllerRefusal::UnsupportedScene)
    );
    assert!(matches!(
        controller.decide(&support::observation(15), &accepted),
        ControllerDecision::Proposal(_)
    ));
}
