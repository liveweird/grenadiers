use grenadiers_core::{
    cpu::Observation,
    game::{Direction, EffectiveSpeed, Position, types::TICKS_PER_SECOND},
};

use super::reactive_scene::Scene;

pub(super) fn centered_for_placement(scene: &Scene, tolerance: u32) -> bool {
    let center = Position::center(scene.origin);
    scene.own.position.x.abs_diff(center.x) <= tolerance
        && scene.own.position.y.abs_diff(center.y) <= tolerance
}

pub(super) fn placement_tolerance(observation: &Observation) -> u32 {
    u32::try_from(
        observation
            .parts()
            .rules
            .settings
            .turn_assist_units()
            .min(64),
    )
    .expect("turn assist is nonnegative")
}

pub(super) fn steering(scene: &Scene, desired: Direction, tolerance: u32) -> (Direction, u64) {
    let same_axis = matches!(
        (scene.own.heading, desired),
        (
            Direction::North | Direction::South,
            Direction::North | Direction::South
        ) | (
            Direction::East | Direction::West,
            Direction::East | Direction::West
        )
    );
    if same_axis {
        return (desired, 0);
    }
    let center = Position::center(scene.origin);
    let (coordinate, target, negative, positive) = match scene.own.heading {
        Direction::North | Direction::South => (
            scene.own.position.y,
            center.y,
            Direction::North,
            Direction::South,
        ),
        Direction::East | Direction::West => (
            scene.own.position.x,
            center.x,
            Direction::West,
            Direction::East,
        ),
    };
    let distance = coordinate.abs_diff(target);
    if distance <= tolerance {
        return (desired, 0);
    }
    let correction = if coordinate > target {
        negative
    } else {
        positive
    };
    let units = u64::from(distance - tolerance);
    let speed = EffectiveSpeed::from_modifiers(scene.own.speed, 0, false);
    let ticks = (units * u64::from(TICKS_PER_SECOND)).div_ceil(u64::from(speed.units_per_second()));
    (correction, ticks)
}
