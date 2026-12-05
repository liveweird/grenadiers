use std::collections::BTreeMap;

use grenadiers_core::{
    cpu::{Intent, ObservedPickup},
    game::{
        ActorInit, Direction, EntityId, PickupKind, Position, RulesConfig, SeatId, SpeedLevel,
        State, StepEventKind, Tick, World, fixed_arena,
    },
};

use super::super::{ControllerDecision, ControllerProposal};
use super::{
    Focal, LeagueCase, ReferenceProfile, diagnostics::Collector, intervention_test_support,
    run_with_diagnostics,
};

#[test]
fn pickup_diagnostics_serialize_public_target_and_actual_collection_facts() {
    let pickup_cell = fixed_arena().spawns()[SeatId::Two.index()];
    let observation =
        intervention_test_support::observation(Position::center(pickup_cell), SpeedLevel::Base)
            .map_parts(|parts| {
                parts.pickups.push(ObservedPickup {
                    cell: pickup_cell,
                    kind: PickupKind::BombCapacity,
                });
            })
            .unwrap();
    let mut collector = Collector::new(1, SeatId::Two);
    collector.decision(
        &observation,
        ControllerDecision::Proposal(ControllerProposal {
            intent: Intent::STOP,
            hold_updates: 3,
        }),
        None,
        None,
    );

    let actors = [SeatId::One, SeatId::Two].map(|seat| ActorInit {
        id: EntityId(seat.index() as u32 + 1),
        seat,
        position: Position::center(fixed_arena().spawns()[seat.index()]),
        heading: Direction::East,
        speed: SpeedLevel::Base,
    });
    let world = World::with_pickups(
        fixed_arena(),
        BTreeMap::new(),
        BTreeMap::new(),
        BTreeMap::from([(pickup_cell, PickupKind::BombCapacity)]),
    )
    .unwrap();
    let observed_tick = observation.parts().tick;
    let mut state =
        State::new_at_tick(RulesConfig::classic_v2(), world, actors, observed_tick).unwrap();
    let report = state.step(&[]).unwrap();
    assert_eq!(report.tick, Tick(observed_tick.0 + 1));
    assert!(report.events.iter().any(|event| {
        matches!(
            event.kind,
            StepEventKind::PickupCollected {
                seat: SeatId::Two,
                cell,
                kind: PickupKind::BombCapacity,
                ..
            } if cell == pickup_cell
        )
    }));
    collector.evaluator_step(&state, &report.events);
    let rows = serde_json::to_value(collector.finish()).unwrap();
    let row = &rows[0];

    assert_eq!(
        row["visiblePickups"],
        serde_json::json!([{
            "cell": {"column": pickup_cell.column, "row": pickup_cell.row},
            "kind": "BombCapacity",
        }])
    );
    let event = row["evaluatorEvents"]
        .as_array()
        .unwrap()
        .iter()
        .find(|event| event["kind"] == "pickupCollected")
        .unwrap();
    assert_eq!(event["pickupSeat"], "Two");
    assert_eq!(
        event["pickupCell"],
        serde_json::json!({"column": pickup_cell.column, "row": pickup_cell.row})
    );
    assert_eq!(event["pickupKind"], "BombCapacity");
}

#[test]
#[ignore = "opt-in map-17 seat-two public pickup-goal progress diagnostic"]
fn selected_map_17_rotated_pickup_progress_emits_bounded_actual_trace() {
    let case = LeagueCase {
        label: "diagnostic-search-map-17-seat-two",
        arena_seed: 17,
        simulation_seed: 101,
        focal_seed: 47,
        reference_seed: 31,
        focal: Focal::Search,
        focal_seat: SeatId::Two,
        reference: ReferenceProfile::Hard70,
    };

    for cap in (240..=super::LEAGUE_UPDATE_CAP).step_by(240) {
        let report = run_with_diagnostics(case, cap, 80).expect("map-17 pickup diagnostic window");
        assert!(report.shadow_exact && report.replay_exact);
        let decisions = report
            .decision_diagnostics
            .as_ref()
            .expect("opt-in decision diagnostics");
        assert!(!decisions.is_empty());
        assert!(decisions.len() <= 80);
        println!(
            "GRENADIERS_CPU_PICKUP_GOAL_TRACE={}",
            serde_json::json!({
                "cap": cap,
                "roundResult": report.round_result,
                "physicalSubsetFingerprint": report.physical_subset_fingerprint,
                "decisionDiagnostics": decisions,
            })
        );
        if report.terminal {
            break;
        }
    }
}
