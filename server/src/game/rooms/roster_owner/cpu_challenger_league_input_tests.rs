use std::{sync::Arc, time::Duration};

use grenadiers_core::{
    cpu::{Intent, ManualIntent, MovementIntent},
    game::{Direction, SeatId},
};
use tokio::{sync::watch, time::Instant};

use super::super::super::super::{
    RandomFill, replay_v43,
    roster_runtime::{EvaluationOperation, RosterAction},
};
use super::super::super::{RosterOwnerNotice, driver::Driver};
use super::super::{ControllerDecision, ControllerProposal};
use super::{SideMetrics, input::HumanActionBoundary, runtime::fixture};

#[test]
fn human_action_boundary_binds_read_only_history_to_its_seat() {
    let boundary = HumanActionBoundary::new(SeatId::Two);

    assert_eq!(boundary.history().seat(), SeatId::Two);
    assert!(boundary.history().admissions().is_empty());
}

#[test]
fn boundary_records_rejected_manual_without_claiming_a_bomb_and_expires_the_lease() {
    let mut driver = driver();
    driver.enable_wait_witnesses_for_experiment();
    let notice = driver.runtime.settle_boundary([None; 4]).unwrap();
    if let Some(notice) = notice {
        driver.publish(notice);
    }
    let epoch = driver.runtime.lifecycle().round_attempt();
    for _ in 0..5 {
        driver
            .runtime
            .action(SeatId::One, epoch, RosterAction::Movement(None))
            .unwrap();
    }
    let state = driver.runtime.state_for_test().unwrap();
    let sampled = state.running_updates();
    let observed_tick = state.tick();
    let mut boundary = HumanActionBoundary::new(SeatId::One);
    let mut metrics = SideMetrics::default();
    let proposal = ControllerDecision::Proposal(ControllerProposal {
        intent: Intent::moving(Direction::East).with_manual(ManualIntent::Bomb),
        hold_updates: 1,
    });

    let first = boundary
        .apply(
            &mut driver,
            proposal,
            sampled,
            observed_tick,
            &mut metrics,
            None,
        )
        .unwrap();
    let second = boundary
        .apply(
            &mut driver,
            proposal,
            sampled,
            observed_tick,
            &mut metrics,
            None,
        )
        .unwrap();
    let notice = driver.runtime.settle_boundary([None; 4]).unwrap();
    if let Some(notice) = notice {
        driver.publish(notice);
    }
    let (running_updates, physical_tick) = {
        let state = driver.runtime.state_for_test().unwrap();
        (state.running_updates(), state.tick())
    };
    boundary
        .service_lease(
            &mut driver,
            running_updates,
            physical_tick,
            &mut metrics,
            None,
        )
        .unwrap();

    assert!(first.movement_accepted && first.bomb_accepted);
    assert!(second.movement_accepted && !second.bomb_accepted);
    assert!(first.movement_receipt.is_some());
    assert!(second.movement_receipt.is_some());
    let lease_stop = driver
        .current_movement_receipt_for_experiment(SeatId::One)
        .expect("accepted lease Stop receipt");
    assert_eq!(lease_stop.movement, MovementIntent::Stop);
    assert!(
        driver
            .current_wait_witness_for_experiment(SeatId::One, physical_tick)
            .is_none()
    );
    assert_eq!(metrics.rejected_actions, 1);
    assert_eq!(metrics.lease_stops, 1);
    let admissions = boundary.history().admissions();
    assert_eq!(admissions.len(), 3);
    assert!(admissions[0].bomb_accepted);
    assert!(!admissions[1].bomb_accepted);
    assert_eq!(admissions[2].movement, Some(MovementIntent::Stop));

    let operations = driver.runtime.drain_evaluation_trace_for_test().unwrap();
    assert!(
        operations
            .iter()
            .all(|operation| !matches!(operation, EvaluationOperation::CpuAction { .. }))
    );
    assert_eq!(
        operations
            .iter()
            .filter(|operation| matches!(
                operation,
                EvaluationOperation::HumanAction {
                    action: RosterAction::Bomb(1),
                    ..
                }
            ))
            .count(),
        1
    );
}

pub(super) fn driver() -> Driver {
    let mut shadow = replay_v43::RecordingRosterRuntime::new_for_evaluation(
        fixture::configuration(),
        fixture::settings(),
        fixture::generation_seeds(23),
        [47; 32],
        Vec::new(),
    )
    .unwrap();
    fixture::start_round(&mut shadow).unwrap();
    let mut runtime = shadow.runtime().clone();
    runtime.enable_evaluation_trace_for_test();
    let notice = runtime.current_notice().unwrap();
    let (notices, receiver) = watch::channel(RosterOwnerNotice::Publication(notice.clone()));
    drop(receiver);
    let random_fill: Arc<RandomFill> = Arc::new(|bytes| {
        bytes.fill(23);
        Ok(())
    });
    let mut driver = Driver::new(
        runtime,
        notice.clone(),
        notices,
        Instant::now() + Duration::from_secs(30),
        random_fill,
        Vec::new(),
    );
    driver.publish(notice);
    driver
}
