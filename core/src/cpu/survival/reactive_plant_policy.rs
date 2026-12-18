use crate::cpu::forecast::ObservedHazardMemory;
use crate::cpu::policy::{GoalModes, PolicyError, UtilityMemory};
use crate::cpu::{CpuRng, Observation, WorkBudget};
use crate::game::Tick;

use super::{LairSurvivalPlan, PlantEscapeOrigin};

#[allow(clippy::too_many_arguments)]
pub fn plan_hard_reactive_v65_with_origin(
    observation: &Observation,
    memory: &UtilityMemory,
    history: &ObservedHazardMemory,
    settled_stop_tick: Tick,
    origin: Option<&PlantEscapeOrigin>,
    rng: &mut CpuRng,
    work: &mut WorkBudget,
) -> Result<LairSurvivalPlan, PolicyError> {
    super::reactive_plant::plan_hard_reactive_with_modes(
        observation,
        memory,
        history,
        settled_stop_tick,
        origin,
        rng,
        work,
        GoalModes::visible_yield(),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn plan_hard_pickup_v66_with_origin(
    observation: &Observation,
    memory: &UtilityMemory,
    history: &ObservedHazardMemory,
    settled_stop_tick: Tick,
    origin: Option<&PlantEscapeOrigin>,
    rng: &mut CpuRng,
    work: &mut WorkBudget,
) -> Result<LairSurvivalPlan, PolicyError> {
    super::reactive_plant::plan_hard_reactive_with_modes(
        observation,
        memory,
        history,
        settled_stop_tick,
        origin,
        rng,
        work,
        GoalModes::visible_yield_contention(),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn plan_hard_progress_v69_with_origin(
    observation: &Observation,
    memory: &UtilityMemory,
    history: &ObservedHazardMemory,
    settled_stop_tick: Tick,
    origin: Option<&PlantEscapeOrigin>,
    rng: &mut CpuRng,
    work: &mut WorkBudget,
) -> Result<LairSurvivalPlan, PolicyError> {
    super::reactive_plant::plan_hard_reactive_with_modes(
        observation,
        memory,
        history,
        settled_stop_tick,
        origin,
        rng,
        work,
        GoalModes::visible_yield_actor_progress(),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn plan_hard_opportunity_v70_with_origin(
    observation: &Observation,
    memory: &UtilityMemory,
    history: &ObservedHazardMemory,
    settled_stop_tick: Tick,
    origin: Option<&PlantEscapeOrigin>,
    rng: &mut CpuRng,
    work: &mut WorkBudget,
) -> Result<LairSurvivalPlan, PolicyError> {
    super::reactive_plant::plan_hard_reactive_with_modes(
        observation,
        memory,
        history,
        settled_stop_tick,
        origin,
        rng,
        work,
        GoalModes::visible_yield_farm_opportunity(),
    )
}

/// Hard70 followed by a bounded, certified graph-egress preference when a
/// visible mob is pursuing the actor into a dangling branch.
#[allow(clippy::too_many_arguments)]
pub fn plan_hard_mob_egress_v71_with_origin(
    observation: &Observation,
    memory: &UtilityMemory,
    history: &ObservedHazardMemory,
    settled_stop_tick: Tick,
    origin: Option<&PlantEscapeOrigin>,
    rng: &mut CpuRng,
    work: &mut WorkBudget,
) -> Result<LairSurvivalPlan, PolicyError> {
    plan_hard_graph_egress_with_origin(
        observation,
        memory,
        history,
        settled_stop_tick,
        origin,
        rng,
        work,
        GraphEgressMode::MovingBranch,
    )
}

/// Hard71 plus a bounded stopped-corridor departure when a visible mob is
/// approaching through one clear perpendicular intersection behind the actor.
#[allow(clippy::too_many_arguments)]
pub fn plan_hard_stopped_corridor_v72_with_origin(
    observation: &Observation,
    memory: &UtilityMemory,
    history: &ObservedHazardMemory,
    settled_stop_tick: Tick,
    origin: Option<&PlantEscapeOrigin>,
    rng: &mut CpuRng,
    work: &mut WorkBudget,
) -> Result<LairSurvivalPlan, PolicyError> {
    plan_hard_graph_egress_with_origin(
        observation,
        memory,
        history,
        settled_stop_tick,
        origin,
        rng,
        work,
        GraphEgressMode::MovingBranchAndStoppedOneTurn,
    )
}

/// Hard72 plus fresh reproving of bounded pursuit guidance retained after a
/// confirmed terminal stop invalidates the completed pulse.
#[allow(clippy::too_many_arguments)]
pub fn plan_hard_retained_pursuit_v73_with_origin(
    observation: &Observation,
    memory: &UtilityMemory,
    history: &ObservedHazardMemory,
    settled_stop_tick: Tick,
    origin: Option<&PlantEscapeOrigin>,
    rng: &mut CpuRng,
    work: &mut WorkBudget,
) -> Result<LairSurvivalPlan, PolicyError> {
    plan_hard_graph_egress_with_origin(
        observation,
        memory,
        history,
        settled_stop_tick,
        origin,
        rng,
        work,
        GraphEgressMode::RetainedStoppedOneTurn,
    )
}

/// Hard73 plus a bounded public-graph sightline choice at a proved junction.
#[allow(clippy::too_many_arguments)]
pub fn plan_hard_junction_sightline_v74_with_origin(
    observation: &Observation,
    memory: &UtilityMemory,
    history: &ObservedHazardMemory,
    settled_stop_tick: Tick,
    origin: Option<&PlantEscapeOrigin>,
    rng: &mut CpuRng,
    work: &mut WorkBudget,
) -> Result<LairSurvivalPlan, PolicyError> {
    plan_hard_graph_egress_with_origin(
        observation,
        memory,
        history,
        settled_stop_tick,
        origin,
        rng,
        work,
        GraphEgressMode::JunctionSightlineV74,
    )
}

/// Hard74 graph-egress selection with the Hard75 pre-birth farm preference.
#[allow(clippy::too_many_arguments)]
pub fn plan_hard_prebirth_farm_v75_with_origin(
    observation: &Observation,
    memory: &UtilityMemory,
    history: &ObservedHazardMemory,
    settled_stop_tick: Tick,
    origin: Option<&PlantEscapeOrigin>,
    rng: &mut CpuRng,
    work: &mut WorkBudget,
) -> Result<LairSurvivalPlan, PolicyError> {
    super::reactive_plant::plan_hard_reactive_with_modes(
        observation,
        memory,
        history,
        settled_stop_tick,
        origin,
        rng,
        work,
        GoalModes::visible_yield_prebirth_farm_opportunity(),
    )
    .map(|plan| {
        super::mob_graph_egress::prefer_graph_egress_with_selector(
            observation,
            memory,
            history,
            settled_stop_tick,
            origin,
            plan,
            work,
            super::mob_graph_egress_selector::GraphEgressSelector::JunctionSightlineV74,
        )
    })
}

#[derive(Clone, Copy)]
enum GraphEgressMode {
    MovingBranch,
    MovingBranchAndStoppedOneTurn,
    RetainedStoppedOneTurn,
    JunctionSightlineV74,
}

#[allow(clippy::too_many_arguments)]
fn plan_hard_graph_egress_with_origin(
    observation: &Observation,
    memory: &UtilityMemory,
    history: &ObservedHazardMemory,
    settled_stop_tick: Tick,
    origin: Option<&PlantEscapeOrigin>,
    rng: &mut CpuRng,
    work: &mut WorkBudget,
    mode: GraphEgressMode,
) -> Result<LairSurvivalPlan, PolicyError> {
    plan_hard_opportunity_v70_with_origin(
        observation,
        memory,
        history,
        settled_stop_tick,
        origin,
        rng,
        work,
    )
    .map(|plan| match mode {
        GraphEgressMode::MovingBranch => super::mob_graph_egress::prefer_graph_egress(
            observation,
            memory,
            history,
            settled_stop_tick,
            origin,
            plan,
            work,
        ),
        GraphEgressMode::MovingBranchAndStoppedOneTurn => {
            super::mob_graph_egress::prefer_stopped_corridor_egress(
                observation,
                memory,
                history,
                settled_stop_tick,
                origin,
                plan,
                work,
            )
        }
        GraphEgressMode::RetainedStoppedOneTurn => {
            super::mob_graph_egress::prefer_retained_stopped_corridor_egress(
                observation,
                memory,
                history,
                settled_stop_tick,
                origin,
                plan,
                work,
            )
        }
        GraphEgressMode::JunctionSightlineV74 => {
            super::mob_graph_egress::prefer_graph_egress_with_selector(
                observation,
                memory,
                history,
                settled_stop_tick,
                origin,
                plan,
                work,
                super::mob_graph_egress_selector::GraphEgressSelector::JunctionSightlineV74,
            )
        }
    })
}
