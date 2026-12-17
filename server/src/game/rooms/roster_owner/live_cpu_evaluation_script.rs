use grenadiers_core::game::{Direction, SeatId};

use super::{ReferenceScript, RosterRuntime};
use crate::game::rooms::roster_runtime::RosterAction;

const CORNER_CYCLE: u64 = 260;

#[derive(Default)]
pub(super) struct ScriptState {
    manual_id: u32,
}

impl ScriptState {
    pub(super) fn apply(
        &mut self,
        script: ReferenceScript,
        runtime: &mut RosterRuntime,
    ) -> Result<(), String> {
        let state = runtime.state_for_test().unwrap();
        if !state.actors()[SeatId::One.index()].alive() {
            return Ok(());
        }
        let tick = state.running_updates();
        let epoch = runtime.lifecycle().round_attempt();
        let movement_cadence = match script {
            ReferenceScript::FixedIdle | ReferenceScript::BombRetreat => 12,
            ReferenceScript::CornerRetreat => 10,
        };
        if tick.is_multiple_of(movement_cadence) {
            let movement = match script {
                ReferenceScript::FixedIdle => None,
                ReferenceScript::BombRetreat => Some(if (tick / 48).is_multiple_of(2) {
                    Direction::East
                } else {
                    Direction::West
                }),
                // Place one tile east of the spawn, turn South at the spawn,
                // and stay around the corner through flame expiry.
                ReferenceScript::CornerRetreat => match tick % CORNER_CYCLE {
                    0..=19 => Some(Direction::East),
                    30..=49 => Some(Direction::West),
                    50..=69 => Some(Direction::South),
                    240..=259 => Some(Direction::North),
                    _ => None,
                },
            };
            runtime
                .action(SeatId::One, epoch, RosterAction::Movement(movement))
                .map_err(|error| format!("reference movement rejected: {error:?}"))?;
        }
        let place_bomb = match script {
            ReferenceScript::FixedIdle => false,
            ReferenceScript::BombRetreat => tick.is_multiple_of(90),
            ReferenceScript::CornerRetreat => tick % CORNER_CYCLE == 20,
        };
        if place_bomb {
            self.manual_id = self
                .manual_id
                .checked_add(1)
                .ok_or_else(|| "reference manual id overflow".to_owned())?;
            runtime
                .action(SeatId::One, epoch, RosterAction::Bomb(self.manual_id))
                .map_err(|error| format!("reference bomb rejected: {error:?}"))?;
        }
        Ok(())
    }
}
