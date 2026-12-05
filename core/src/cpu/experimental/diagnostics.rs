use crate::cpu::{ManualIntent, MovementIntent, Observation};
use crate::game::{CellId, Direction, EntityId, Tick};

use super::program::OwnProgram;
use super::rollout::BranchResult;
use super::{EscapeContinuation, NoPlan, Proposal};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionKind {
    ProjectedMove,
    FreshTimedPlant,
    ObservedRecovery,
    RetainedEscape,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandPhase {
    Root,
    Turn,
    StopTail,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RenewalDiagnostic {
    #[default]
    NotAttempted,
    Accepted,
    Refused(NoPlan),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectedBombDiagnostic {
    pub owner: EntityId,
    pub cell: Option<CellId>,
    pub range: Option<u16>,
    pub placed_at: Tick,
    pub confirmed_id: Option<EntityId>,
    pub requested_detonation: Option<Tick>,
    pub expected_detonation: Option<Tick>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectedProgramDiagnostic {
    pub kind: SelectionKind,
    pub execution_tick: Tick,
    pub movement: MovementIntent,
    pub manual: Option<ManualIntent>,
    pub root: Option<Direction>,
    pub turn: Option<Direction>,
    pub switch_at: Option<Tick>,
    pub end_at: Option<Tick>,
    pub retire_at: Option<Tick>,
    pub bomb: Option<SelectedBombDiagnostic>,
    pub command_phase: Option<CommandPhase>,
}

impl SelectedProgramDiagnostic {
    pub(super) fn fresh_for(
        observation: &Observation,
        proposal: Proposal,
        program: OwnProgram,
        branches: &[BranchResult],
        continuation: Option<EscapeContinuation>,
        owner: EntityId,
    ) -> Result<Self, NoPlan> {
        let requested = matches!(program, OwnProgram::Plant(_) | OwnProgram::BentPlant(_))
            .then(|| {
                proposal
                    .execution_tick
                    .0
                    .checked_add(
                        crate::cpu::rules_config(observation)
                            .ok_or(NoPlan::UnsupportedScene)?
                            .bomb_fuse_ticks(),
                    )
                    .map(Tick)
                    .ok_or(NoPlan::UnsupportedScene)
            })
            .transpose()?;
        Ok(Self::fresh(
            proposal,
            program,
            branches,
            continuation,
            owner,
            requested,
        ))
    }

    pub(super) fn fresh(
        proposal: Proposal,
        program: OwnProgram,
        _branches: &[BranchResult],
        continuation: Option<EscapeContinuation>,
        owner: EntityId,
        requested_detonation: Option<Tick>,
    ) -> Self {
        let (kind, root, turn, switch_at, end_at, retire_at, bomb) = match program {
            OwnProgram::Move(direction) => (
                SelectionKind::ProjectedMove,
                Some(direction),
                None,
                None,
                None,
                None,
                None,
            ),
            OwnProgram::BentMove(bend) => (
                SelectionKind::ProjectedMove,
                Some(bend.root),
                Some(bend.turn),
                proposal
                    .execution_tick
                    .0
                    .checked_add(u64::from(bend.switch_offset))
                    .map(Tick),
                proposal
                    .execution_tick
                    .0
                    .checked_add(u64::from(bend.end_offset))
                    .map(Tick),
                None,
                None,
            ),
            OwnProgram::Plant(direction) => (
                SelectionKind::FreshTimedPlant,
                Some(direction),
                None,
                None,
                None,
                None,
                Some(SelectedBombDiagnostic {
                    owner,
                    cell: None,
                    range: None,
                    placed_at: proposal.execution_tick,
                    confirmed_id: None,
                    requested_detonation,
                    expected_detonation: None,
                }),
            ),
            OwnProgram::BentPlant(bend) => {
                let bound = continuation.expect("bent selected programs are bound");
                (
                    SelectionKind::FreshTimedPlant,
                    Some(bend.root),
                    Some(bend.turn),
                    Some(bound.switch_at),
                    Some(bound.end_at),
                    Some(bound.retire_at),
                    Some(SelectedBombDiagnostic {
                        owner: bound.owner,
                        cell: Some(bound.bomb_cell),
                        range: Some(bound.bomb_range),
                        placed_at: bound.placed_at,
                        confirmed_id: bound.observed_bomb,
                        requested_detonation,
                        expected_detonation: bound.expected_detonation.or(requested_detonation),
                    }),
                )
            }
        };
        Self {
            kind,
            execution_tick: proposal.execution_tick,
            movement: proposal.intent.movement,
            manual: proposal.intent.manual,
            root,
            turn,
            switch_at,
            end_at,
            retire_at,
            bomb,
            command_phase: root.map(|_| {
                if matches!(program, OwnProgram::BentMove(bend) if bend.switch_offset == 0) {
                    CommandPhase::Turn
                } else {
                    CommandPhase::Root
                }
            }),
        }
    }

    pub(super) fn observed(
        proposal: Proposal,
        continuation: EscapeContinuation,
        confirmed_id: Option<EntityId>,
    ) -> Self {
        Self::continuation(
            SelectionKind::ObservedRecovery,
            proposal,
            continuation,
            confirmed_id.map(|id| SelectedBombDiagnostic {
                owner: continuation.owner,
                cell: Some(continuation.bomb_cell),
                range: Some(continuation.bomb_range),
                placed_at: continuation.placed_at,
                confirmed_id: Some(id),
                requested_detonation: None,
                expected_detonation: continuation.expected_detonation,
            }),
        )
    }

    pub(super) fn retained(
        proposal: Proposal,
        continuation: EscapeContinuation,
        requested_detonation: Option<Tick>,
    ) -> Self {
        let expected_detonation = if continuation.placed_at == continuation.started_at {
            continuation.expected_detonation.or(requested_detonation)
        } else {
            continuation.expected_detonation
        };
        Self::continuation(
            SelectionKind::RetainedEscape,
            proposal,
            continuation,
            Some(SelectedBombDiagnostic {
                owner: continuation.owner,
                cell: Some(continuation.bomb_cell),
                range: Some(continuation.bomb_range),
                placed_at: continuation.placed_at,
                confirmed_id: continuation.observed_bomb,
                requested_detonation,
                expected_detonation,
            }),
        )
    }

    fn continuation(
        kind: SelectionKind,
        proposal: Proposal,
        continuation: EscapeContinuation,
        bomb: Option<SelectedBombDiagnostic>,
    ) -> Self {
        Self {
            kind,
            execution_tick: proposal.execution_tick,
            movement: proposal.intent.movement,
            manual: proposal.intent.manual,
            root: Some(continuation.root),
            turn: Some(continuation.turn),
            switch_at: Some(continuation.switch_at),
            end_at: Some(continuation.end_at),
            retire_at: Some(continuation.retire_at),
            bomb,
            command_phase: Some(command_phase(continuation, proposal.execution_tick)),
        }
    }
}

pub(super) fn requested_detonation(
    observation: &Observation,
    continuation: EscapeContinuation,
) -> Option<Tick> {
    (continuation.placed_at == continuation.started_at).then(|| {
        continuation
            .placed_at
            .0
            .checked_add(crate::cpu::rules_config(observation)?.bomb_fuse_ticks())
            .map(Tick)
    })?
}

fn command_phase(continuation: EscapeContinuation, tick: Tick) -> CommandPhase {
    if tick < continuation.switch_at {
        CommandPhase::Root
    } else if tick < continuation.end_at {
        CommandPhase::Turn
    } else {
        CommandPhase::StopTail
    }
}
