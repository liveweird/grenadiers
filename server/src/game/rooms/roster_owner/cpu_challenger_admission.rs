use grenadiers_core::{
    cpu::{ManualIntent, MovementIntent},
    game::{SeatId, Tick},
};

use super::super::super::roster_runtime::RosterAction;
use super::super::driver::Driver;
use super::{
    AcceptedHistory, ControllerDecision, ControllerRefusal, MovementLease, ScheduledDecision,
    metrics::ActionMetrics,
};

const CHALLENGER: SeatId = SeatId::One;

pub(super) enum DecisionEffect {
    PreserveLease,
    ReplaceLease(Option<MovementLease>),
}

pub(super) enum StopReason {
    WorkExhausted,
    LeaseExpiry,
}

pub(super) fn apply_decision(
    driver: &mut Driver,
    scheduled: ScheduledDecision,
    history: &mut AcceptedHistory,
    manual_id: &mut u32,
    metrics: &mut ActionMetrics,
) -> Result<DecisionEffect, String> {
    let ControllerDecision::Proposal(proposal) = scheduled.decision else {
        return match scheduled.decision {
            ControllerDecision::Refusal(ControllerRefusal::UnsupportedScene) => {
                metrics.unsupported_scene += 1;
                Ok(DecisionEffect::PreserveLease)
            }
            ControllerDecision::Refusal(ControllerRefusal::Strategic) => {
                metrics.strategic_refusal += 1;
                Ok(DecisionEffect::PreserveLease)
            }
            ControllerDecision::Refusal(ControllerRefusal::WorkExhausted) => {
                metrics.work_exhausted += 1;
                let accepted = submit_stop(
                    driver,
                    scheduled.execution_tick,
                    history,
                    metrics,
                    StopReason::WorkExhausted,
                )?;
                Ok(if accepted {
                    DecisionEffect::ReplaceLease(None)
                } else {
                    DecisionEffect::PreserveLease
                })
            }
            ControllerDecision::Proposal(_) => unreachable!(),
        };
    };
    let lease = MovementLease::new(scheduled.sampled_running_update, proposal.hold_updates)
        .ok_or_else(|| "challenger controller returned an invalid hold".to_owned())?;
    metrics.movement_proposed += 1;
    metrics.bombs_proposed += u64::from(proposal.intent.manual == Some(ManualIntent::Bomb));
    let movement = match proposal.intent.movement {
        MovementIntent::Direction(direction) => Some(direction),
        MovementIntent::Stop => None,
    };
    let epoch = driver.runtime.lifecycle().round_attempt();
    if driver
        .runtime
        .action(CHALLENGER, epoch, RosterAction::Movement(movement))
        .is_err()
    {
        metrics.ordinary_input_rejected += 1;
        history.record_rejection();
        return Ok(DecisionEffect::PreserveLease);
    }
    metrics.movement_admitted += 1;
    let bomb_accepted = apply_manual(driver, proposal.intent.manual, manual_id, metrics)?;
    history.record_admission(
        scheduled.execution_tick,
        Some(proposal.intent.movement),
        bomb_accepted,
    );
    Ok(DecisionEffect::ReplaceLease(
        (proposal.intent.movement != MovementIntent::Stop).then_some(lease),
    ))
}

fn apply_manual(
    driver: &mut Driver,
    manual: Option<ManualIntent>,
    manual_id: &mut u32,
    metrics: &mut ActionMetrics,
) -> Result<bool, String> {
    let Some(manual) = manual else {
        return Ok(false);
    };
    *manual_id = manual_id
        .checked_add(1)
        .ok_or_else(|| "challenger manual id overflow".to_owned())?;
    let action = match manual {
        ManualIntent::Bomb => RosterAction::Bomb(*manual_id),
        ManualIntent::Equipment => RosterAction::Equipment(*manual_id),
    };
    match driver.runtime.action(
        CHALLENGER,
        driver.runtime.lifecycle().round_attempt(),
        action,
    ) {
        Ok(_) if manual == ManualIntent::Bomb => {
            metrics.bombs_admitted += 1;
            Ok(true)
        }
        Ok(_) => Ok(false),
        Err(_) => {
            metrics.ordinary_input_rejected += 1;
            Ok(false)
        }
    }
}

pub(super) fn submit_stop(
    driver: &mut Driver,
    execution_tick: Tick,
    history: &mut AcceptedHistory,
    metrics: &mut ActionMetrics,
    reason: StopReason,
) -> Result<bool, String> {
    let epoch = driver.runtime.lifecycle().round_attempt();
    if driver
        .runtime
        .action(CHALLENGER, epoch, RosterAction::Movement(None))
        .is_err()
    {
        metrics.ordinary_input_rejected += 1;
        history.record_rejection();
        return Ok(false);
    }
    metrics.movement_admitted += 1;
    match reason {
        StopReason::WorkExhausted => metrics.fallback_stops += 1,
        StopReason::LeaseExpiry => metrics.lease_expiry_stops += 1,
    }
    history.record_admission(execution_tick, Some(MovementIntent::Stop), false);
    Ok(true)
}
