use grenadiers_core::{
    cpu::{
        ManualIntent, MovementIntent, Observation, WorkBudget,
        forecast::{
            ForecastFailure, ForecastLimits, HypotheticalPlacement, ObservedHazardMemory, forecast,
        },
    },
    game::{BlastKind, CellId, Direction, PickupKind, Tick},
};

use super::super::ControllerProposal;
use super::{
    ControllerRefusal, reactive_alignment,
    reactive_route::{self, Route},
    reactive_scene::Scene,
};

const HOLD_UPDATES: u8 = 3;
const HORIZON: u16 = 224;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PendingPlant {
    pub(super) execution_tick: Tick,
    pub(super) cell: CellId,
}

pub(super) struct Plan {
    pub(super) proposal: ControllerProposal,
    pub(super) escape_goal: Option<RetainedGoal>,
    pub(super) pending_plant: Option<PendingPlant>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct RetainedGoal {
    cell: CellId,
    purpose: GoalPurpose,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GoalPurpose {
    Frontier,
    Refuge,
}

impl RetainedGoal {
    pub(super) const fn refuge(cell: CellId) -> Self {
        Self {
            cell,
            purpose: GoalPurpose::Refuge,
        }
    }

    const fn frontier(cell: CellId) -> Self {
        Self {
            cell,
            purpose: GoalPurpose::Frontier,
        }
    }
}

pub(super) fn decide(
    observation: &Observation,
    memory: &ObservedHazardMemory,
    scene: &Scene,
    retained_goal: Option<RetainedGoal>,
    work: &mut WorkBudget,
) -> Result<Plan, ControllerRefusal> {
    let execution = Tick(
        observation
            .parts()
            .tick
            .0
            .checked_add(1)
            .ok_or(ControllerRefusal::UnsupportedScene)?,
    );
    let hazards = forecast(observation, memory, None, limits(), work).map_err(map_forecast)?;
    if let Some(goal) = retained_goal {
        if goal.cell != scene.origin {
            let route = reactive_route::refuge_preferring(
                observation,
                scene,
                &hazards,
                execution,
                goal.cell,
                work,
            )?
            .ok_or(ControllerRefusal::Strategic)?;
            return Ok(movement(
                observation,
                scene,
                route,
                Some(RetainedGoal {
                    cell: route.goal,
                    purpose: goal.purpose,
                }),
            ));
        }
        let tolerance = reactive_alignment::placement_tolerance(observation);
        let needs_center = match goal.purpose {
            GoalPurpose::Frontier => !reactive_alignment::centered_for_placement(scene, tolerance),
            GoalPurpose::Refuge => {
                !reactive_route::footprint_safe_through(scene, &hazards, execution, work)?
            }
        };
        if needs_center {
            let route =
                reactive_route::center_progress(scene, &hazards, execution, tolerance, work)?
                    .ok_or(ControllerRefusal::Strategic)?;
            return Ok(movement(observation, scene, route, Some(goal)));
        }
        if goal.purpose == GoalPurpose::Refuge && known_hazards_remain(observation) {
            return Ok(movement(
                observation,
                scene,
                Route {
                    first: None,
                    goal: goal.cell,
                },
                Some(goal),
            ));
        }
    }
    if reactive_route::threatened(&hazards, scene.origin, execution, work)? {
        let route = reactive_route::refuge(observation, scene, &hazards, execution, work)?
            .ok_or(ControllerRefusal::Strategic)?;
        return Ok(movement(
            observation,
            scene,
            route,
            Some(RetainedGoal::refuge(route.goal)),
        ));
    }
    if can_plant(observation, scene, work)? && pressure_or_demolition(observation, scene, work)? {
        let tolerance = reactive_alignment::placement_tolerance(observation);
        if !reactive_alignment::centered_for_placement(scene, tolerance) {
            let route =
                reactive_route::center_progress(scene, &hazards, execution, tolerance, work)?
                    .ok_or(ControllerRefusal::Strategic)?;
            return Ok(movement(observation, scene, route, None));
        }
        return plant_escape(observation, memory, scene, execution, work)?
            .ok_or(ControllerRefusal::Strategic);
    }
    let goal = strategic_goal(observation, scene, work)?;
    let route = reactive_route::toward(observation, scene, &hazards, execution, goal, work)?
        .ok_or(ControllerRefusal::Strategic)?;
    Ok(movement(observation, scene, route, None))
}

fn known_hazards_remain(observation: &Observation) -> bool {
    !observation.parts().flames.is_empty()
        || match &observation.parts().bombs {
            grenadiers_core::cpu::BombKnowledge::Visible(bombs) => !bombs.is_empty(),
            grenadiers_core::cpu::BombKnowledge::Unavailable => true,
        }
}

fn plant_escape(
    observation: &Observation,
    memory: &ObservedHazardMemory,
    scene: &Scene,
    execution: Tick,
    work: &mut WorkBudget,
) -> Result<Option<Plan>, ControllerRefusal> {
    let detonation = Tick(
        execution
            .0
            .checked_add(observation.parts().rules.settings.bomb_fuse_ticks())
            .ok_or(ControllerRefusal::UnsupportedScene)?,
    );
    let hazards = forecast(
        observation,
        memory,
        Some(HypotheticalPlacement {
            placed_at: execution,
            owner: scene.own.id,
            cell: scene.origin,
            range: scene.own.bomb_range,
            blast: BlastKind::Standard,
            detonates_at: detonation,
        }),
        limits(),
        work,
    )
    .map_err(map_forecast)?;
    let (refuge, progress) =
        reactive_route::refuge_or_progress(observation, scene, &hazards, execution, work)?;
    let Some(route) = refuge else {
        return Ok(progress.map(|route| {
            movement(
                observation,
                scene,
                route,
                Some(RetainedGoal::frontier(route.goal)),
            )
        }));
    };
    let Some(desired) = route.first else {
        return Ok(None);
    };
    let direction = reactive_alignment::steering(
        scene,
        desired,
        observation.parts().rules.settings.turn_assist_units() as u32,
    )
    .0;
    Ok(Some(Plan {
        proposal: ControllerProposal {
            intent: grenadiers_core::cpu::Intent::moving(direction).with_manual(ManualIntent::Bomb),
            hold_updates: HOLD_UPDATES,
        },
        escape_goal: Some(RetainedGoal::refuge(route.goal)),
        pending_plant: Some(PendingPlant {
            execution_tick: execution,
            cell: scene.origin,
        }),
    }))
}

fn movement(
    observation: &Observation,
    scene: &Scene,
    route: Route,
    escape_goal: Option<RetainedGoal>,
) -> Plan {
    let movement = route
        .first
        .map(|desired| {
            reactive_alignment::steering(
                scene,
                desired,
                observation.parts().rules.settings.turn_assist_units() as u32,
            )
            .0
        })
        .map_or(MovementIntent::Stop, MovementIntent::Direction);
    Plan {
        proposal: ControllerProposal {
            intent: grenadiers_core::cpu::Intent {
                movement,
                manual: None,
            },
            hold_updates: HOLD_UPDATES,
        },
        escape_goal,
        pending_plant: None,
    }
}

fn can_plant(
    observation: &Observation,
    scene: &Scene,
    work: &mut WorkBudget,
) -> Result<bool, ControllerRefusal> {
    let grenadiers_core::cpu::BombKnowledge::Visible(bombs) = &observation.parts().bombs else {
        return Err(ControllerRefusal::UnsupportedScene);
    };
    take(work, bombs.len())?;
    Ok(scene.own.live_bomb_count < scene.own.bomb_capacity
        && !bombs.iter().any(|bomb| bomb.cell == scene.origin))
}

fn pressure_or_demolition(
    observation: &Observation,
    scene: &Scene,
    work: &mut WorkBudget,
) -> Result<bool, ControllerRefusal> {
    for direction in directions() {
        let mut cell = scene.origin;
        for _ in 0..scene.own.bomb_range {
            take(work, 1)?;
            let Some(next) = adjacent(cell, direction) else {
                break;
            };
            cell = next;
            if !observation.parts().arena.contains(cell)
                || terrain(observation, cell) != Some(grenadiers_core::game::Terrain::Floor)
            {
                break;
            }
            if scene.soft_blocks.contains(&cell) {
                return Ok(true);
            }
            if scene.blocked.contains(&cell) {
                break;
            }
            if grenadiers_core::game::geometry::position_overlaps_cell(scene.rival.position, cell) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn strategic_goal(
    observation: &Observation,
    scene: &Scene,
    work: &mut WorkBudget,
) -> Result<CellId, ControllerRefusal> {
    let scans = observation
        .parts()
        .pickups
        .len()
        .checked_add(scene.soft_blocks.len())
        .ok_or(ControllerRefusal::WorkExhausted)?;
    take(work, scans)?;
    let pickups = observation.parts().pickups.iter().filter(|pickup| {
        matches!(
            pickup.kind,
            PickupKind::BombCapacity | PickupKind::BlastRange | PickupKind::MovementSpeed
        ) && scene.open(observation, pickup.cell)
    });
    if let Some(pickup) = pickups.min_by_key(|pickup| {
        (
            manhattan(scene.origin, pickup.cell),
            pickup.cell.row,
            pickup.cell.column,
        )
    }) {
        return Ok(pickup.cell);
    }
    if scene.rival.bomb_range > scene.own.bomb_range {
        for direction in [Direction::North, Direction::South] {
            if let Some(cell) = adjacent(scene.origin, direction)
                && scene.open(observation, cell)
            {
                return Ok(cell);
            }
        }
    }
    scene
        .rival
        .position
        .cell()
        .filter(|cell| scene.open(observation, *cell))
        .ok_or(ControllerRefusal::Strategic)
}

fn terrain(observation: &Observation, cell: CellId) -> Option<grenadiers_core::game::Terrain> {
    observation
        .parts()
        .arena
        .index(cell)
        .and_then(|index| observation.parts().arena.terrain.get(index).copied())
}

fn manhattan(left: CellId, right: CellId) -> u32 {
    u32::from(left.column.abs_diff(right.column)) + u32::from(left.row.abs_diff(right.row))
}

fn directions() -> [Direction; 4] {
    [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West,
    ]
}

fn adjacent(cell: CellId, direction: Direction) -> Option<CellId> {
    match direction {
        Direction::North => cell
            .row
            .checked_sub(1)
            .map(|row| CellId::new(cell.column, row)),
        Direction::East => cell
            .column
            .checked_add(1)
            .map(|column| CellId::new(column, cell.row)),
        Direction::South => cell
            .row
            .checked_add(1)
            .map(|row| CellId::new(cell.column, row)),
        Direction::West => cell
            .column
            .checked_sub(1)
            .map(|column| CellId::new(column, cell.row)),
    }
}

fn limits() -> ForecastLimits {
    ForecastLimits {
        horizon_ticks: HORIZON,
        max_intervals_per_cell: 32,
    }
}

fn map_forecast(error: ForecastFailure) -> ControllerRefusal {
    match error {
        ForecastFailure::WorkExhausted => ControllerRefusal::WorkExhausted,
        _ => ControllerRefusal::UnsupportedScene,
    }
}

fn take(work: &mut WorkBudget, units: usize) -> Result<(), ControllerRefusal> {
    work.try_take(u32::try_from(units).map_err(|_| ControllerRefusal::WorkExhausted)?)
        .map_err(|_| ControllerRefusal::WorkExhausted)
}
