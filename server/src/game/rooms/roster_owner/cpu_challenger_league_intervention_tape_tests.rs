use std::collections::BTreeSet;

use grenadiers_core::{
    cpu::{BombKnowledge, MovementIntent},
    game::{CellId, Position, SpeedLevel},
};

use super::{
    intervention_tapes::generate_intervention_tapes,
    intervention_test_support::{observation, rebuild},
};

#[test]
fn frozen_tape_family_is_ordered_bounded_and_semantically_unique() {
    let observed = observation(Position::center(CellId::new(7, 7)), SpeedLevel::Base);
    let tapes = generate_intervention_tapes(&observed);

    assert_eq!(
        tapes
            .iter()
            .take(5)
            .map(|tape| tape.label.as_str())
            .collect::<Vec<_>>(),
        vec!["stop", "north-60", "east-60", "south-60", "west-60"]
    );
    assert!(tapes.len() <= 21);
    assert!(tapes.iter().all(|tape| {
        tape.segments.len() <= 3
            && tape
                .segments
                .windows(2)
                .all(|pair| pair[0].switch_offset < pair[1].switch_offset)
            && tape.segments.last().is_some_and(|segment| {
                segment.movement == MovementIntent::Stop && segment.switch_offset <= 120
            })
    }));
    let semantics = tapes
        .iter()
        .map(|tape| format!("{:?}", tape.segments))
        .collect::<BTreeSet<_>>();
    assert_eq!(semantics.len(), tapes.len());
}

#[test]
fn current_junction_zero_bends_canonicalize_to_straight_tapes() {
    let observed = observation(Position::center(CellId::new(7, 7)), SpeedLevel::Base);
    let tapes = generate_intervention_tapes(&observed);

    assert_eq!(tapes.len(), 5);
    assert!(tapes.iter().all(|tape| !tape.label.contains("-0")));
}

#[test]
fn nearest_public_junction_uses_residual_bound_cadence_floor_and_ceil() {
    let observed = observation(Position::center(CellId::new(7, 7)), SpeedLevel::Base);
    let mut parts = observed.into_parts();
    parts.arena.blocks.extend([
        CellId::new(6, 7),
        CellId::new(8, 7),
        CellId::new(6, 6),
        CellId::new(8, 6),
    ]);
    let tapes = generate_intervention_tapes(&rebuild(parts));
    let north = tapes
        .iter()
        .filter(|tape| tape.label.starts_with("north-"))
        .skip(1)
        .collect::<Vec<_>>();

    assert_eq!(
        north
            .iter()
            .map(|tape| tape.segments[1].switch_offset)
            .collect::<Vec<_>>(),
        vec![39, 42, 39, 42]
    );
    assert!(
        north
            .iter()
            .all(|tape| { tape.segments[2].switch_offset == tape.segments[1].switch_offset + 60 })
    );
}

#[test]
fn residual_bound_rounds_integer_arrival_before_cadence_floor() {
    let center = Position::center(CellId::new(7, 7));
    let observed = observation(
        Position {
            x: center.x,
            y: center.y - 51,
        },
        SpeedLevel::Base,
    );
    let mut parts = observed.into_parts();
    parts.arena.blocks.extend([
        CellId::new(6, 7),
        CellId::new(8, 7),
        CellId::new(6, 6),
        CellId::new(8, 6),
    ]);
    let tapes = generate_intervention_tapes(&rebuild(parts));
    let north_west = tapes
        .iter()
        .filter(|tape| tape.label.starts_with("north-west-"))
        .map(|tape| tape.segments[1].switch_offset)
        .collect::<Vec<_>>();

    // The 1,997-unit distance has earliest integer arrival 39 for every
    // declared residual. Flooring the fractional arrival first would invent 36.
    assert_eq!(north_west, vec![39, 42]);
}

#[test]
fn blocked_first_corridor_cell_prevents_a_farther_junction_proposal() {
    let observed = observation(Position::center(CellId::new(7, 7)), SpeedLevel::Base);
    let mut parts = observed.into_parts();
    parts
        .arena
        .blocks
        .extend([CellId::new(6, 7), CellId::new(8, 7), CellId::new(7, 6)]);
    let tapes = generate_intervention_tapes(&rebuild(parts));

    assert!(tapes.iter().all(
        |tape| !tape.label.starts_with("north-west-") && !tape.label.starts_with("north-east-")
    ));
}

#[test]
fn non_geometry_public_facts_do_not_change_the_frozen_tapes() {
    let observed = observation(
        Position {
            x: Position::center(CellId::new(7, 7)).x,
            y: Position::center(CellId::new(7, 7)).y + 113,
        },
        SpeedLevel::One,
    );
    let expected = generate_intervention_tapes(&observed);
    let changed = observed
        .map_parts(|parts| parts.bombs = BombKnowledge::Unavailable)
        .unwrap();

    assert_eq!(generate_intervention_tapes(&changed), expected);
    assert!(expected.len() > 5, "fixture must exercise approach turns");
}
