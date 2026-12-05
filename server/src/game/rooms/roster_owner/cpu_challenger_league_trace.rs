use grenadiers_core::game::{SeatId, StepEventKind};

use super::super::super::super::roster_runtime::{EvaluationOperation, RosterAction};
use super::super::super::{driver::Driver, live_cpu_evaluation_recording::EvaluationRecording};
use super::{LeagueCase, SideMetrics, runtime::fixture, search_side::SearchSide};

#[derive(Default)]
pub(super) struct ActionCounts {
    pub(super) human: u64,
    pub(super) cpu: u64,
}

pub(super) fn drain(
    driver: &mut Driver,
    shadow: &mut impl EvaluationRecording,
    case: LeagueCase,
    sides: &mut [SideMetrics; 2],
    counts: &mut ActionCounts,
    capture: Option<&mut super::intervention_capture::CaptureState>,
) -> Result<(), String> {
    let operations = driver
        .runtime
        .drain_evaluation_trace_for_test()
        .map_err(|error| format!("league trace failed: {error:?}"))?;
    if let Some(capture) = capture {
        capture.record_operations(&operations);
    }
    for operation in operations {
        match operation {
            EvaluationOperation::HumanAction {
                seat,
                epoch,
                action,
            } => {
                counts.human += 1;
                if case.authentic_profile(seat).is_some() {
                    sides[seat.index()].movement_admitted +=
                        u64::from(matches!(action, RosterAction::Movement(_)));
                    sides[seat.index()].bombs_admitted +=
                        u64::from(matches!(action, RosterAction::Bomb(_)));
                }
                shadow.human_action(seat, epoch, fixture::replay_action(action)?)?;
            }
            EvaluationOperation::CpuAction {
                seat,
                epoch,
                action,
            } => {
                counts.cpu += 1;
                shadow.cpu_action(seat, epoch, fixture::replay_action(action)?)?;
            }
            EvaluationOperation::InputFence(seat) => shadow.input_fence(seat),
            EvaluationOperation::Settle { tick, departures } => {
                if shadow.runtime().lifecycle().tick() != tick {
                    return Err("league shadow settle clock mismatch".to_owned());
                }
                shadow.settle(departures)?;
            }
            EvaluationOperation::PublicationFlush => shadow.publish_flush()?,
        }
    }
    Ok(())
}

pub(super) fn observe_step(
    driver: &Driver,
    search: Option<&mut SearchSide>,
    sides: &mut [SideMetrics; 2],
    previous: &mut [(i32, i32); 2],
) -> Result<(), String> {
    let state = driver.runtime.state_for_test().unwrap();
    let (_, report) = driver
        .runtime
        .last_step_trace_for_test()
        .ok_or_else(|| "league step trace missing".to_owned())?;
    if let Some(search) = search {
        search.observe_evaluator(state, &report.events);
    }
    for seat in [SeatId::One, SeatId::Two] {
        let actor = &state.actors()[seat.index()];
        if actor.alive() {
            sides[seat.index()].alive_updates += 1;
            let position = actor.position();
            sides[seat.index()].raw_stationary_updates +=
                u64::from(previous[seat.index()] == (position.x, position.y));
            previous[seat.index()] = (position.x, position.y);
        }
    }
    for event in &report.events {
        for seat in [SeatId::One, SeatId::Two] {
            let actor_id = state.actors()[seat.index()].id();
            match event.kind {
                StepEventKind::BombPlaced(bomb) if bomb.owner == actor_id => {
                    sides[seat.index()].bombs_placed += 1;
                }
                StepEventKind::BombDetonated(bomb) if bomb.owner == actor_id => {
                    sides[seat.index()].bombs_detonated += 1;
                    sides[seat.index()].alive_at_detonation +=
                        u64::from(state.actors()[seat.index()].alive());
                }
                StepEventKind::PickupCollected { seat: owner, .. } if owner == seat => {
                    sides[seat.index()].pickups += 1;
                }
                _ => {}
            }
        }
    }
    Ok(())
}
