use grenadiers_core::{
    cpu::{
        ManualIntent, MovementIntent, Observation, ObservedActor,
        experimental::{Diagnostics, Proposal},
    },
    game::{CellId, Position, SeatId, Terrain},
};
use serde::Serialize;

pub(super) const MAX_STALL_TRACES: usize = 4;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in super::super) struct StallTrace {
    pub tick: u64,
    pub proposal_movement: String,
    pub proposal_manual: Option<String>,
    pub completed_candidates: u16,
    pub model_updates: u32,
    pub unsupported_branches: u16,
    pub score_exhaustions: u16,
    pub objective: String,
    pub objective_target: Option<CellTrace>,
    pub rival_reachable: bool,
    pub cumulative_unsupported_refusals: u64,
    pub cumulative_no_completed_refusals: u64,
    pub own: ActorTrace,
    pub rival: ActorTrace,
    pub visible_blocks: Vec<CellTrace>,
    pub visible_pickups: Vec<PickupTrace>,
    pub local_rows: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in super::super) struct ActorTrace {
    pub position_x: i32,
    pub position_y: i32,
    pub cell: Option<CellTrace>,
    pub speed_units_per_second: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub(in super::super) struct CellTrace {
    pub column: u16,
    pub row: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in super::super) struct PickupTrace {
    pub cell: CellTrace,
    pub kind: String,
}

pub(super) fn required_work(observation: &Observation) -> Option<u32> {
    let parts = observation.parts();
    u32::try_from(
        parts
            .arena
            .terrain
            .len()
            .saturating_add(parts.arena.blocks.len())
            .saturating_add(parts.pickups.len())
            .saturating_add(parts.actors.len()),
    )
    .ok()
}

pub(super) fn own_position(observation: &Observation) -> Option<Position> {
    visible_actor(observation, observation.parts().recipient).map(|actor| actor.position)
}

pub(super) fn capture(
    observation: &Observation,
    proposal: &Proposal,
    diagnostics: Diagnostics,
    cumulative_unsupported_refusals: u64,
    cumulative_no_completed_refusals: u64,
) -> Option<StallTrace> {
    let parts = observation.parts();
    let own = visible_actor(observation, parts.recipient)?;
    let rival = parts.actors.iter().find_map(|actor| match actor {
        ObservedActor::Visible(actor) if actor.seat != parts.recipient => Some(actor),
        _ => None,
    })?;
    Some(StallTrace {
        tick: parts.tick.0,
        proposal_movement: movement_name(proposal.intent.movement),
        proposal_manual: proposal.intent.manual.map(manual_name),
        completed_candidates: diagnostics.completed_candidates,
        model_updates: diagnostics.model_updates,
        unsupported_branches: diagnostics.unsupported_branches,
        score_exhaustions: diagnostics.score_exhaustions,
        objective: format!("{:?}", diagnostics.objective),
        objective_target: diagnostics.objective_target.map(cell),
        rival_reachable: diagnostics.rival_reachable,
        cumulative_unsupported_refusals,
        cumulative_no_completed_refusals,
        own: actor(own),
        rival: actor(rival),
        visible_blocks: parts.arena.blocks.iter().copied().map(cell).collect(),
        visible_pickups: parts
            .pickups
            .iter()
            .map(|pickup| PickupTrace {
                cell: cell(pickup.cell),
                kind: format!("{:?}", pickup.kind),
            })
            .collect(),
        local_rows: local_rows(observation, own.position.cell()?, rival.position.cell()),
    })
}

fn visible_actor(
    observation: &Observation,
    seat: SeatId,
) -> Option<&grenadiers_core::cpu::VisibleActor> {
    observation
        .parts()
        .actors
        .iter()
        .find_map(|actor| match actor {
            ObservedActor::Visible(actor) if actor.seat == seat => Some(actor),
            _ => None,
        })
}

fn actor(actor: &grenadiers_core::cpu::VisibleActor) -> ActorTrace {
    ActorTrace {
        position_x: actor.position.x,
        position_y: actor.position.y,
        cell: actor.position.cell().map(cell),
        speed_units_per_second: actor.speed.units_per_second(),
    }
}

const fn cell(cell: CellId) -> CellTrace {
    CellTrace {
        column: cell.column,
        row: cell.row,
    }
}

fn movement_name(movement: MovementIntent) -> String {
    format!("{movement:?}")
}

fn manual_name(manual: ManualIntent) -> String {
    format!("{manual:?}")
}

fn local_rows(observation: &Observation, own: CellId, rival: Option<CellId>) -> Vec<String> {
    let parts = observation.parts();
    let first_row = own.row.saturating_sub(2);
    let last_row = own.row.saturating_add(2).min(parts.arena.height - 1);
    let first_column = own.column.saturating_sub(3);
    let last_column = own.column.saturating_add(3).min(parts.arena.width - 1);
    (first_row..=last_row)
        .map(|row| {
            let cells = (first_column..=last_column)
                .map(|column| {
                    let current = CellId::new(column, row);
                    if current == own {
                        'O'
                    } else if Some(current) == rival {
                        'R'
                    } else if parts.pickups.iter().any(|pickup| pickup.cell == current) {
                        'p'
                    } else if parts.arena.blocks.contains(&current) {
                        '+'
                    } else if parts
                        .arena
                        .index(current)
                        .is_some_and(|index| parts.arena.terrain[index] == Terrain::Wall)
                    {
                        '#'
                    } else {
                        '.'
                    }
                })
                .collect::<String>();
            format!("r{row:02} c{first_column:02}-{last_column:02} {cells}")
        })
        .collect()
}
