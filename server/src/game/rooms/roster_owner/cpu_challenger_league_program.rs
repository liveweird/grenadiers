use grenadiers_core::cpu::experimental::{
    CommandPhase, Diagnostics, RenewalDiagnostic, SelectionKind,
};
use serde::Serialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct SearchProgramDiagnostics {
    pub(super) decisions_with_core_diagnostics: u64,
    pub(super) selection_move: u64,
    pub(super) selection_plant: u64,
    pub(super) selection_observed_recovery: u64,
    pub(super) selection_retained: u64,
    pub(super) no_selection: u64,
    pub(super) bound_early_detonation_predictions: u64,
    pub(super) renewal_attempted: u64,
    pub(super) renewal_accepted: u64,
    pub(super) renewal_refused: u64,
    pub(super) command_root: u64,
    pub(super) command_turn: u64,
    pub(super) command_stop_tail: u64,
    pub(super) command_unknown: u64,
}

impl SearchProgramDiagnostics {
    pub(super) fn record(&mut self, core: Option<Diagnostics>) {
        let Some(core) = core else {
            return;
        };
        self.decisions_with_core_diagnostics += 1;
        match core.selected.map(|selected| selected.kind) {
            Some(SelectionKind::ProjectedMove) => self.selection_move += 1,
            Some(SelectionKind::FreshTimedPlant) => self.selection_plant += 1,
            Some(SelectionKind::ObservedRecovery) => self.selection_observed_recovery += 1,
            Some(SelectionKind::RetainedEscape) => self.selection_retained += 1,
            None => self.no_selection += 1,
        }
        self.bound_early_detonation_predictions += u64::from(
            core.selected
                .and_then(|selected| selected.bomb)
                .is_some_and(|bomb| {
                    bomb.expected_detonation
                        .zip(bomb.requested_detonation)
                        .is_some_and(|(expected, requested)| expected < requested)
                }),
        );
        match core.renewal {
            RenewalDiagnostic::NotAttempted => {}
            RenewalDiagnostic::Accepted => {
                self.renewal_attempted += 1;
                self.renewal_accepted += 1;
            }
            RenewalDiagnostic::Refused(_) => {
                self.renewal_attempted += 1;
                self.renewal_refused += 1;
            }
        }
        match core.selected.and_then(|selected| selected.command_phase) {
            Some(CommandPhase::Root) => self.command_root += 1,
            Some(CommandPhase::Turn) => self.command_turn += 1,
            Some(CommandPhase::StopTail) => self.command_stop_tail += 1,
            None => self.command_unknown += 1,
        }
        debug_assert_eq!(
            self.selection_move
                + self.selection_plant
                + self.selection_observed_recovery
                + self.selection_retained
                + self.no_selection,
            self.decisions_with_core_diagnostics
        );
        debug_assert_eq!(
            self.renewal_accepted + self.renewal_refused,
            self.renewal_attempted
        );
        debug_assert_eq!(
            self.command_root + self.command_turn + self.command_stop_tail + self.command_unknown,
            self.decisions_with_core_diagnostics
        );
    }
}
