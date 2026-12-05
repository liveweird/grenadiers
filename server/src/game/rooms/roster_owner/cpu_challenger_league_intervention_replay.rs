use grenadiers_core::{cpu::MovementIntent, game::SeatId};

use super::super::super::super::roster_runtime::{
    EvaluationOperation, RosterAction, RosterRuntime,
};
use super::{
    intervention::{AttemptOutcome, InterventionAttempt, MovementTape},
    intervention_capture::{CapturedFork, CapturedOperation},
};

pub(super) fn replay_control(fork: &CapturedFork) -> Result<(), String> {
    let mut runtime = fork.runtime.clone();
    for operation in &fork.operations {
        if let CapturedOperation::Ordinary(operation) = *operation {
            apply_recorded(&mut runtime, operation)?;
        }
    }
    if runtime.replay_inspection() != fork.expected {
        return Err("death intervention control inspection mismatch".to_owned());
    }
    let state = runtime
        .state_for_test()
        .ok_or_else(|| "death intervention control lost state".to_owned())?;
    let focal = &state.actors()[fork.focal_seat.index()];
    if focal.id() != fork.focal_actor || focal.alive() || state.tick().0 != fork.death_tick {
        return Err("death intervention control death mismatch".to_owned());
    }
    Ok(())
}

pub(super) fn run_tape(fork: &CapturedFork, tape: MovementTape) -> InterventionAttempt {
    if let Err(diagnostic) = tape.validate() {
        return unsupported(tape, fork.checkpoint_tick, diagnostic);
    }
    match run_tape_inner(fork, &tape) {
        Ok(endpoint) => InterventionAttempt {
            tape,
            outcome: endpoint.outcome,
            terminal_result: endpoint.terminal_result,
            endpoint_tick: endpoint.tick,
            endpoint_x: endpoint.x,
            endpoint_y: endpoint.y,
            focal_alive: endpoint.alive,
            physical_moved_updates: endpoint.moved_updates,
            eof_stop_admission_tick: endpoint.eof_stop_admission_tick,
            diagnostic: None,
        },
        Err((tick, diagnostic)) => unsupported(tape, tick, diagnostic),
    }
}

struct Endpoint {
    outcome: AttemptOutcome,
    terminal_result: Option<String>,
    tick: u64,
    x: i32,
    y: i32,
    alive: bool,
    moved_updates: u16,
    eof_stop_admission_tick: Option<u64>,
}

fn run_tape_inner(fork: &CapturedFork, tape: &MovementTape) -> Result<Endpoint, (u64, String)> {
    let mut runtime = fork.runtime.clone();
    let mut previous_position =
        runtime.state_for_test().unwrap().actors()[fork.focal_seat.index()].position();
    let mut moved_updates = 0_u16;
    for operation in &fork.operations {
        match *operation {
            CapturedOperation::PublicationSlot { running_update } => {
                let offset = running_update.saturating_sub(fork.checkpoint_update);
                let movement = tape
                    .movement_at(offset)
                    .ok_or_else(|| failure_tick(&runtime, "movement tape has no active segment"))?;
                admit_movement(&mut runtime, fork.focal_seat, movement)
                    .map_err(|error| failure_tick(&runtime, error))?;
            }
            CapturedOperation::Ordinary(EvaluationOperation::HumanAction {
                seat,
                action: RosterAction::Movement(_),
                ..
            }) if seat == fork.focal_seat => {}
            CapturedOperation::Ordinary(EvaluationOperation::Settle { departures, .. })
                if departures.iter().any(Option::is_some) =>
            {
                return Err(failure_tick(
                    &runtime,
                    "intervention replay encountered a departure",
                ));
            }
            CapturedOperation::Ordinary(operation) => {
                apply_recorded(&mut runtime, operation)
                    .map_err(|error| failure_tick(&runtime, error))?;
                if matches!(operation, EvaluationOperation::Settle { .. }) {
                    observe_movement(
                        &runtime,
                        fork.focal_seat,
                        &mut previous_position,
                        &mut moved_updates,
                    );
                    if runtime
                        .state_for_test()
                        .is_some_and(|state| state.result().is_some())
                    {
                        let outcome = if runtime.state_for_test().unwrap().actors()
                            [fork.focal_seat.index()]
                        .alive()
                        {
                            AttemptOutcome::Rescue
                        } else {
                            AttemptOutcome::FocalDied
                        };
                        return Ok(endpoint(
                            &runtime,
                            fork.focal_seat,
                            outcome,
                            None,
                            moved_updates,
                        ));
                    }
                }
            }
        }
    }

    let state = runtime
        .state_for_test()
        .ok_or_else(|| (fork.death_tick, "intervention replay lost state".to_owned()))?;
    if state.tick().0 != fork.death_tick {
        return Err((
            state.tick().0,
            "intervention replay sealed boundary clock mismatch".to_owned(),
        ));
    }
    if !state.actors()[fork.focal_seat.index()].alive() {
        return Ok(endpoint(
            &runtime,
            fork.focal_seat,
            AttemptOutcome::FocalDied,
            None,
            moved_updates,
        ));
    }

    let horizon = fork
        .checkpoint_update
        .checked_add(360)
        .ok_or_else(|| failure_tick(&runtime, "intervention horizon overflow"))?;
    let mut eof_stop_admission_tick = None;
    while runtime
        .state_for_test()
        .is_some_and(|state| state.running_updates() < horizon && state.result().is_none())
    {
        let running_update = runtime
            .state_for_test()
            .expect("intervention retains state")
            .running_updates();
        if running_update.is_multiple_of(3) {
            let offset = running_update.saturating_sub(fork.checkpoint_update);
            let movement = tape
                .movement_at(offset)
                .ok_or_else(|| failure_tick(&runtime, "movement tape has no extension segment"))?;
            admit_movement(&mut runtime, fork.focal_seat, movement)
                .map_err(|error| failure_tick(&runtime, error))?;
            if eof_stop_admission_tick.is_none() {
                let tick = runtime.lifecycle().tick().0;
                admit_movement(&mut runtime, fork.reference_seat, MovementIntent::Stop)
                    .map_err(|error| failure_tick(&runtime, error))?;
                eof_stop_admission_tick = Some(tick);
            }
        }
        settle(&mut runtime).map_err(|error| failure_tick(&runtime, error))?;
        observe_movement(
            &runtime,
            fork.focal_seat,
            &mut previous_position,
            &mut moved_updates,
        );
    }

    let state = runtime
        .state_for_test()
        .ok_or_else(|| failure_tick(&runtime, "intervention endpoint lost state"))?;
    let outcome = if !state.actors()[fork.focal_seat.index()].alive() {
        AttemptOutcome::FocalDied
    } else if state.result().is_some() {
        AttemptOutcome::Rescue
    } else {
        let view = state.public_view();
        if view.bombs.is_empty() && view.flames.is_empty() {
            AttemptOutcome::Rescue
        } else {
            AttemptOutcome::LateHazard
        }
    };
    Ok(endpoint(
        &runtime,
        fork.focal_seat,
        outcome,
        eof_stop_admission_tick,
        moved_updates,
    ))
}

fn admit_movement(
    runtime: &mut RosterRuntime,
    seat: SeatId,
    movement: MovementIntent,
) -> Result<(), String> {
    let direction = match movement {
        MovementIntent::Stop => None,
        MovementIntent::Direction(direction) => Some(direction),
    };
    let epoch = runtime.lifecycle().round_attempt();
    runtime
        .action(seat, epoch, RosterAction::Movement(direction))
        .map_err(|error| format!("intervention movement rejected: {error:?}"))?;
    drain_exact(
        runtime,
        EvaluationOperation::HumanAction {
            seat,
            epoch,
            action: RosterAction::Movement(direction),
        },
    )
}

fn settle(runtime: &mut RosterRuntime) -> Result<(), String> {
    let tick = runtime.lifecycle().tick();
    runtime
        .settle_boundary([None; 4])
        .map_err(|error| format!("intervention settle rejected: {error:?}"))?;
    drain_exact(
        runtime,
        EvaluationOperation::Settle {
            tick,
            departures: [None; 4],
        },
    )
}

fn apply_recorded(
    runtime: &mut RosterRuntime,
    operation: EvaluationOperation,
) -> Result<(), String> {
    match operation {
        EvaluationOperation::HumanAction {
            seat,
            epoch,
            action,
        } => {
            runtime
                .action(seat, epoch, action)
                .map_err(|error| format!("recorded human action rejected: {error:?}"))?;
        }
        EvaluationOperation::CpuAction {
            seat,
            epoch,
            action,
        } => {
            runtime
                .submit_cpu_intent(seat, epoch, action)
                .map_err(|error| format!("recorded CPU action rejected: {error:?}"))?;
        }
        EvaluationOperation::InputFence(seat) => runtime.stop_seat_inputs(seat),
        EvaluationOperation::Settle { tick, departures } => {
            if runtime.lifecycle().tick() != tick {
                return Err("recorded settle clock mismatch".to_owned());
            }
            runtime
                .settle_boundary(departures)
                .map_err(|error| format!("recorded settle rejected: {error:?}"))?;
        }
        EvaluationOperation::PublicationFlush => {
            runtime
                .current_notice()
                .map_err(|error| format!("recorded publication rejected: {error:?}"))?;
        }
    }
    drain_exact(runtime, operation)
}

fn drain_exact(runtime: &mut RosterRuntime, expected: EvaluationOperation) -> Result<(), String> {
    let actual = runtime
        .drain_evaluation_trace_for_test()
        .map_err(|error| format!("intervention trace drain failed: {error:?}"))?;
    (actual == [expected])
        .then_some(())
        .ok_or_else(|| "intervention native operation trace mismatch".to_owned())
}

fn endpoint(
    runtime: &RosterRuntime,
    focal_seat: SeatId,
    outcome: AttemptOutcome,
    eof_stop_admission_tick: Option<u64>,
    moved_updates: u16,
) -> Endpoint {
    let state = runtime
        .state_for_test()
        .expect("intervention retains state");
    let focal = &state.actors()[focal_seat.index()];
    let position = focal.position();
    Endpoint {
        outcome,
        terminal_result: state.result().map(|result| format!("{result:?}")),
        tick: state.tick().0,
        x: position.x,
        y: position.y,
        alive: focal.alive(),
        moved_updates,
        eof_stop_admission_tick,
    }
}

fn failure_tick(runtime: &RosterRuntime, diagnostic: impl Into<String>) -> (u64, String) {
    (
        runtime
            .state_for_test()
            .map_or(runtime.lifecycle().tick().0, |state| state.tick().0),
        diagnostic.into(),
    )
}

fn unsupported(
    tape: MovementTape,
    tick: u64,
    diagnostic: impl Into<String>,
) -> InterventionAttempt {
    InterventionAttempt {
        tape,
        outcome: AttemptOutcome::Unsupported,
        terminal_result: None,
        endpoint_tick: tick,
        endpoint_x: 0,
        endpoint_y: 0,
        focal_alive: false,
        physical_moved_updates: 0,
        eof_stop_admission_tick: None,
        diagnostic: Some(diagnostic.into()),
    }
}

fn observe_movement(
    runtime: &RosterRuntime,
    focal_seat: SeatId,
    previous: &mut grenadiers_core::game::Position,
    moved_updates: &mut u16,
) {
    let position = runtime.state_for_test().unwrap().actors()[focal_seat.index()].position();
    if position != *previous {
        *moved_updates = moved_updates.saturating_add(1);
        *previous = position;
    }
}
