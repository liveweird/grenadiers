use crate::cpu::{ManualIntent, MovementIntent, WorkBudget};
use crate::game::{CellId, Direction, EntityId, Tick};

use super::diagnostics::SelectedProgramDiagnostic;
use super::navigation::StrategicGoal;
use super::program::{BendProgram, OwnProgram};
use super::rollout::BranchResult;
use super::tests::{confirmed_history, observation};
use super::{
    CommandPhase, Diagnostics, EscapeContinuation, NoPlan, Proposal, RenewalDiagnostic,
    SelectionKind, TacticalScene, decide,
};

#[test]
fn selected_fresh_program_matches_the_winning_proposal() {
    let observed = observation(12);
    let decision = decide(
        &observed,
        &confirmed_history(&observed),
        Tick(13),
        &mut WorkBudget::new(65_536),
    );
    let proposal = decision
        .proposal
        .expect("open arena has a selected program");
    let selected = decision
        .diagnostics
        .selected
        .expect("successful search reports its selected program");

    assert_eq!(selected.kind, SelectionKind::FreshTimedPlant);
    assert_eq!(selected.execution_tick, proposal.execution_tick);
    assert_eq!(selected.movement, proposal.intent.movement);
    assert_eq!(selected.manual, Some(ManualIntent::Bomb));
    assert_eq!(selected.command_phase, Some(CommandPhase::Root));
    assert_eq!(
        decision.diagnostics.renewal,
        RenewalDiagnostic::NotAttempted
    );
    assert!(matches!(selected.movement, MovementIntent::Direction(_)));
    assert_ne!(
        selected.root,
        Some(Direction::West),
        "the winning snapshot must not be overwritten by the last attempted root"
    );
}

#[test]
fn divergent_plain_plant_branches_publish_only_known_partial_bomb_facts() {
    let proposal = plant_proposal(Tick(13), Direction::East);
    let mut branches = [branch(Tick(193)); 2];
    branches[1].own_bomb_cell = Some(CellId::new(8, 7));
    branches[1].own_bomb_range = Some(3);
    let selected = SelectedProgramDiagnostic::fresh(
        proposal,
        OwnProgram::Plant(Direction::East),
        &branches,
        None,
        EntityId(2),
        Some(Tick(193)),
    );
    let bomb = selected
        .bomb
        .expect("partial plain plant facts are available");

    assert_eq!(bomb.owner, EntityId(2));
    assert_eq!(bomb.placed_at, Tick(13));
    assert_eq!(bomb.cell, None);
    assert_eq!(bomb.range, None);
    assert_eq!(bomb.requested_detonation, Some(Tick(193)));
    assert_eq!(bomb.expected_detonation, None);
    assert_eq!(selected.switch_at, None);
    assert_eq!(selected.end_at, None);
}

#[test]
fn bound_plant_reports_canonical_and_early_expected_timing_from_binding() {
    for (bound, expected) in [(None, Tick(193)), (Some(Tick(180)), Tick(180))] {
        let continuation = continuation(bound);
        let selected = SelectedProgramDiagnostic::fresh(
            plant_proposal(Tick(13), Direction::West),
            OwnProgram::BentPlant(BendProgram {
                root: Direction::West,
                turn: Direction::North,
                switch_offset: 20,
                end_offset: 60,
            }),
            &[branch(expected)],
            Some(continuation),
            EntityId(2),
            Some(Tick(193)),
        );
        let bomb = selected.bomb.expect("bound plant facts");

        assert_eq!(bomb.cell, Some(CellId::new(7, 7)));
        assert_eq!(bomb.range, Some(2));
        assert_eq!(bomb.requested_detonation, Some(Tick(193)));
        assert_eq!(bomb.expected_detonation, Some(expected));
    }
}

#[test]
fn retained_command_phase_uses_command_tick_boundaries() {
    let continuation = continuation(None);
    for (tick, movement, phase) in [
        (
            Tick(32),
            MovementIntent::Direction(Direction::West),
            CommandPhase::Root,
        ),
        (
            Tick(33),
            MovementIntent::Direction(Direction::North),
            CommandPhase::Turn,
        ),
        (Tick(73), MovementIntent::Stop, CommandPhase::StopTail),
    ] {
        let proposal = Proposal {
            intent: crate::cpu::Intent {
                movement,
                manual: None,
            },
            hold_ticks: 3,
            execution_tick: tick,
        };
        let selected = SelectedProgramDiagnostic::retained(proposal, continuation, Some(Tick(193)));
        assert_eq!(selected.command_phase, Some(phase));
    }
}

#[test]
fn observed_recovery_does_not_claim_a_new_own_plant() {
    let mut continuation = continuation(Some(Tick(180)));
    continuation.owner = EntityId(1);
    continuation.placed_at = Tick(1);
    continuation.started_at = Tick(13);
    continuation.observed_bomb = Some(EntityId(40));
    let proposal = Proposal {
        intent: crate::cpu::Intent::moving(Direction::West),
        hold_ticks: 3,
        execution_tick: Tick(13),
    };
    let selected =
        SelectedProgramDiagnostic::observed(proposal, continuation, continuation.observed_bomb);
    let bomb = selected.bomb.expect("observed bomb provenance");

    assert_eq!(selected.kind, SelectionKind::ObservedRecovery);
    assert_eq!(selected.manual, None);
    assert_eq!(bomb.confirmed_id, Some(EntityId(40)));
    assert_eq!(bomb.cell, Some(CellId::new(7, 7)));
    assert_eq!(bomb.range, Some(2));
    assert_eq!(bomb.requested_detonation, None);
    assert_eq!(bomb.expected_detonation, Some(Tick(180)));
}

#[test]
fn failed_revalidation_reports_the_actual_refusal_and_no_selection() {
    let observed = super::occupied_search_tests::occupied();
    let mut setup = WorkBudget::new(65_536);
    let scene = TacticalScene::new(&observed, &confirmed_history(&observed), &mut setup).unwrap();
    let goal = StrategicGoal::select(&observed, &scene, &mut setup).unwrap();
    let continuation = super::foreign_recovery::search_observed(
        &observed,
        &scene,
        Tick(13),
        goal,
        &mut setup,
        &mut Diagnostics::default(),
    )
    .unwrap()
    .continuation
    .unwrap();

    let (proposal, retained, diagnostics) = super::search::search(
        &observed,
        &scene,
        Tick(13),
        Some(continuation),
        &mut WorkBudget::new(0),
    );

    assert_eq!(proposal, Err(NoPlan::WorkExhausted));
    assert_eq!(retained, Some(continuation));
    assert_eq!(
        diagnostics.renewal,
        RenewalDiagnostic::Refused(NoPlan::WorkExhausted)
    );
    assert_eq!(diagnostics.selected, None);
}

fn plant_proposal(execution_tick: Tick, direction: Direction) -> Proposal {
    Proposal {
        intent: crate::cpu::Intent::moving(direction).with_manual(ManualIntent::Bomb),
        hold_ticks: 3,
        execution_tick,
    }
}

fn continuation(expected_detonation: Option<Tick>) -> EscapeContinuation {
    EscapeContinuation {
        owner: EntityId(2),
        bomb_cell: CellId::new(7, 7),
        bomb_range: 2,
        placed_at: Tick(13),
        started_at: Tick(13),
        root: Direction::West,
        turn: Direction::North,
        switch_at: Tick(33),
        end_at: Tick(73),
        retire_at: Tick(223),
        expected_detonation,
        observed_bomb: None,
        speed: crate::game::SpeedLevel::Base,
        initial_residual: 0,
    }
}

fn branch(detonation: Tick) -> BranchResult {
    BranchResult {
        win: false,
        own_demolition: 0,
        own_upgrade: 0,
        own_bomb_cell: Some(CellId::new(7, 7)),
        own_bomb_range: Some(2),
        own_bomb_detonation: Some(detonation),
        own_speed_changed_during_escape: false,
        own_committed_endpoint: crate::game::Position::center(CellId::new(7, 7)),
        own_endpoint: crate::game::Position::center(CellId::new(7, 7)),
        rival_endpoint: crate::game::Position::center(CellId::new(1, 1)),
    }
}

#[test]
fn unsupported_decision_has_no_stale_selection_or_invented_renewal_reason() {
    let observed = observation(12);
    let decision = decide(
        &observed,
        &confirmed_history(&observed),
        Tick(12),
        &mut WorkBudget::new(65_536),
    );

    assert!(decision.proposal.is_err());
    assert_eq!(decision.diagnostics.selected, None);
    assert_eq!(
        decision.diagnostics.renewal,
        RenewalDiagnostic::NotAttempted
    );
}
