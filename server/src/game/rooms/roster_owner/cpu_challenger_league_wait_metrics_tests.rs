use grenadiers_core::{
    cpu::{
        Intent, MovementIntent, WorldId,
        experimental::{
            CommandPhase, Diagnostics, RenewalDiagnostic, SelectedProgramDiagnostic, SelectionKind,
        },
    },
    game::{Direction, EntityId, Position, SeatId, Tick},
};

use super::super::super::driver::wait_witness::{MovementReceipt, WaitWitness, WaitWitnessSource};
use super::super::{ControllerDecision, ControllerProposal, ControllerRefusal};
use super::{
    search_side::retained_wait_authority,
    wait_metrics::{ActorEnd, ActorStart, FiniteWaitMetrics},
};

const WORLD: WorldId = WorldId {
    room_instance: 7,
    physical_round: 3,
};

fn start(alive: bool, frozen: bool) -> ActorStart {
    ActorStart {
        id: EntityId(11),
        seat: SeatId::One,
        position: Position { x: 100, y: 200 },
        alive,
        frozen,
    }
}

fn end(position: Position, alive: bool) -> ActorEnd {
    ActorEnd {
        id: EntityId(11),
        position,
        alive,
    }
}

fn receipt(id: u64, movement: MovementIntent) -> MovementReceipt {
    MovementReceipt {
        id,
        seat: SeatId::One,
        world: WORLD,
        command_epoch: 3,
        admission_tick: Tick(40),
        movement,
    }
}

fn witness(receipt: MovementReceipt, source: WaitWitnessSource) -> WaitWitness {
    WaitWitness {
        seat: receipt.seat,
        world: receipt.world,
        command_epoch: receipt.command_epoch,
        movement_receipt: receipt.id,
        admission_tick: receipt.admission_tick,
        first_update: Tick(41),
        last_update: Tick(43),
        validated_at: Tick(40),
        source,
    }
}

#[test]
fn directional_block_is_non_exempt_stationary_and_extends_the_span() {
    let mut metrics = FiniteWaitMetrics::default();
    let movement = receipt(1, MovementIntent::Direction(Direction::East));

    metrics.observe(
        start(true, false),
        end(start(true, false).position, true),
        Some(movement),
        None,
        Tick(41),
    );
    metrics.observe(
        start(true, false),
        end(start(true, false).position, true),
        Some(movement),
        None,
        Tick(42),
    );

    assert_eq!(metrics.controllable_updates, 2);
    assert_eq!(metrics.known_directional_updates, 2);
    assert_eq!(metrics.non_exempt_stationary_updates, 2);
    assert_eq!(metrics.current_non_exempt_stationary_span, 2);
    assert_eq!(metrics.longest_non_exempt_stationary_span, 2);
}

#[test]
fn witnessed_stop_and_unknown_stop_are_counted_separately() {
    let mut metrics = FiniteWaitMetrics::default();
    let stop = receipt(4, MovementIntent::Stop);

    metrics.observe(
        start(true, false),
        end(start(true, false).position, true),
        Some(stop),
        Some(witness(stop, WaitWitnessSource::CertifiedRoute)),
        Tick(42),
    );
    metrics.observe(
        start(true, false),
        end(start(true, false).position, true),
        Some(stop),
        None,
        Tick(44),
    );

    assert_eq!(metrics.witnessed_wait_updates, 1);
    assert_eq!(metrics.witnessed_stationary_updates, 1);
    assert_eq!(metrics.sources.certified_route, 1);
    assert_eq!(metrics.unknown_wait_updates, 1);
    assert_eq!(metrics.unknown_stationary_updates, 1);
    assert_eq!(metrics.current_non_exempt_stationary_span, 0);
}

#[test]
fn replacement_or_expired_witness_does_not_exempt_a_stop() {
    let mut metrics = FiniteWaitMetrics::default();
    let current = receipt(8, MovementIntent::Stop);
    let replaced = receipt(7, MovementIntent::Stop);

    metrics.observe(
        start(true, false),
        end(start(true, false).position, true),
        Some(current),
        Some(witness(replaced, WaitWitnessSource::ContinuationGrant)),
        Tick(42),
    );
    metrics.observe(
        start(true, false),
        end(start(true, false).position, true),
        Some(current),
        Some(witness(current, WaitWitnessSource::CertifiedPulse)),
        Tick(44),
    );

    assert_eq!(metrics.witnessed_wait_updates, 0);
    assert_eq!(metrics.unknown_wait_updates, 2);
    assert_eq!(metrics.unknown_stationary_updates, 2);
}

#[test]
fn missing_receipt_is_unknown_and_breaks_a_non_exempt_span() {
    let mut metrics = FiniteWaitMetrics::default();
    let moving = receipt(1, MovementIntent::Direction(Direction::North));
    metrics.observe(
        start(true, false),
        end(start(true, false).position, true),
        Some(moving),
        None,
        Tick(41),
    );

    metrics.observe(
        start(true, false),
        end(start(true, false).position, true),
        None,
        None,
        Tick(42),
    );

    assert_eq!(metrics.unknown_wait_updates, 1);
    assert_eq!(metrics.unknown_stationary_updates, 1);
    assert_eq!(metrics.current_non_exempt_stationary_span, 0);
    assert_eq!(metrics.longest_non_exempt_stationary_span, 1);
}

#[test]
fn dead_and_next_update_frozen_starts_are_excluded() {
    let mut metrics = FiniteWaitMetrics::default();
    metrics.observe(
        start(false, false),
        end(start(false, false).position, false),
        None,
        None,
        Tick(41),
    );
    metrics.observe(
        start(true, true),
        end(start(true, true).position, true),
        None,
        None,
        Tick(42),
    );

    assert_eq!(metrics.dead_at_start_updates, 1);
    assert_eq!(metrics.frozen_at_start_updates, 1);
    assert_eq!(metrics.controllable_updates, 0);
}

#[test]
fn update_ending_in_death_remains_in_the_controllable_denominator() {
    let mut metrics = FiniteWaitMetrics::default();
    let moving = receipt(1, MovementIntent::Direction(Direction::West));

    metrics.observe(
        start(true, false),
        end(Position { x: 90, y: 200 }, false),
        Some(moving),
        None,
        Tick(41),
    );

    assert_eq!(metrics.controllable_updates, 1);
    assert_eq!(metrics.known_directional_updates, 1);
    assert_eq!(metrics.non_exempt_stationary_updates, 0);
}

#[test]
fn each_witness_source_has_an_independent_bounded_counter() {
    let mut metrics = FiniteWaitMetrics::default();
    for (id, source) in [
        (1, WaitWitnessSource::SearchRetainedTail),
        (2, WaitWitnessSource::CertifiedRoute),
        (3, WaitWitnessSource::CertifiedPulse),
        (4, WaitWitnessSource::ContinuationGrant),
    ] {
        let stop = receipt(id, MovementIntent::Stop);
        metrics.observe(
            start(true, false),
            end(start(true, false).position, true),
            Some(stop),
            Some(witness(stop, source)),
            Tick(42),
        );
    }

    assert_eq!(metrics.sources.search_retained_tail, 1);
    assert_eq!(metrics.sources.certified_route, 1);
    assert_eq!(metrics.sources.certified_pulse, 1);
    assert_eq!(metrics.sources.continuation_grant, 1);
}

fn search_diagnostics(kind: SelectionKind) -> Diagnostics {
    Diagnostics {
        renewal: RenewalDiagnostic::Accepted,
        selected: Some(SelectedProgramDiagnostic {
            kind,
            execution_tick: Tick(41),
            movement: MovementIntent::Stop,
            manual: None,
            root: Some(Direction::East),
            turn: Some(Direction::North),
            switch_at: Some(Tick(38)),
            end_at: Some(Tick(40)),
            retire_at: Some(Tick(45)),
            bomb: None,
            command_phase: Some(CommandPhase::StopTail),
        }),
        ..Diagnostics::default()
    }
}

#[test]
fn accepted_retained_search_stop_is_bounded_by_hold_and_retirement() {
    let authority = retained_wait_authority(
        ControllerDecision::Proposal(ControllerProposal {
            intent: Intent::STOP,
            hold_updates: 3,
        }),
        Some(search_diagnostics(SelectionKind::RetainedEscape)),
        receipt(9, MovementIntent::Stop),
        Tick(40),
    )
    .expect("retained Stop authority");

    assert_eq!(authority.first_update, Tick(41));
    assert_eq!(authority.last_update, Tick(43));
    assert_eq!(authority.validated_at, Tick(40));
}

#[test]
fn accepted_search_renewal_replaced_by_a_fresh_plant_is_not_a_wait_witness() {
    let authority = retained_wait_authority(
        ControllerDecision::Proposal(ControllerProposal {
            intent: Intent::STOP,
            hold_updates: 3,
        }),
        Some(search_diagnostics(SelectionKind::FreshTimedPlant)),
        receipt(10, MovementIntent::Stop),
        Tick(40),
    );

    assert_eq!(authority, None);
}

#[test]
fn search_refusal_fallback_stop_is_not_a_wait_witness() {
    let authority = retained_wait_authority(
        ControllerDecision::Refusal(ControllerRefusal::WorkExhausted),
        Some(search_diagnostics(SelectionKind::RetainedEscape)),
        receipt(11, MovementIntent::Stop),
        Tick(40),
    );

    assert_eq!(authority, None);
}
