use crate::cpu::WorkBudget;
use crate::game::{CellId, Position};

use super::navigation::TerrainField;
use super::tests::observation;

#[test]
fn terrain_cost_rewards_fractional_progress_toward_the_next_waypoint() {
    let observed = observation(12);
    let field = TerrainField::new(
        &observed,
        Position::center(CellId::new(2, 1)),
        &mut WorkBudget::new(2_000),
    )
    .unwrap();
    let start = Position { x: 1_536, y: 1_344 };
    let east = Position {
        x: start.x + 64,
        ..start
    };
    let north = Position {
        y: start.y - 64,
        ..start
    };
    assert!(field.cost(east) < field.cost(start));
    assert!(field.cost(north) > field.cost(start));
}
