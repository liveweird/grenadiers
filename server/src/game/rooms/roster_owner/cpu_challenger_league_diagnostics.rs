use std::collections::VecDeque;

use grenadiers_core::{
    cpu::{BombKnowledge, Observation, ObservedActor, experimental::Diagnostics},
    game::{SeatId, State, StepEvent, StepEventKind},
};
use serde::Serialize;

use super::super::{ControllerDecision, ControllerRefusal};
use super::diagnostics_format::{CellDiagnostic, CoreDiagnostic, cell};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::game::rooms::roster_owner::cpu_challenger) struct DecisionDiagnostic {
    observed_tick: u64,
    own_actor_id: Option<u32>,
    own_position: Option<[i32; 2]>,
    own_speed: Option<String>,
    visible_actors: Vec<VisibleActorDiagnostic>,
    local_blocks: Vec<CellDiagnostic>,
    local_terrain: Vec<TerrainDiagnostic>,
    visible_pickups: Vec<VisiblePickupDiagnostic>,
    visible_bombs: Vec<VisibleBombDiagnostic>,
    visible_flames: Vec<CellDiagnostic>,
    proposed_movement: Option<String>,
    proposed_manual: Option<String>,
    refusal: Option<String>,
    continuation: Option<bool>,
    core: Option<CoreDiagnostic>,
    movement_accepted: Option<bool>,
    bomb_accepted: Option<bool>,
    evaluator_end_position: Option<[i32; 2]>,
    evaluator_end_alive: Option<bool>,
    death_tick: Option<u64>,
    evaluator_steps: Vec<EvaluatorStepDiagnostic>,
    evaluator_events: Vec<EvaluatorEventDiagnostic>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct VisibleBombDiagnostic {
    id: u32,
    owner: u32,
    cell: CellDiagnostic,
    range: u16,
    fuse: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct VisiblePickupDiagnostic {
    cell: CellDiagnostic,
    kind: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct TerrainDiagnostic {
    cell: CellDiagnostic,
    kind: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct VisibleActorDiagnostic {
    id: u32,
    seat: String,
    position: [i32; 2],
    heading: String,
    speed: String,
    alive: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct EvaluatorEventDiagnostic {
    tick: u64,
    kind: String,
    bomb_id: Option<u32>,
    bomb_owner: Option<u32>,
    pickup_seat: Option<String>,
    pickup_cell: Option<CellDiagnostic>,
    pickup_kind: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct EvaluatorStepDiagnostic {
    tick: u64,
    position: [i32; 2],
    alive: bool,
    flames: Vec<CellDiagnostic>,
}

pub(super) struct Collector {
    limit: usize,
    seat: SeatId,
    records: VecDeque<DecisionDiagnostic>,
}

impl Collector {
    pub(super) fn new(limit: usize, seat: SeatId) -> Self {
        Self {
            limit: limit.clamp(1, 80),
            seat,
            records: VecDeque::new(),
        }
    }

    pub(super) fn decision(
        &mut self,
        observation: &Observation,
        decision: ControllerDecision,
        core: Option<Diagnostics>,
        continuation: Option<bool>,
    ) {
        let parts = observation.parts();
        let own = parts.actors.iter().find_map(|actor| match actor {
            ObservedActor::Visible(actor) if actor.seat == parts.recipient => Some(actor),
            _ => None,
        });
        let visible_bombs = match &parts.bombs {
            BombKnowledge::Visible(bombs) => bombs
                .iter()
                .map(|bomb| VisibleBombDiagnostic {
                    id: bomb.id.0,
                    owner: bomb.owner.0,
                    cell: cell(bomb.cell),
                    range: bomb.range,
                    fuse: format!("{:?}", bomb.trigger),
                })
                .collect(),
            BombKnowledge::Unavailable => Vec::new(),
        };
        let (proposed_movement, proposed_manual, refusal) = match decision {
            ControllerDecision::Proposal(proposal) => (
                Some(format!("{:?}", proposal.intent.movement)),
                proposal.intent.manual.map(|manual| format!("{manual:?}")),
                None,
            ),
            ControllerDecision::Refusal(reason) => (
                None,
                None,
                Some(
                    match reason {
                        ControllerRefusal::UnsupportedScene => "unsupportedScene",
                        ControllerRefusal::Strategic => "strategic",
                        ControllerRefusal::WorkExhausted => "workExhausted",
                    }
                    .to_owned(),
                ),
            ),
        };
        if self.records.len() == self.limit {
            self.records.pop_front();
        }
        self.records.push_back(DecisionDiagnostic {
            observed_tick: parts.tick.0,
            own_actor_id: own.map(|actor| actor.id.0),
            own_position: own.map(|actor| [actor.position.x, actor.position.y]),
            own_speed: own.map(|actor| format!("{:?}", actor.speed)),
            visible_actors: parts
                .actors
                .iter()
                .filter_map(|actor| match actor {
                    ObservedActor::Visible(actor) => Some(VisibleActorDiagnostic {
                        id: actor.id.0,
                        seat: format!("{:?}", actor.seat),
                        position: [actor.position.x, actor.position.y],
                        heading: format!("{:?}", actor.heading),
                        speed: format!("{:?}", actor.speed),
                        alive: actor.alive,
                    }),
                    ObservedActor::Hidden { .. } => None,
                })
                .collect(),
            local_blocks: own
                .and_then(|actor| actor.position.cell())
                .map(|own_cell| {
                    parts
                        .arena
                        .blocks
                        .iter()
                        .copied()
                        .filter(|blocked| {
                            blocked.column.abs_diff(own_cell.column) <= 2
                                && blocked.row.abs_diff(own_cell.row) <= 2
                        })
                        .map(cell)
                        .collect()
                })
                .unwrap_or_default(),
            local_terrain: own
                .and_then(|actor| actor.position.cell())
                .map(|own_cell| {
                    (own_cell.row.saturating_sub(2)..=own_cell.row.saturating_add(2))
                        .flat_map(|row| {
                            (own_cell.column.saturating_sub(2)..=own_cell.column.saturating_add(2))
                                .map(move |column| grenadiers_core::game::CellId::new(column, row))
                        })
                        .filter_map(|cell_id| {
                            parts.arena.index(cell_id).map(|index| TerrainDiagnostic {
                                cell: cell(cell_id),
                                kind: format!("{:?}", parts.arena.terrain[index]),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default(),
            visible_pickups: parts
                .pickups
                .iter()
                .map(|pickup| VisiblePickupDiagnostic {
                    cell: cell(pickup.cell),
                    kind: format!("{:?}", pickup.kind),
                })
                .collect(),
            visible_bombs,
            visible_flames: parts.flames.iter().map(|flame| cell(flame.cell)).collect(),
            proposed_movement,
            proposed_manual,
            refusal,
            continuation,
            core: core.map(CoreDiagnostic::from_core),
            movement_accepted: None,
            bomb_accepted: None,
            evaluator_end_position: None,
            evaluator_end_alive: None,
            death_tick: None,
            evaluator_steps: Vec::new(),
            evaluator_events: Vec::new(),
        });
    }

    pub(super) fn acceptance(&mut self, movement: bool, bomb: bool) {
        if let Some(record) = self.records.back_mut() {
            record.movement_accepted = Some(movement);
            record.bomb_accepted = Some(bomb);
        }
    }

    pub(super) fn evaluator_step(&mut self, state: &State, events: &[StepEvent]) {
        let Some(record) = self.records.back_mut() else {
            return;
        };
        let actor = &state.actors()[self.seat.index()];
        record.evaluator_end_position = Some([actor.position().x, actor.position().y]);
        record.evaluator_end_alive = Some(actor.alive());
        record.evaluator_steps.push(EvaluatorStepDiagnostic {
            tick: state.tick().0,
            position: [actor.position().x, actor.position().y],
            alive: actor.alive(),
            flames: state
                .public_view()
                .flames
                .iter()
                .map(|flame| cell(flame.cell))
                .collect(),
        });
        for event in events {
            let (kind, bomb_id, bomb_owner, pickup_seat, pickup_cell, pickup_kind) =
                match event.kind {
                    StepEventKind::BombPlaced(bomb) => (
                        "bombPlaced",
                        Some(bomb.id.0),
                        Some(bomb.owner.0),
                        None,
                        None,
                        None,
                    ),
                    StepEventKind::BombDetonated(bomb) => (
                        "bombDetonated",
                        Some(bomb.id.0),
                        Some(bomb.owner.0),
                        None,
                        None,
                        None,
                    ),
                    StepEventKind::ActorEliminated { seat, .. } => {
                        if seat == self.seat {
                            record.death_tick = Some(event.tick.0);
                        }
                        ("actorEliminated", None, None, None, None, None)
                    }
                    StepEventKind::DamagePrevented { .. } => {
                        ("damagePrevented", None, None, None, None, None)
                    }
                    StepEventKind::PickupCollected {
                        seat,
                        cell: pickup_cell_id,
                        kind,
                        ..
                    } => (
                        "pickupCollected",
                        None,
                        None,
                        Some(format!("{seat:?}")),
                        Some(cell(pickup_cell_id)),
                        Some(format!("{kind:?}")),
                    ),
                    StepEventKind::RoundEnded(_) => ("roundEnded", None, None, None, None, None),
                };
            record.evaluator_events.push(EvaluatorEventDiagnostic {
                tick: event.tick.0,
                kind: kind.to_owned(),
                bomb_id,
                bomb_owner,
                pickup_seat,
                pickup_cell,
                pickup_kind,
            });
        }
    }

    pub(super) fn finish(self) -> Vec<DecisionDiagnostic> {
        self.records.into_iter().collect()
    }
}
