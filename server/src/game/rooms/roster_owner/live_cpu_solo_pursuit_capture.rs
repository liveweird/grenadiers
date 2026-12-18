use std::cell::RefCell;

use grenadiers_core::{
    cpu::{
        BombKnowledge, CpuRng, Observation, ObservedActor, WorldId,
        forecast::ObservedHazardMemory,
        policy::UtilityMemory,
        survival::{ExecutionCertificate, PlantEscapeOrigin},
    },
    game::{CellId, Position, State, StepReport, Tick},
    room::CpuPolicy,
};
use serde_json::{Value, json};

use super::{
    super::cpu::{AdmissionTrace, CpuController, CpuPlanner, PlannedResultWitness, PumpReport},
    live_cpu_evaluation_metrics::MetricsCollector,
};

const FIRST_TICK: u64 = 181;
const LAST_TICK: u64 = 928;
const MAX_JOBS: usize = 160;

#[derive(Default)]
pub(super) struct PursuitCapture {
    pub(super) board: Option<Value>,
    pub(super) steps: Vec<Value>,
    pub(super) jobs: Vec<Value>,
    pub(super) bases: Vec<BasisSnapshot>,
}

#[derive(Clone)]
pub(super) struct BasisSnapshot {
    pub(super) policy: CpuPolicy,
    pub(super) observation: Observation,
    pub(super) memory: UtilityMemory,
    pub(super) hazard_memory: ObservedHazardMemory,
    pub(super) rng_before: CpuRng,
    pub(super) settled_stop_tick: Tick,
    pub(super) escape_origin: Option<PlantEscapeOrigin>,
}

#[derive(Default)]
struct ActiveCapture {
    output: PursuitCapture,
    admissions: Vec<AdmissionTrace>,
}

thread_local! {
    static ACTIVE: RefCell<Option<ActiveCapture>> = const { RefCell::new(None) };
}

struct CaptureGuard;

impl Drop for CaptureGuard {
    fn drop(&mut self) {
        ACTIVE.with(|active| {
            active.borrow_mut().take();
        });
    }
}

pub(super) fn capture<T>(operation: impl FnOnce() -> T) -> (T, PursuitCapture) {
    ACTIVE.with(|active| {
        assert!(
            active
                .borrow_mut()
                .replace(ActiveCapture::default())
                .is_none(),
            "nested solo pursuit capture"
        );
    });
    let _guard = CaptureGuard;
    let result = operation();
    let capture = ACTIVE.with(|active| active.borrow_mut().take().unwrap().output);
    (result, capture)
}

pub(super) fn pump(planner: &CpuPlanner) -> PumpReport {
    if !ACTIVE.with(|active| active.borrow().is_some()) {
        return planner.pump_for_test(usize::MAX);
    }
    planner.pump_for_test_witnessing(usize::MAX, capture_job)
}

pub(super) fn observe(
    collector: &mut MetricsCollector,
    state: &State,
    report: &StepReport,
    cpus: &[CpuController],
    world: WorldId,
) {
    collector.observe(state, report, cpus, world);
    observe_step(state, report, cpus, world);
}

pub(super) fn observe_step(
    state: &State,
    report: &StepReport,
    cpus: &[CpuController],
    world: WorldId,
) {
    if !(FIRST_TICK..=LAST_TICK).contains(&report.tick.0) {
        return;
    }
    ACTIVE.with(|active| {
        let mut active = active.borrow_mut();
        let Some(active) = active.as_mut() else { return };
        if active.output.board.is_none() {
            active.output.board = Some(board(state));
        }
        if active.admissions.len() != cpus.len() {
            active.admissions = vec![AdmissionTrace::default(); cpus.len()];
        }
        let admissions = cpus
            .iter()
            .zip(&mut active.admissions)
            .map(|(cpu, previous)| {
                let current = cpu.admission_trace_for_test();
                let delta = admission_delta(previous, &current);
                *previous = current;
                delta
            })
            .collect::<Vec<_>>();
        active.output.steps.push(json!({
            "tick": report.tick.0,
            "running_updates": state.running_updates(),
            "result": state.result().map(|value| format!("{value:?}")),
            "actors": state.actors().iter().map(|actor| json!({
                "seat": format!("{:?}", actor.seat()), "alive": actor.alive(),
                "position": position(actor.position()), "cell": actor.position().cell().map(cell),
                "heading": format!("{:?}", actor.heading()),
            })).collect::<Vec<_>>(),
            "mobs": state.mobs().iter().map(|mob| json!({
                "id": format!("{:?}", mob.id), "lair": mob.lair,
                "position": position(mob.position), "cell": mob.position.cell().map(cell),
                "heading": format!("{:?}", mob.heading), "frozen": mob.frozen,
            })).collect::<Vec<_>>(),
            "bombs": state.world().bombs().values().map(|bomb| json!({
                "id": format!("{:?}", bomb.id()), "owner": format!("{:?}", bomb.owner()),
                "cell": cell(bomb.cell()), "range": bomb.range(),
                "placed_at": bomb.placed_at().0, "trigger": format!("{:?}", bomb.trigger()),
                "blast": format!("{:?}", bomb.blast()), "motion": format!("{:?}", bomb.motion()),
            })).collect::<Vec<_>>(),
            "flames": state.world().hazards().iter().map(|(at, until)|
                json!({"cell": cell(*at), "until": until.0})).collect::<Vec<_>>(),
            "spike_pits": state.spike_pits().unwrap_or_default().iter().map(|pit|
                json!({"cell": cell(pit.cell), "phase": format!("{:?}", pit.phase),
                    "remaining": pit.remaining_ticks})).collect::<Vec<_>>(),
            "intents": cpus.iter().map(|cpu| cpu.intent_debug_summary_for(world)
                .map(|summary| format!("{summary:?}"))).collect::<Vec<_>>(),
            "admission_deltas": admissions,
            "events": report.events.iter().map(|event| format!("{:?}", event.kind)).collect::<Vec<_>>(),
        }));
    });
}

fn capture_job(witness: PlannedResultWitness<'_>) {
    let tick = witness.basis.observation.parts().tick.0;
    if !(FIRST_TICK..=LAST_TICK).contains(&tick) {
        return;
    }
    ACTIVE.with(|active| {
        let mut active = active.borrow_mut();
        let Some(active) = active.as_mut() else { return };
        if active.output.bases.len() >= MAX_JOBS {
            return;
        }
        let basis = &witness.basis;
        let parts = basis.observation.parts();
        let plan = witness.plan;
        let mobs = basis
            .observation
            .respawn_lairs()
            .map(|lairs| lairs.mobs())
            .or_else(|| basis.observation.lairs().map(|lairs| lairs.mobs()))
            .unwrap_or_default();
        active.output.jobs.push(json!({
            "basis_tick": parts.tick.0, "recipient": format!("{:?}", parts.recipient),
            "policy": format!("{:?}", basis.policy),
            "actors": parts.actors.iter().map(observed_actor).collect::<Vec<_>>(),
            "mobs": mobs.iter().map(|mob| json!({
                "id": format!("{:?}", mob.id), "lair": mob.lair,
                "position": position(mob.position), "cell": mob.position.cell().map(cell),
                "heading": format!("{:?}", mob.heading), "frozen": mob.frozen,
            })).collect::<Vec<_>>(),
            "bombs": observed_bombs(&parts.bombs),
            "flames": parts.flames.iter().map(|flame|
                json!({"cell": cell(flame.cell), "remaining": flame.remaining_ticks})).collect::<Vec<_>>(),
            "spike_pits": basis.observation.spike_pits().map(|pits| pits.pits().iter().map(|pit|
                json!({"cell": cell(pit.cell), "phase": format!("{:?}", pit.phase),
                    "remaining": pit.remaining_ticks})).collect::<Vec<_>>()).unwrap_or_default(),
            "memory": format!("{:?}", basis.memory),
            "hazard_memory": format!("{:?}", basis.hazard_memory),
            "settled_stop_tick": basis.settled_stop_tick.0,
            "escape_origin": basis.escape_origin.is_some(),
            "rng": {"key": format!("{:?}", witness.rng_before.key()),
                "before": witness.rng_draws_before, "after": witness.rng_draws_after},
            "intent": plan.map(|plan| format!("{:?}", plan.control.intent)),
            "hold_ticks": plan.map(|plan| plan.control.hold_ticks),
            "next_strategic_intent": plan.and_then(|plan| plan.control.next_memory.strategic_intent())
                .map(|intent| format!("{intent:?}")),
            "certificate": plan.and_then(|plan| plan.execution.as_ref()).map(certificate_kind),
            "plan": format!("{plan:?}"), "contact": witness.has_contact,
            "work": witness.work_spent,
        }));
        active.output.bases.push(BasisSnapshot {
            policy: *basis.policy,
            observation: basis.observation.clone(),
            memory: *basis.memory,
            hazard_memory: basis.hazard_memory.clone(),
            rng_before: witness.rng_before.clone(),
            settled_stop_tick: basis.settled_stop_tick,
            escape_origin: basis.escape_origin.cloned(),
        });
    });
}

fn board(state: &State) -> Value {
    let arena = state.world().arena();
    let rows = (0..arena.height())
        .map(|row| {
            (0..arena.width())
                .map(|column| {
                    let at = CellId::new(column, row);
                    if arena.blocks().contains(&at) {
                        '+'
                    } else if matches!(
                        arena.terrain(at),
                        Some(grenadiers_core::game::Terrain::Wall)
                    ) {
                        '#'
                    } else {
                        '.'
                    }
                })
                .collect::<String>()
        })
        .collect::<Vec<_>>();
    json!({"width": arena.width(), "height": arena.height(), "rows": rows,
        "spawns": arena.spawns().iter().copied().map(cell).collect::<Vec<_>>(),
        "lairs": state.lair_statuses().into_iter().flatten().map(|lair| cell(lair.cell)).collect::<Vec<_>>()})
}

fn observed_actor(actor: &ObservedActor) -> Value {
    match actor {
        ObservedActor::Visible(actor) => json!({"seat": format!("{:?}", actor.seat),
            "alive": actor.alive, "position": position(actor.position),
            "cell": actor.position.cell().map(cell), "heading": format!("{:?}", actor.heading)}),
        ObservedActor::Hidden { seat, alive, .. } => {
            json!({"seat": format!("{seat:?}"), "alive": alive, "hidden": true})
        }
    }
}

fn observed_bombs(bombs: &BombKnowledge) -> Value {
    match bombs {
        BombKnowledge::Unavailable => json!("unavailable"),
        BombKnowledge::Visible(bombs) => {
            json!(bombs.iter().map(|bomb| json!({
            "id": format!("{:?}", bomb.id), "owner": format!("{:?}", bomb.owner),
            "cell": cell(bomb.cell), "range": bomb.range, "placed_at": bomb.placed_at.0,
            "trigger": format!("{:?}", bomb.trigger), "blast": format!("{:?}", bomb.blast),
        })).collect::<Vec<_>>())
        }
    }
}

fn admission_delta(before: &AdmissionTrace, after: &AdmissionTrace) -> Value {
    macro_rules! delta {
        ($field:ident) => {
            after.$field.saturating_sub(before.$field)
        };
    }
    json!({"expired_or_wrong_decision": delta!(expired_or_wrong_decision),
        "missed_manual_tick": delta!(missed_manual_tick), "stale_scene": delta!(stale_scene),
        "invalid_hold": delta!(invalid_hold), "contact": delta!(contact),
        "strategic_plant": delta!(strategic_plant), "invalid_shape": delta!(invalid_shape),
        "pulse": delta!(pulse), "route": delta!(route),
        "duplicate_decision": delta!(duplicate_decision), "refuge_handoff": delta!(refuge_handoff)})
}

fn certificate_kind(certificate: &ExecutionCertificate) -> &'static str {
    match certificate {
        ExecutionCertificate::Route(_) => "route",
        ExecutionCertificate::Plant(_) => "plant",
        ExecutionCertificate::ContactPlant(_) => "contact-plant",
        ExecutionCertificate::Punch(_) => "punch",
        ExecutionCertificate::ReactivePlant(_) => "reactive-plant",
        ExecutionCertificate::ReactiveRoute(_) => "reactive-route",
    }
}

fn position(value: Position) -> Value {
    json!([value.x, value.y])
}
fn cell(value: CellId) -> Value {
    json!([value.column, value.row])
}
