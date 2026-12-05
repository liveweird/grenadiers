use std::{cell::Cell, time::Instant};

use grenadiers_core::{
    cpu::{Intent, ManualIntent, MovementIntent},
    game::{Direction, SeatId, Tick},
};

use super::super::super::{ControllerDecision, ControllerProposal, ControllerRefusal};
use super::super::{PhaseControlCost, SideMetrics, input_tests::driver};
use super::HumanActionBoundary;
use crate::game::rooms::{roster_owner::driver::Driver, roster_runtime::RosterAction};

thread_local! {
    static CLOCK_ORIGIN: Instant = Instant::now();
    static CLOCK_TICK: Cell<u64> = const { Cell::new(0) };
}

fn step_clock() -> Instant {
    CLOCK_ORIGIN.with(|origin| {
        CLOCK_TICK.with(|tick| {
            let current = tick.get();
            tick.set(current + 10);
            *origin + std::time::Duration::from_nanos(current)
        })
    })
}

fn panic_clock() -> Instant {
    panic!("disabled control cost must not read the clock")
}

fn reset_clock() {
    CLOCK_TICK.with(|tick| tick.set(0));
}

fn running_basis(driver: &mut Driver) -> (u64, Tick) {
    let notice = driver.runtime.settle_boundary([None; 4]).unwrap();
    if let Some(notice) = notice {
        driver.publish(notice);
    }
    let state = driver.runtime.state_for_test().unwrap();
    (state.running_updates(), state.tick())
}

fn proposal(
    movement: MovementIntent,
    manual: Option<ManualIntent>,
    hold: u8,
) -> ControllerDecision {
    let intent = match movement {
        MovementIntent::Stop => Intent::STOP,
        MovementIntent::Direction(direction) => Intent::moving(direction),
    };
    ControllerDecision::Proposal(ControllerProposal {
        intent: manual.map_or(intent, |manual| intent.with_manual(manual)),
        hold_updates: hold,
    })
}

fn assert_balanced(cost: PhaseControlCost) {
    assert_eq!(
        cost.gross_nanos,
        cost.elapsed_nanos + cost.native_boundary_excluded_nanos + cost.diagnostic_excluded_nanos
    );
}

#[test]
fn accepted_and_rejected_manual_actions_share_the_movement_scope() {
    reset_clock();
    let mut driver = driver();
    driver.enable_wait_witnesses_for_experiment();
    let (sampled, tick) = running_basis(&mut driver);
    let epoch = driver.runtime.lifecycle().round_attempt();
    for _ in 0..5 {
        driver
            .runtime
            .action(SeatId::One, epoch, RosterAction::Movement(None))
            .unwrap();
    }
    let mut boundary = HumanActionBoundary::new(SeatId::One);
    boundary.set_control_clock_for_test(step_clock);
    let mut metrics = SideMetrics::default();
    let mut cost = PhaseControlCost::default();
    let decision = proposal(
        MovementIntent::Direction(Direction::East),
        Some(ManualIntent::Bomb),
        1,
    );

    let first = boundary
        .apply(
            &mut driver,
            decision,
            sampled,
            tick,
            &mut metrics,
            Some(&mut cost),
        )
        .unwrap();
    let second = boundary
        .apply(
            &mut driver,
            decision,
            sampled,
            tick,
            &mut metrics,
            Some(&mut cost),
        )
        .unwrap();

    assert!(first.movement_accepted && first.bomb_accepted);
    assert!(second.movement_accepted && !second.bomb_accepted);
    assert_eq!(boundary.history().admissions().len(), 2);
    assert_eq!(metrics.rejected_actions, 1);
    assert_eq!((cost.calls, cost.errors), (2, 0));
    assert_eq!((cost.action_calls, cost.witness_calls), (4, 2));
    assert_eq!(cost.publication_calls, 0);
    assert_balanced(cost);
}

#[test]
fn rejected_movement_is_native_but_has_no_witness_or_admission() {
    reset_clock();
    let mut driver = driver();
    let (sampled, tick) = running_basis(&mut driver);
    let mut boundary = HumanActionBoundary::new(SeatId::Three);
    boundary.set_control_clock_for_test(step_clock);
    let mut metrics = SideMetrics::default();
    let mut cost = PhaseControlCost::default();
    let result = boundary
        .apply(
            &mut driver,
            proposal(MovementIntent::Direction(Direction::West), None, 1),
            sampled,
            tick,
            &mut metrics,
            Some(&mut cost),
        )
        .unwrap();

    assert!(!result.movement_accepted);
    assert!(boundary.history().admissions().is_empty());
    assert_eq!(boundary.history().ordinary_input_rejections(), 1);
    assert_eq!(metrics.rejected_actions, 1);
    assert_eq!((cost.calls, cost.errors, cost.action_calls), (1, 0, 1));
    assert_eq!((cost.publication_calls, cost.witness_calls), (0, 0));
    assert_balanced(cost);
}

#[test]
fn fallback_and_due_lease_stops_record_real_history_and_boundary_calls() {
    reset_clock();
    let mut driver = driver();
    driver.enable_wait_witnesses_for_experiment();
    let (sampled, tick) = running_basis(&mut driver);
    let mut fallback = HumanActionBoundary::new(SeatId::Two);
    fallback.set_control_clock_for_test(step_clock);
    let mut fallback_metrics = SideMetrics::default();
    let mut fallback_cost = PhaseControlCost::default();
    let accepted = fallback
        .apply(
            &mut driver,
            ControllerDecision::Refusal(ControllerRefusal::WorkExhausted),
            sampled,
            tick,
            &mut fallback_metrics,
            Some(&mut fallback_cost),
        )
        .unwrap();

    let mut lease = HumanActionBoundary::new(SeatId::One);
    lease.set_control_clock_for_test(step_clock);
    let mut lease_metrics = SideMetrics::default();
    lease
        .apply(
            &mut driver,
            proposal(MovementIntent::Direction(Direction::North), None, 2),
            sampled,
            tick,
            &mut lease_metrics,
            None,
        )
        .unwrap();
    let mut not_due = PhaseControlCost::default();
    lease
        .service_lease(
            &mut driver,
            sampled + 1,
            tick,
            &mut lease_metrics,
            Some(&mut not_due),
        )
        .unwrap();
    let mut due = PhaseControlCost::default();
    lease
        .service_lease(
            &mut driver,
            sampled + 2,
            tick,
            &mut lease_metrics,
            Some(&mut due),
        )
        .unwrap();

    assert!(accepted.movement_accepted);
    assert_eq!(fallback_metrics.fallback_stops, 1);
    assert_eq!(
        fallback.history().admissions()[0].movement,
        Some(MovementIntent::Stop)
    );
    assert_eq!(
        (fallback_cost.action_calls, fallback_cost.witness_calls),
        (1, 1)
    );
    assert_eq!(
        (not_due.calls, not_due.action_calls, not_due.witness_calls),
        (1, 0, 0)
    );
    assert_eq!(not_due.errors, 0);
    assert_eq!(not_due.native_boundary_excluded_nanos, 0);
    assert_eq!(not_due.publication_calls, 0);
    assert_eq!((due.calls, due.action_calls, due.witness_calls), (1, 1, 1));
    assert_eq!(lease_metrics.lease_stops, 1);
    assert_eq!(lease.history().admissions().len(), 2);
    assert_eq!(
        lease.history().admissions()[1].movement,
        Some(MovementIntent::Stop)
    );
    assert_balanced(fallback_cost);
    assert_balanced(not_due);
    assert_balanced(due);
}

#[test]
fn local_validation_errors_close_the_scope_before_returning() {
    reset_clock();
    let mut driver = driver();
    let (sampled, tick) = running_basis(&mut driver);
    let mut boundary = HumanActionBoundary::new(SeatId::One);
    boundary.set_control_clock_for_test(step_clock);
    let mut metrics = SideMetrics::default();

    let mut invalid_hold = PhaseControlCost::default();
    let invalid_result = boundary.apply(
        &mut driver,
        proposal(MovementIntent::Stop, None, 0),
        sampled,
        tick,
        &mut metrics,
        Some(&mut invalid_hold),
    );
    let mut tick_overflow = PhaseControlCost::default();
    let tick_result = boundary.apply(
        &mut driver,
        proposal(MovementIntent::Stop, None, 1),
        sampled,
        Tick(u64::MAX),
        &mut metrics,
        Some(&mut tick_overflow),
    );

    assert_eq!(
        invalid_result.unwrap_err(),
        "search returned invalid league hold"
    );
    assert_eq!(
        tick_result.unwrap_err(),
        "league observation clock overflow"
    );
    assert_eq!(
        (
            invalid_hold.calls,
            invalid_hold.errors,
            invalid_hold.action_calls
        ),
        (1, 1, 0)
    );
    assert_eq!(
        (
            tick_overflow.calls,
            tick_overflow.errors,
            tick_overflow.action_calls
        ),
        (1, 1, 0)
    );
    assert_balanced(invalid_hold);
    assert_balanced(tick_overflow);
}

#[test]
fn manual_id_overflow_preserves_prior_movement_side_effects_and_closes_scope() {
    reset_clock();
    let mut driver = driver();
    driver.enable_wait_witnesses_for_experiment();
    let (sampled, tick) = running_basis(&mut driver);
    let mut boundary = HumanActionBoundary::new(SeatId::One);
    boundary.manual_id = u32::MAX;
    boundary.set_control_clock_for_test(step_clock);
    let mut metrics = SideMetrics::default();
    let mut cost = PhaseControlCost::default();
    let result = boundary.apply(
        &mut driver,
        proposal(
            MovementIntent::Direction(Direction::South),
            Some(ManualIntent::Bomb),
            1,
        ),
        sampled,
        tick,
        &mut metrics,
        Some(&mut cost),
    );

    assert_eq!(result.unwrap_err(), "league search manual id overflow");
    assert_eq!(boundary.manual_id, u32::MAX);
    assert!(boundary.history().admissions().is_empty());
    assert_eq!(metrics.movement_admitted, 1);
    assert_eq!((cost.calls, cost.errors), (1, 1));
    assert_eq!((cost.action_calls, cost.witness_calls), (1, 1));
    assert_balanced(cost);
}

#[test]
fn absent_cost_never_reads_the_boundary_clock() {
    let mut driver = driver();
    let (sampled, tick) = running_basis(&mut driver);
    let mut boundary = HumanActionBoundary::new(SeatId::One);
    boundary.set_control_clock_for_test(panic_clock);
    let mut metrics = SideMetrics::default();
    let result = boundary.apply(
        &mut driver,
        ControllerDecision::Refusal(ControllerRefusal::Strategic),
        sampled,
        tick,
        &mut metrics,
        None,
    );
    let lease_result = boundary.service_lease(&mut driver, sampled, tick, &mut metrics, None);

    assert!(result.is_ok());
    assert!(lease_result.is_ok());
}
