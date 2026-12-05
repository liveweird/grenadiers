use grenadiers_core::{
    cpu::{
        ManualIntent, MovementIntent,
        experimental::{
            CommandPhase, Diagnostics, NoPlan, RenewalDiagnostic, SelectedBombDiagnostic,
            SelectedProgramDiagnostic, SelectionKind,
        },
    },
    game::{CellId, Direction},
};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CellDiagnostic {
    pub(super) column: u16,
    pub(super) row: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CoreDiagnostic {
    work_spent: u32,
    completed_candidates: u16,
    model_updates: u32,
    unsupported_branches: u16,
    score_exhaustions: u16,
    objective: String,
    objective_target: Option<CellDiagnostic>,
    rival_reachable: bool,
    selected_program: Option<ProgramDiagnostic>,
    renewal: RenewalStatusDiagnostic,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProgramDiagnostic {
    kind: &'static str,
    execution_tick: u64,
    movement: &'static str,
    manual: Option<&'static str>,
    root: Option<&'static str>,
    turn: Option<&'static str>,
    switch_at: Option<u64>,
    end_at: Option<u64>,
    retire_at: Option<u64>,
    bomb: Option<BombDiagnostic>,
    command_phase: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct BombDiagnostic {
    owner: u32,
    cell: Option<CellDiagnostic>,
    range: Option<u16>,
    placed_at: u64,
    confirmed_id: Option<u32>,
    requested_detonation: Option<u64>,
    expected_detonation: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct RenewalStatusDiagnostic {
    status: &'static str,
    refusal: Option<&'static str>,
}

impl CoreDiagnostic {
    pub(super) fn from_core(value: Diagnostics) -> Self {
        Self {
            work_spent: value.work_spent,
            completed_candidates: value.completed_candidates,
            model_updates: value.model_updates,
            unsupported_branches: value.unsupported_branches,
            score_exhaustions: value.score_exhaustions,
            objective: format!("{:?}", value.objective),
            objective_target: value.objective_target.map(cell),
            rival_reachable: value.rival_reachable,
            selected_program: value.selected.map(ProgramDiagnostic::from),
            renewal: RenewalStatusDiagnostic::from(value.renewal),
        }
    }
}

impl From<SelectedProgramDiagnostic> for ProgramDiagnostic {
    fn from(value: SelectedProgramDiagnostic) -> Self {
        Self {
            kind: match value.kind {
                SelectionKind::ProjectedMove => "move",
                SelectionKind::FreshTimedPlant => "plant",
                SelectionKind::ObservedRecovery => "observedRecovery",
                SelectionKind::RetainedEscape => "retained",
            },
            execution_tick: value.execution_tick.0,
            movement: movement(value.movement),
            manual: value.manual.map(manual),
            root: value.root.map(direction),
            turn: value.turn.map(direction),
            switch_at: value.switch_at.map(|tick| tick.0),
            end_at: value.end_at.map(|tick| tick.0),
            retire_at: value.retire_at.map(|tick| tick.0),
            bomb: value.bomb.map(BombDiagnostic::from),
            command_phase: value.command_phase.map(command_phase),
        }
    }
}

impl From<SelectedBombDiagnostic> for BombDiagnostic {
    fn from(value: SelectedBombDiagnostic) -> Self {
        Self {
            owner: value.owner.0,
            cell: value.cell.map(cell),
            range: value.range,
            placed_at: value.placed_at.0,
            confirmed_id: value.confirmed_id.map(|id| id.0),
            requested_detonation: value.requested_detonation.map(|tick| tick.0),
            expected_detonation: value.expected_detonation.map(|tick| tick.0),
        }
    }
}

impl From<RenewalDiagnostic> for RenewalStatusDiagnostic {
    fn from(value: RenewalDiagnostic) -> Self {
        match value {
            RenewalDiagnostic::NotAttempted => Self {
                status: "notAttempted",
                refusal: None,
            },
            RenewalDiagnostic::Accepted => Self {
                status: "accepted",
                refusal: None,
            },
            RenewalDiagnostic::Refused(refusal) => Self {
                status: "refused",
                refusal: Some(no_plan(refusal)),
            },
        }
    }
}

pub(super) const fn cell(value: CellId) -> CellDiagnostic {
    CellDiagnostic {
        column: value.column,
        row: value.row,
    }
}

const fn movement(value: MovementIntent) -> &'static str {
    match value {
        MovementIntent::Stop => "stop",
        MovementIntent::Direction(direction) => self::direction(direction),
    }
}

const fn manual(value: ManualIntent) -> &'static str {
    match value {
        ManualIntent::Bomb => "bomb",
        ManualIntent::Equipment => "equipment",
    }
}

const fn direction(value: Direction) -> &'static str {
    match value {
        Direction::North => "north",
        Direction::East => "east",
        Direction::South => "south",
        Direction::West => "west",
    }
}

const fn command_phase(value: CommandPhase) -> &'static str {
    match value {
        CommandPhase::Root => "root",
        CommandPhase::Turn => "turn",
        CommandPhase::StopTail => "stopTail",
    }
}

const fn no_plan(value: NoPlan) -> &'static str {
    match value {
        NoPlan::UnsupportedScene => "unsupportedScene",
        NoPlan::UnconfirmedStop => "unconfirmedStop",
        NoPlan::NoCompletedCandidate => "noCompletedCandidate",
        NoPlan::WorkExhausted => "workExhausted",
    }
}
