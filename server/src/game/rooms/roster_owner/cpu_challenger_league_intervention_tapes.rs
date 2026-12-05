use grenadiers_core::{
    cpu::{MovementIntent, Observation, ObservedActor, VisibleActor},
    game::{CellId, Direction, Position, Terrain},
};

use super::intervention::{MovementSegment, MovementTape};

const CARDINALS: [Direction; 4] = [
    Direction::North,
    Direction::East,
    Direction::South,
    Direction::West,
];
const CARDINAL_HOLD_UPDATES: u16 = 60;
const MAX_JUNCTION_DISTANCE: u16 = 3;
const MOVEMENT_CADENCE: u64 = 3;
const RESIDUAL_MAX: u64 = 59;
const MAX_TAPES: usize = 21;

/// Freezes the bounded movement proposals from the focal recipient's fair view.
/// These geometry-based proposals are inputs to native validation, not movement
/// certificates.
pub(super) fn generate_intervention_tapes(observation: &Observation) -> Vec<MovementTape> {
    let mut tapes = Vec::with_capacity(MAX_TAPES);
    push_unique(
        &mut tapes,
        "stop".to_owned(),
        vec![segment(0, MovementIntent::Stop)],
    );
    for direction in CARDINALS {
        push_unique(
            &mut tapes,
            format!("{}-60", direction_name(direction)),
            vec![
                segment(0, MovementIntent::Direction(direction)),
                segment(CARDINAL_HOLD_UPDATES, MovementIntent::Stop),
            ],
        );
    }

    let Some(actor) = focal_actor(observation) else {
        return tapes;
    };
    for root in CARDINALS {
        let Some((junction, timings)) = nearest_junction(observation, actor, root) else {
            continue;
        };
        for turn in perpendiculars(root) {
            if !is_open(observation, adjacent(junction, turn)) {
                continue;
            }
            for switch_offset in timings.into_iter().flatten() {
                let end_offset = switch_offset + CARDINAL_HOLD_UPDATES;
                push_unique(
                    &mut tapes,
                    format!(
                        "{}-{}-{switch_offset}",
                        direction_name(root),
                        direction_name(turn)
                    ),
                    vec![
                        segment(0, MovementIntent::Direction(root)),
                        segment(switch_offset, MovementIntent::Direction(turn)),
                        segment(end_offset, MovementIntent::Stop),
                    ],
                );
            }
        }
    }
    debug_assert!(tapes.len() <= MAX_TAPES);
    tapes
}

fn focal_actor(observation: &Observation) -> Option<&VisibleActor> {
    observation
        .parts()
        .actors
        .iter()
        .find_map(|actor| match actor {
            ObservedActor::Visible(actor) if actor.seat == observation.parts().recipient => {
                Some(actor)
            }
            ObservedActor::Visible(_) | ObservedActor::Hidden { .. } => None,
        })
}

fn nearest_junction(
    observation: &Observation,
    actor: &VisibleActor,
    root: Direction,
) -> Option<(CellId, [Option<u16>; 2])> {
    let origin = actor.position.cell()?;
    let mut cell = origin;
    for distance in 0..=MAX_JUNCTION_DISTANCE {
        if distance > 0 && !is_open(observation, Some(cell)) {
            return None;
        }
        if perpendiculars(root)
            .into_iter()
            .any(|turn| is_open(observation, adjacent(cell, turn)))
        {
            let timings = cadence_timings(actor, cell, root);
            if timings.iter().any(Option::is_some) {
                return Some((cell, timings));
            }
        }
        cell = adjacent(cell, root)?;
    }
    None
}

fn cadence_timings(actor: &VisibleActor, junction: CellId, root: Direction) -> [Option<u16>; 2] {
    let target = Position::center(junction);
    let start = root_coordinate(actor.position, root);
    let target = root_coordinate(target, root);
    let distance = u64::from(start.abs_diff(target));
    if distance == 0 {
        return [Some(0), None];
    }
    if !is_ahead(start, target, root) {
        return [None, None];
    }

    let speed = u64::from(actor.speed.units_per_second());
    let scaled_distance = distance.saturating_mul(60);
    // The fair view hides the physical movement residual. Bound the complete
    // native 0..=59 range, round to integer updates, then to cadence.
    let earliest = scaled_distance.saturating_sub(RESIDUAL_MAX).div_ceil(speed);
    let latest = scaled_distance.div_ceil(speed);
    let floor = earliest / MOVEMENT_CADENCE * MOVEMENT_CADENCE;
    let ceil = latest.div_ceil(MOVEMENT_CADENCE) * MOVEMENT_CADENCE;
    let mut timings = [bounded_timing(floor), bounded_timing(ceil)];
    if timings[0] == timings[1] {
        timings[1] = None;
    }
    timings
}

fn bounded_timing(value: u64) -> Option<u16> {
    (value <= u64::from(CARDINAL_HOLD_UPDATES))
        .then_some(value)
        .and_then(|value| u16::try_from(value).ok())
}

fn push_unique(tapes: &mut Vec<MovementTape>, label: String, segments: Vec<MovementSegment>) {
    let segments = normalize(segments);
    if tapes.iter().any(|tape| tape.segments == segments) {
        return;
    }
    if tapes.len() < MAX_TAPES {
        tapes.push(MovementTape { label, segments });
    }
}

fn normalize(segments: Vec<MovementSegment>) -> Vec<MovementSegment> {
    let mut normalized: Vec<MovementSegment> = Vec::with_capacity(segments.len());
    for segment in segments {
        if normalized
            .last()
            .is_some_and(|previous| previous.switch_offset == segment.switch_offset)
        {
            normalized.pop();
        }
        if normalized
            .last()
            .is_some_and(|previous| previous.movement == segment.movement)
        {
            continue;
        }
        normalized.push(segment);
    }
    normalized
}

const fn segment(switch_offset: u16, movement: MovementIntent) -> MovementSegment {
    MovementSegment {
        switch_offset,
        movement,
    }
}

fn is_open(observation: &Observation, cell: Option<CellId>) -> bool {
    let Some(cell) = cell else {
        return false;
    };
    observation
        .parts()
        .arena
        .index(cell)
        .and_then(|index| observation.parts().arena.terrain.get(index))
        == Some(&Terrain::Floor)
        && !observation.parts().arena.blocks.contains(&cell)
}

fn adjacent(cell: CellId, direction: Direction) -> Option<CellId> {
    match direction {
        Direction::North => Some(CellId::new(cell.column, cell.row.checked_sub(1)?)),
        Direction::East => Some(CellId::new(cell.column.checked_add(1)?, cell.row)),
        Direction::South => Some(CellId::new(cell.column, cell.row.checked_add(1)?)),
        Direction::West => Some(CellId::new(cell.column.checked_sub(1)?, cell.row)),
    }
}

const fn perpendiculars(direction: Direction) -> [Direction; 2] {
    match direction {
        Direction::North => [Direction::West, Direction::East],
        Direction::East => [Direction::North, Direction::South],
        Direction::South => [Direction::East, Direction::West],
        Direction::West => [Direction::South, Direction::North],
    }
}

const fn root_coordinate(position: Position, direction: Direction) -> i32 {
    match direction {
        Direction::North | Direction::South => position.y,
        Direction::East | Direction::West => position.x,
    }
}

const fn is_ahead(start: i32, target: i32, direction: Direction) -> bool {
    match direction {
        Direction::North | Direction::West => target < start,
        Direction::East | Direction::South => target > start,
    }
}

const fn direction_name(direction: Direction) -> &'static str {
    match direction {
        Direction::North => "north",
        Direction::East => "east",
        Direction::South => "south",
        Direction::West => "west",
    }
}
