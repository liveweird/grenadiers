use crate::cpu::forecast::HypotheticalPlacement;
use crate::cpu::{BombKnowledge, Observation, WorkBudget};
use crate::game::{BlastKind, CellId, EntityId, Terrain, Tick};

use super::NoPlan;
use super::duel::DuelMotion;
use super::program::{OwnProgram, RivalProgram};
use super::scene::TacticalScene;

pub(super) struct PlacementResult {
    pub(super) placements: Vec<HypotheticalPlacement>,
    pub(super) own_placed: bool,
}

pub(super) fn cross_owner_overlap_at_publication(
    duel: &DuelMotion,
    scene: &TacticalScene,
    placements: &[HypotheticalPlacement],
    work: &mut WorkBudget,
) -> Result<bool, NoPlan> {
    let scans = placements
        .len()
        .checked_mul(2)
        .and_then(|value| u32::try_from(value).ok())
        .ok_or(NoPlan::WorkExhausted)?;
    work.try_take(scans).map_err(|_| NoPlan::WorkExhausted)?;
    Ok(placements.iter().any(|placement| {
        (duel.own_alive
            && placement.owner != scene.own.id
            && crate::game::geometry::position_overlaps_cell(duel.own.position, placement.cell))
            || (duel.rival_alive
                && placement.owner != scene.rival.id
                && crate::game::geometry::position_overlaps_cell(
                    duel.rival.position,
                    placement.cell,
                ))
    }))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn resolve_placements(
    observation: &Observation,
    scene: &TacticalScene,
    duel: &DuelMotion,
    own_program: OwnProgram,
    rival_program: RivalProgram,
    counter_placement: bool,
    own_birth_range: u16,
    rival_birth_range: u16,
    execution_tick: Tick,
    work: &mut WorkBudget,
) -> Result<PlacementResult, NoPlan> {
    let BombKnowledge::Visible(bombs) = &observation.parts().bombs else {
        return Err(NoPlan::UnsupportedScene);
    };
    let own_requested = matches!(own_program, OwnProgram::Plant(_) | OwnProgram::BentPlant(_));
    let rival_requested = rival_program == RivalProgram::Counter && counter_placement;
    let requested_count = usize::from(own_requested) + usize::from(rival_requested);
    let block_scans = requested_count
        .checked_mul(observation.parts().arena.blocks.len())
        .ok_or(NoPlan::WorkExhausted)?;
    let scans = bombs
        .len()
        .checked_mul(2)
        .and_then(|count| count.checked_add(2))
        .and_then(|count| count.checked_add(block_scans))
        .ok_or(NoPlan::WorkExhausted)?;
    work.try_take(u32::try_from(scans).map_err(|_| NoPlan::WorkExhausted)?)
        .map_err(|_| NoPlan::WorkExhausted)?;

    let own_cell = own_requested
        .then(|| {
            eligible_cell(
                observation,
                bombs,
                duel.own.position,
                duel.own_alive,
                scene.own.live_bomb_count,
                duel.own_capacity,
            )
        })
        .flatten();
    let rival_cell = rival_requested
        .then(|| {
            eligible_cell(
                observation,
                bombs,
                duel.rival.position,
                duel.rival_alive,
                scene.rival.live_bomb_count,
                duel.rival_capacity,
            )
        })
        .flatten();

    let conflict = own_cell.is_some() && own_cell == rival_cell;
    let own_cell = (!conflict).then_some(own_cell).flatten();
    let rival_cell = (!conflict).then_some(rival_cell).flatten();
    let detonation = Tick(
        execution_tick
            .0
            .checked_add(180)
            .ok_or(NoPlan::UnsupportedScene)?,
    );
    let mut placements = Vec::with_capacity(2);
    if let Some(cell) = own_cell {
        placements.push(placement(
            execution_tick,
            detonation,
            scene.own.id,
            cell,
            own_birth_range,
        ));
    }
    if let Some(cell) = rival_cell {
        placements.push(placement(
            execution_tick,
            detonation,
            scene.rival.id,
            cell,
            rival_birth_range,
        ));
    }
    Ok(PlacementResult {
        placements,
        own_placed: !own_requested || own_cell.is_some(),
    })
}

fn eligible_cell(
    observation: &Observation,
    bombs: &[crate::cpu::ObservedBomb],
    position: crate::game::Position,
    alive: bool,
    live_bomb_count: u16,
    capacity: u16,
) -> Option<CellId> {
    let cell = position.cell()?;
    let parts = observation.parts();
    let terrain = parts
        .arena
        .index(cell)
        .and_then(|index| parts.arena.terrain.get(index));
    (alive
        && live_bomb_count < capacity
        && terrain == Some(&Terrain::Floor)
        && !parts.arena.blocks.contains(&cell)
        && !bombs.iter().any(|bomb| bomb.cell == cell))
    .then_some(cell)
}

fn placement(
    placed_at: Tick,
    detonates_at: Tick,
    owner: EntityId,
    cell: CellId,
    range: u16,
) -> HypotheticalPlacement {
    HypotheticalPlacement {
        placed_at,
        owner,
        cell,
        range,
        blast: BlastKind::Standard,
        detonates_at,
    }
}

#[cfg(test)]
mod tests {
    use crate::cpu::WorkBudget;
    use crate::game::{CellId, Direction, Tick};

    use super::*;
    use crate::cpu::experimental::program::{OwnProgram, RivalProgram};
    use crate::cpu::experimental::tests::{confirmed_history, observation, rebuild};

    #[test]
    fn block_scans_are_atomically_precharged_at_the_exact_two_request_boundary() {
        let mut parts = observation(12).into_parts();
        parts.arena.blocks.extend([
            CellId::new(3, 3),
            CellId::new(4, 3),
            CellId::new(5, 3),
            CellId::new(6, 3),
            CellId::new(7, 3),
            CellId::new(8, 3),
        ]);
        let observed = rebuild(parts);
        let scene = TacticalScene::new(
            &observed,
            &confirmed_history(&observed),
            &mut WorkBudget::new(1_000),
        )
        .unwrap();
        let duel = DuelMotion::new(&scene, 0);
        let run = |budget: &mut WorkBudget| {
            resolve_placements(
                &observed,
                &scene,
                &duel,
                OwnProgram::Plant(Direction::North),
                RivalProgram::Counter,
                true,
                duel.own_range,
                duel.rival_range,
                Tick(13),
                budget,
            )
        };

        let mut below = WorkBudget::new(13);
        assert!(matches!(run(&mut below), Err(NoPlan::WorkExhausted)));
        assert_eq!(below.spent(), 0);
        let result = run(&mut WorkBudget::new(14)).unwrap();
        assert!(result.own_placed);
        assert_eq!(result.placements.len(), 2);
    }

    #[test]
    fn publication_rejects_both_living_cross_owner_overlaps_but_ignores_a_dead_rival() {
        let observed = observation(12);
        let scene = TacticalScene::new(
            &observed,
            &confirmed_history(&observed),
            &mut WorkBudget::new(1_000),
        )
        .unwrap();
        let mut duel = DuelMotion::new(&scene, 0);
        let own_on_rival = placement(
            Tick(13),
            Tick(193),
            scene.own.id,
            duel.rival.position.cell().unwrap(),
            duel.own_range,
        );
        let rival_on_own = placement(
            Tick(13),
            Tick(193),
            scene.rival.id,
            duel.own.position.cell().unwrap(),
            duel.rival_range,
        );
        for placement in [own_on_rival, rival_on_own] {
            assert!(
                cross_owner_overlap_at_publication(
                    &duel,
                    &scene,
                    &[placement],
                    &mut WorkBudget::new(2),
                )
                .unwrap()
            );
        }
        duel.rival_alive = false;
        assert!(
            !cross_owner_overlap_at_publication(
                &duel,
                &scene,
                &[own_on_rival],
                &mut WorkBudget::new(2),
            )
            .unwrap()
        );
    }
}
