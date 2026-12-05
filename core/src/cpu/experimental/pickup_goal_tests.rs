use crate::cpu::{ObservedActor, ObservedPickup, WorkBudget};
use crate::game::{CellId, PickupKind, Position, SpeedLevel, Terrain};

use super::navigation::StrategicGoal;
use super::scene::TacticalScene;
use super::tests::{confirmed_history, observation, rebuild};
use super::{NoPlan, Objective};

#[test]
fn each_useful_basic_upgrade_precedes_a_reachable_rival() {
    for (kind, configure) in [
        (
            PickupKind::BombCapacity,
            configure_capacity_below_cap as fn(&mut crate::cpu::VisibleActor),
        ),
        (PickupKind::BlastRange, configure_range_below_cap),
        (PickupKind::MovementSpeed, configure_speed_below_cap),
    ] {
        let mut parts = observation(12).into_parts();
        configure(own_actor(&mut parts));
        let cell = CellId::new(6, 7);
        parts.pickups.push(ObservedPickup { cell, kind });
        let goal = select(rebuild(parts), 2_000).unwrap();

        assert_eq!(goal.objective, Objective::Pickup, "{kind:?}");
        assert_eq!(goal.target, Some(Position::center(cell)), "{kind:?}");
        assert!(goal.rival_reachable, "{kind:?}");
    }
}

#[test]
fn capped_basic_upgrades_leave_the_reachable_rival_as_goal() {
    let mut parts = observation(12).into_parts();
    let own = own_actor(&mut parts);
    own.bomb_capacity = 8;
    own.bomb_range = 8;
    own.speed = SpeedLevel::Four;
    parts.pickups.extend([
        ObservedPickup {
            cell: CellId::new(6, 7),
            kind: PickupKind::BombCapacity,
        },
        ObservedPickup {
            cell: CellId::new(7, 6),
            kind: PickupKind::BlastRange,
        },
        ObservedPickup {
            cell: CellId::new(8, 7),
            kind: PickupKind::MovementSpeed,
        },
    ]);

    let goal = select(rebuild(parts), 2_000).unwrap();

    assert_eq!(goal.objective, Objective::Rival);
    assert_eq!(goal.target, None);
    assert!(goal.rival_reachable);
}

#[test]
fn blocked_and_geometrically_unreachable_upgrades_do_not_mask_a_reachable_rival() {
    let mut parts = observation(12).into_parts();
    parts.arena.blocks.push(CellId::new(6, 7));
    parts.pickups.push(ObservedPickup {
        cell: CellId::new(6, 7),
        kind: PickupKind::BombCapacity,
    });
    let isolated = CellId::new(3, 3);
    for wall in [
        CellId::new(3, 2),
        CellId::new(2, 3),
        CellId::new(4, 3),
        CellId::new(3, 4),
    ] {
        let index = parts.arena.index(wall).unwrap();
        parts.arena.terrain[index] = Terrain::Wall;
    }
    parts.pickups.push(ObservedPickup {
        cell: isolated,
        kind: PickupKind::BlastRange,
    });

    let goal = select(rebuild(parts), 2_000).unwrap();

    assert_eq!(goal.objective, Objective::Rival);
    assert!(goal.rival_reachable);
}

#[test]
fn equally_near_useful_upgrades_use_cell_order_as_the_tie_breaker() {
    let mut parts = observation(12).into_parts();
    parts.pickups.extend([
        ObservedPickup {
            cell: CellId::new(6, 7),
            kind: PickupKind::MovementSpeed,
        },
        ObservedPickup {
            cell: CellId::new(7, 6),
            kind: PickupKind::MovementSpeed,
        },
    ]);

    let goal = select(rebuild(parts), 2_000).unwrap();

    assert_eq!(goal.objective, Objective::Pickup);
    assert_eq!(goal.target, Some(Position::center(CellId::new(7, 6))));
    assert!(goal.rival_reachable);
}

#[test]
fn pickup_and_actor_scans_are_charged_atomically_before_selection() {
    let mut parts = observation(12).into_parts();
    parts.pickups.push(ObservedPickup {
        cell: CellId::new(6, 7),
        kind: PickupKind::MovementSpeed,
    });
    let observed = rebuild(parts);
    let history = confirmed_history(&observed);
    let scene = TacticalScene::new(&observed, &history, &mut WorkBudget::new(1_000)).unwrap();
    let field_cost = u32::try_from(observed.parts().arena.terrain.len() * 5).unwrap();
    let scan_cost =
        u32::try_from(observed.parts().actors.len() + observed.parts().pickups.len()).unwrap();
    let mut work = WorkBudget::new(field_cost + scan_cost - 1);

    assert_eq!(
        StrategicGoal::select(&observed, &scene, &mut work),
        Err(NoPlan::WorkExhausted)
    );
    assert_eq!(work.spent(), field_cost);
}

#[test]
fn reachable_rival_without_pickups_keeps_the_prior_selection_cost() {
    let observed = observation(12);
    let history = confirmed_history(&observed);
    let scene = TacticalScene::new(&observed, &history, &mut WorkBudget::new(1_000)).unwrap();
    let field_cost = u32::try_from(observed.parts().arena.terrain.len() * 5).unwrap();
    let mut work = WorkBudget::new(field_cost);

    let goal = StrategicGoal::select(&observed, &scene, &mut work).unwrap();

    assert_eq!(goal.objective, Objective::Rival);
    assert!(goal.rival_reachable);
    assert_eq!(work.spent(), field_cost);
}

fn select(observed: crate::cpu::Observation, budget: u32) -> Result<StrategicGoal, NoPlan> {
    let history = confirmed_history(&observed);
    let scene = TacticalScene::new(&observed, &history, &mut WorkBudget::new(1_000)).unwrap();
    StrategicGoal::select(&observed, &scene, &mut WorkBudget::new(budget))
}

fn own_actor(parts: &mut crate::cpu::ObservationParts) -> &mut crate::cpu::VisibleActor {
    parts
        .actors
        .iter_mut()
        .find_map(|actor| match actor {
            ObservedActor::Visible(actor) if actor.seat == parts.recipient => Some(actor),
            _ => None,
        })
        .unwrap()
}

fn configure_capacity_below_cap(actor: &mut crate::cpu::VisibleActor) {
    actor.bomb_capacity = 7;
}

fn configure_range_below_cap(actor: &mut crate::cpu::VisibleActor) {
    actor.bomb_range = 7;
}

fn configure_speed_below_cap(actor: &mut crate::cpu::VisibleActor) {
    actor.speed = SpeedLevel::Three;
}
