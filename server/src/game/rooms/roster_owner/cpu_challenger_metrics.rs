use grenadiers_core::game::{Position, SeatId, State, StepEventKind, StepReport};
use serde::Serialize;

const CHALLENGER: SeatId = SeatId::One;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ActionMetrics {
    pub movement_proposed: u64,
    pub movement_admitted: u64,
    pub bombs_proposed: u64,
    pub bombs_admitted: u64,
    pub bombs_physically_placed: u64,
    pub bombs_detonated: u64,
    pub alive_at_detonation: u64,
    pub pickups: u64,
    pub ordinary_input_rejected: u64,
    pub unsupported_scene: u64,
    pub strategic_refusal: u64,
    pub work_exhausted: u64,
    pub fallback_stops: u64,
    pub lease_expiry_stops: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct PositionMetrics {
    pub alive_updates: u64,
    pub raw_exact_stationary_updates: u64,
    pub longest_raw_exact_stationary_span: u64,
    pub final_x: i32,
    pub final_y: i32,
}

#[derive(Clone, Debug, Default)]
struct PositionTracker {
    previous: Option<Position>,
    stationary_span: u64,
    pub output: PositionMetrics,
}

#[derive(Clone, Debug)]
pub(super) struct Collector {
    pub actions: ActionMetrics,
    positions: [PositionTracker; 2],
}

impl Collector {
    pub(super) fn new(state: &State) -> Self {
        Self {
            actions: ActionMetrics::default(),
            positions: std::array::from_fn(|index| PositionTracker {
                previous: Some(state.actors()[index].position()),
                ..PositionTracker::default()
            }),
        }
    }

    pub(super) fn observe(&mut self, state: &State, report: &StepReport) {
        for index in 0..2 {
            self.positions[index].observe(
                state.actors()[index].position(),
                state.actors()[index].alive(),
            );
        }
        let challenger_id = state.actors()[CHALLENGER.index()].id();
        for event in &report.events {
            match event.kind {
                StepEventKind::BombPlaced(bomb) if bomb.owner == challenger_id => {
                    self.actions.bombs_physically_placed += 1;
                }
                StepEventKind::BombDetonated(bomb) if bomb.owner == challenger_id => {
                    self.actions.bombs_detonated += 1;
                    self.actions.alive_at_detonation +=
                        u64::from(state.actors()[CHALLENGER.index()].alive());
                }
                StepEventKind::PickupCollected {
                    seat: CHALLENGER, ..
                } => {
                    self.actions.pickups += 1;
                }
                _ => {}
            }
        }
    }

    pub(super) fn finish(&mut self, state: &State) {
        for index in 0..2 {
            let position = state.actors()[index].position();
            self.positions[index].output.final_x = position.x;
            self.positions[index].output.final_y = position.y;
        }
    }

    pub(super) fn into_parts(self) -> (ActionMetrics, [PositionMetrics; 2]) {
        (self.actions, self.positions.map(|tracker| tracker.output))
    }
}

impl PositionTracker {
    fn observe(&mut self, position: Position, alive: bool) {
        if !alive {
            self.previous = None;
            self.stationary_span = 0;
            return;
        }
        self.output.alive_updates += 1;
        if self.previous == Some(position) {
            self.output.raw_exact_stationary_updates += 1;
            self.stationary_span += 1;
            self.output.longest_raw_exact_stationary_span = self
                .output
                .longest_raw_exact_stationary_span
                .max(self.stationary_span);
        } else {
            self.stationary_span = 0;
        }
        self.previous = Some(position);
    }
}
