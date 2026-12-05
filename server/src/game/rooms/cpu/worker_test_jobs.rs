use super::*;

pub(in crate::game::rooms::cpu) fn job(live: Arc<AtomicBool>) -> (PlanJob, Receiver<PlanResult>) {
    let (sender, receiver) = sync_channel(1);
    let observation = observation();
    let mut hazard_memory = ObservedHazardMemory::new(key());
    hazard_memory.observe(&observation).unwrap();
    (
        PlanJob {
            #[cfg(all(test, feature = "cpu-experiments"))]
            origin: None,
            policy: grenadiers_core::room::CpuPolicy::UtilityV5,
            settled_stop_tick: observation.parts().tick,
            observation,
            memory: UtilityMemory::new(key()),
            hazard_memory,
            rng: CpuRng::from_seed(key(), [4; 32]),
            escape_origin: None,
            refuge_handoff: None,
            live,
            result: sender,
        },
        receiver,
    )
}

pub(super) fn respawn_job(live: Arc<AtomicBool>) -> (PlanJob, Receiver<PlanResult>) {
    let observation = respawn_observation();
    let mut hazards = ObservedHazardMemory::new(key());
    hazards.observe(&observation).unwrap();
    let (result, receiver) = sync_channel(1);
    (
        PlanJob {
            #[cfg(all(test, feature = "cpu-experiments"))]
            origin: None,
            policy: grenadiers_core::room::CpuPolicy::UtilityV22,
            settled_stop_tick: observation.parts().tick,
            observation,
            memory: UtilityMemory::new(key()),
            hazard_memory: hazards,
            rng: CpuRng::from_seed(key(), [21; 32]),
            escape_origin: None,
            refuge_handoff: None,
            live,
            result,
        },
        receiver,
    )
}

pub(in crate::game::rooms::cpu) fn spike_job(
    policy: grenadiers_core::room::CpuPolicy,
) -> (PlanJob, Receiver<PlanResult>) {
    let observation = spike_observation();
    let mut hazards = ObservedHazardMemory::new(key());
    hazards.observe(&observation).unwrap();
    let (result, receiver) = sync_channel(1);
    (
        PlanJob {
            #[cfg(all(test, feature = "cpu-experiments"))]
            origin: None,
            policy,
            settled_stop_tick: observation.parts().tick,
            observation,
            memory: UtilityMemory::new(key()),
            hazard_memory: hazards,
            rng: CpuRng::from_seed(key(), [26; 32]),
            escape_origin: None,
            refuge_handoff: None,
            live: Arc::new(AtomicBool::new(true)),
            result,
        },
        receiver,
    )
}
