use crate::cpu::forecast::HazardForecast;
use crate::cpu::{MovementIntent, Observation, WorkBudget};
use crate::game::player_collision::PlayerObstacle;
use crate::game::{MovementSegment, MovementTrace, SeatId, SpeedLevel, Tick};

use super::grace::BombGrace;
use super::motion::{Motion, MotionError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MovementOrder {
    OwnFirst,
    RivalFirst,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn advance_pair(
    observation: &Observation,
    forecast: &HazardForecast,
    own: &mut Motion,
    rival: &mut Motion,
    own_intent: MovementIntent,
    rival_intent: MovementIntent,
    own_speed: SpeedLevel,
    rival_speed: SpeedLevel,
    own_seat: SeatId,
    rival_seat: SeatId,
    tick: Tick,
    own_grace: BombGrace,
    rival_grace: BombGrace,
    order: MovementOrder,
    work: &mut WorkBudget,
) -> Result<(MovementTrace, MovementTrace), MotionError> {
    take(work, 2)?;
    let own_stationary = MovementSegment::new(own.position, own.position);
    let rival_stationary = MovementSegment::new(rival.position, rival.position);
    let mut reservations = vec![
        PlayerObstacle {
            seat: own_seat,
            segment: own_stationary,
        },
        PlayerObstacle {
            seat: rival_seat,
            segment: rival_stationary,
        },
    ];
    match order {
        MovementOrder::OwnFirst => {
            let own_trace = own.advance(
                observation,
                forecast,
                own_intent,
                own_speed,
                own_seat,
                &reservations,
                tick,
                own_grace,
                work,
            )?;
            take(
                work,
                u32::try_from(own_trace.len()).map_err(|_| MotionError::WorkExhausted)?,
            )?;
            reservations.extend(own_trace.segments().map(|segment| PlayerObstacle {
                seat: own_seat,
                segment,
            }));
            let rival_trace = rival.advance(
                observation,
                forecast,
                rival_intent,
                rival_speed,
                rival_seat,
                &reservations,
                tick,
                rival_grace,
                work,
            )?;
            Ok((own_trace, rival_trace))
        }
        MovementOrder::RivalFirst => {
            let rival_trace = rival.advance(
                observation,
                forecast,
                rival_intent,
                rival_speed,
                rival_seat,
                &reservations,
                tick,
                rival_grace,
                work,
            )?;
            take(
                work,
                u32::try_from(rival_trace.len()).map_err(|_| MotionError::WorkExhausted)?,
            )?;
            reservations.extend(rival_trace.segments().map(|segment| PlayerObstacle {
                seat: rival_seat,
                segment,
            }));
            let own_trace = own.advance(
                observation,
                forecast,
                own_intent,
                own_speed,
                own_seat,
                &reservations,
                tick,
                own_grace,
                work,
            )?;
            Ok((own_trace, rival_trace))
        }
    }
}

fn take(work: &mut WorkBudget, units: u32) -> Result<(), MotionError> {
    work.try_take(units).map_err(|_| MotionError::WorkExhausted)
}
