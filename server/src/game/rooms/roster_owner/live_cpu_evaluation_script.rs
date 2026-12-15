use grenadiers_core::game::{Direction, SeatId};

use super::{ReferenceScript, RosterRuntime};
use crate::game::rooms::roster_runtime::RosterAction;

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
        if tick.is_multiple_of(12) {
            let movement = match script {
                ReferenceScript::FixedIdle => None,
                ReferenceScript::BombRetreat => Some(if (tick / 48).is_multiple_of(2) {
                    Direction::East
                } else {
                    Direction::West
                }),
            };
            runtime
                .action(SeatId::One, epoch, RosterAction::Movement(movement))
                .map_err(|error| format!("reference movement rejected: {error:?}"))?;
        }
        if script == ReferenceScript::BombRetreat && tick.is_multiple_of(90) {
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
