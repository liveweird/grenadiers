use grenadiers_core::cpu::{
    BombKnowledge, MemoryKey, Observation, ObservedActor, policy::UtilityMemory,
};
use grenadiers_core::game::{SeatId, Tick};
use grenadiers_core::room::CpuProfile;
use std::{cell::Cell, time::Duration};

use super::super::refuge_handoff_owner_support::{EPOCH, driver, terminal_refuge_for_profile};
use crate::game::rooms::cpu::{CpuController, CpuPlanner};
use crate::game::rooms::roster_owner::driver::authentic_cost::{
    AuthenticCostSnapshot, ObservationExclusions, PhaseProjectionCost, PhaseSubmissionCost,
};

#[test]
fn actual_escape_submission_is_one_complete_native_admission_exclusion() {
    let fixture = terminal_refuge_for_profile(CpuProfile::HARD_V70);
    let key = MemoryKey {
        world: fixture.observation.parts().world,
        cpu_seat: SeatId::Two,
    };
    let mut owner = driver(fixture.controller);
    owner.enable_authentic_cost_for_experiment().unwrap();
    let active = owner.authentic_cost.begin_observation(SeatId::Two);
    assert!(active);

    let result = owner.apply_escape_for_observation_cost_test(
        0,
        grenadiers_core::cpu::policy::ControlPlan::stop(UtilityMemory::new(key)),
    );
    owner
        .authentic_cost
        .finish_observation(ObservationExclusions::default());
    let snapshot = owner.take_authentic_cost_for_experiment().unwrap();

    assert!(result.is_ok());
    assert_eq!(
        snapshot.observation[SeatId::Two.index()].native_admission_exclusions,
        1
    );
}

#[test]
fn rejected_escape_submission_still_closes_one_native_admission_exclusion() {
    let fixture = terminal_refuge_for_profile(CpuProfile::HARD_V70);
    let controller = CpuController::new(
        fixture.planner,
        SeatId::Four,
        fixture.observation.parts().world.room_instance,
        [93; 32],
        CpuProfile::HARD_V70,
    );
    let key = MemoryKey {
        world: fixture.observation.parts().world,
        cpu_seat: SeatId::Four,
    };
    let mut owner = driver(controller);
    owner.enable_authentic_cost_for_experiment().unwrap();
    owner.runtime.enable_evaluation_trace_for_test();
    let active = owner.authentic_cost.begin_observation(SeatId::Four);
    assert!(active);

    let result = owner.apply_escape_for_observation_cost_test(
        0,
        grenadiers_core::cpu::policy::ControlPlan::stop(UtilityMemory::new(key)),
    );
    owner
        .authentic_cost
        .finish_observation(ObservationExclusions::default());
    let trace = owner.runtime.drain_evaluation_trace_for_test().unwrap();
    let snapshot = owner.take_authentic_cost_for_experiment().unwrap();

    assert!(result.is_ok());
    assert!(trace.is_empty());
    assert_eq!(
        snapshot.observation[SeatId::Four.index()].native_admission_exclusions,
        1
    );
}

#[test]
fn projection_ledger_fake_clock_records_exact_success_failure_and_inactive_cost() {
    let fixture = terminal_refuge_for_profile(CpuProfile::HARD_V70);
    let observation = fixture.observation.clone();
    let mut owner = driver(fixture.controller);
    owner.enable_authentic_cost_for_experiment().unwrap();
    let origin = std::time::Instant::now();

    let success_times = [origin, origin + Duration::from_nanos(13)];
    let mut success_index = 0;
    let success = owner.authentic_cost.measure_projection_with(
        SeatId::Two,
        || Ok::<_, u8>(observation),
        || {
            let now = success_times[success_index];
            success_index += 1;
            now
        },
    );
    assert!(success.is_ok());

    let failure_times = [
        origin + Duration::from_nanos(20),
        origin + Duration::from_nanos(29),
    ];
    let mut failure_index = 0;
    let failure = owner.authentic_cost.measure_projection_with(
        SeatId::Two,
        || Err::<Observation, _>(7_u8),
        || {
            let now = failure_times[failure_index];
            failure_index += 1;
            now
        },
    );
    assert!(matches!(failure, Err(7)));

    let inactive_clock_calls = Cell::new(0);
    let inactive = owner.authentic_cost.measure_projection_with(
        SeatId::One,
        || Err::<Observation, _>(9_u8),
        || {
            inactive_clock_calls.set(inactive_clock_calls.get() + 1);
            origin
        },
    );
    assert!(matches!(inactive, Err(9)));
    assert_eq!(inactive_clock_calls.get(), 0);

    let snapshot = owner.take_authentic_cost_for_experiment().unwrap();
    assert_eq!(
        snapshot.projection[SeatId::Two.index()],
        PhaseProjectionCost {
            elapsed_nanos: 22,
            attempts: 2,
            succeeded: 1,
            failed: 1,
        }
    );
    assert_eq!(
        snapshot.projection[SeatId::One.index()],
        PhaseProjectionCost::default()
    );
}

#[test]
fn actual_submission_hooks_record_enqueued_refuge_and_skip_absent_candidates() {
    let fixture = terminal_refuge_for_profile(CpuProfile::HARD_V70);
    let mut owner = driver(fixture.controller);
    owner.enable_authentic_cost_for_experiment().unwrap();

    owner.submit_cpu_candidates(&[None], &[true], &[true], EPOCH);
    owner.submit_cpu_candidates(&[Some(&fixture.observation)], &[false], &[false], EPOCH);
    assert_eq!(
        owner.take_authentic_cost_for_experiment(),
        Some(empty(true))
    );

    owner.submit_cpu_candidates(&[Some(&fixture.observation)], &[false], &[true], EPOCH);
    let snapshot = owner.take_authentic_cost_for_experiment().unwrap();
    assert_eq!(
        snapshot.seats[SeatId::Two.index()].refuge,
        PhaseSubmissionCost {
            elapsed_nanos: snapshot.seats[SeatId::Two.index()].refuge.elapsed_nanos,
            attempts: 1,
            enqueued: 1,
            declined: 0,
        }
    );
}

#[test]
fn urgent_work_keeps_queue_priority_and_costs_use_physical_seats() {
    let fixture = terminal_refuge_for_profile(CpuProfile::HARD_V70);
    let planner = fixture.planner.clone();
    let three_observation = stopped_observation(&fixture.observation, SeatId::Three);
    let mut fillers = Vec::new();
    for seed in 0..31 {
        let mut filler = stopped_controller(planner.clone(), three_observation.clone(), [seed; 32]);
        let submitted = filler.submit(three_observation.clone(), EPOCH);
        assert!(submitted);
        fillers.push(filler);
    }
    let urgent = stopped_controller(planner, three_observation.clone(), [99; 32]);
    let mut owner = driver(fixture.controller);
    owner.cpus.push(urgent);
    owner.enable_authentic_cost_for_experiment().unwrap();

    owner.submit_cpu_candidates(
        &[Some(&fixture.observation), Some(&three_observation)],
        &[false, true],
        &[true, false],
        EPOCH,
    );

    assert!(owner.cpus[1].has_pending());
    assert!(!owner.cpus[0].has_pending());
    let snapshot = owner.take_authentic_cost_for_experiment().unwrap();
    assert_eq!(snapshot.seats[SeatId::Three.index()].ordinary.enqueued, 1);
    assert_eq!(snapshot.seats[SeatId::Three.index()].ordinary.declined, 0);
    assert_eq!(snapshot.seats[SeatId::Two.index()].refuge.enqueued, 0);
    assert_eq!(snapshot.seats[SeatId::Two.index()].refuge.declined, 1);
    assert_eq!(fillers.len(), 31);
}

#[test]
fn vector_order_does_not_change_physical_seat_attribution() {
    let fixture = terminal_refuge_for_profile(CpuProfile::HARD_V70);
    let two = stopped_controller(
        fixture.planner.clone(),
        fixture.observation.clone(),
        [81; 32],
    );
    let three_observation = stopped_observation(&fixture.observation, SeatId::Three);
    let three = stopped_controller(fixture.planner.clone(), three_observation.clone(), [82; 32]);
    let mut owner = driver(two);
    owner.cpus = vec![three, owner.cpus.remove(0)];
    owner.enable_authentic_cost_for_experiment().unwrap();

    owner.submit_cpu_candidates(
        &[Some(&three_observation), Some(&fixture.observation)],
        &[true, true],
        &[false, false],
        EPOCH,
    );

    let snapshot = owner.take_authentic_cost_for_experiment().unwrap();
    assert_eq!(snapshot.seats[SeatId::Two.index()].ordinary.enqueued, 1);
    assert_eq!(snapshot.seats[SeatId::Three.index()].ordinary.enqueued, 1);
}

fn empty(seat_two_active: bool) -> AuthenticCostSnapshot {
    AuthenticCostSnapshot {
        seats: Default::default(),
        projection: Default::default(),
        observation: Default::default(),
        service: Default::default(),
        active: [false, seat_two_active, false, false],
    }
}

fn stopped_controller(
    planner: CpuPlanner,
    observation: Observation,
    seed: [u8; 32],
) -> CpuController {
    let mut controller = CpuController::new(
        planner,
        observation.parts().recipient,
        observation.parts().world.room_instance,
        seed,
        CpuProfile::HARD_V70,
    );
    let mut prior = observation.clone().into_parts();
    prior.tick = Tick(prior.tick.0 - 1);
    prior.rules.running_updates -= 1;
    prior.rules.remaining_ticks += 1;
    if let BombKnowledge::Visible(bombs) = &mut prior.bombs {
        for bomb in bombs {
            if let grenadiers_core::cpu::ObservedBombTrigger::Timed {
                remaining_ticks,
                paused: false,
            } = &mut bomb.trigger
            {
                *remaining_ticks += 1;
            }
        }
    }
    let prior = Observation::new_rules_v10(
        prior,
        observation.environment().unwrap().clone(),
        observation.respawn_lairs().cloned(),
        observation.spike_pits().cloned(),
    )
    .unwrap();
    let accepted_prior = controller.accept_observation(&prior);
    assert!(accepted_prior);
    controller.on_stop_admitted(prior.parts().tick);
    let accepted_observation = controller.accept_observation(&observation);
    assert!(accepted_observation);
    controller
}

fn stopped_observation(source: &Observation, recipient: SeatId) -> Observation {
    source
        .clone()
        .map_parts(|parts| {
            parts.recipient = recipient;
            let ObservedActor::Visible(actor) = &mut parts.actors[recipient.index()] else {
                panic!("fixture recipient must be visible")
            };
            actor.voluntary_actions_frozen = false;
        })
        .unwrap()
}
