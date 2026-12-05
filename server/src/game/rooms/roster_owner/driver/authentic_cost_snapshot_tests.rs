use std::{sync::Arc, time::Instant as StdInstant};

use grenadiers_core::{
    game::{MobNavigationPolicy, SeatId, SimulationSeed, StormCloudConfig},
    protocol::{RoomCode, RoomId},
    room::{
        BoardSize, CpuDifficulty, CpuProfile, RespawnLairTuning, RoomConfiguration, RoomSettings,
        SeatControl, SpikePitTuning,
    },
};
use tokio::{sync::watch, time::Instant};

use super::super::Driver;
use super::{ObservationExclusions, ServiceDiagnosticExclusions};
use crate::{
    game::rooms::{
        RandomFill,
        cpu::{CpuController, CpuPlanner},
        roster_owner::RosterOwnerNotice,
        roster_runtime::{RosterIdentity, RosterRuntime, SpikeRuntimeEnvironment},
    },
    round_seed::RoundSeedSource,
};

fn panic_clock() -> StdInstant {
    panic!("snapshot must not read the cost clock")
}

fn driver(profile: CpuProfile) -> Driver {
    let configuration = RoomConfiguration::new(
        &[SeatControl::Human, SeatControl::Cpu],
        Some(CpuDifficulty::Hard),
        BoardSize::FifteenByThirteen,
    )
    .unwrap();
    let identity = RosterIdentity {
        id: RoomId::new("0123456789abcdef0123456789abcdef").unwrap(),
        code: RoomCode::new("ABCDEFGH").unwrap(),
        registry_serial: 9,
        configuration,
    };
    let mut runtime = RosterRuntime::new_spike_v21_opportunity_with_navigation(
        identity,
        RoomSettings::DEFAULT,
        SpikeRuntimeEnvironment {
            cloud: StormCloudConfig::Single,
            lairs: RespawnLairTuning::DEFAULT,
            spike_pits: SpikePitTuning::DEFAULT,
            navigation: MobNavigationPolicy::SightEscapeV7,
        },
        RoundSeedSource::with_entropy(|bytes| {
            bytes.fill(11);
            Ok(())
        }),
        Arc::new(|_| Ok(SimulationSeed::new([101; 32]))),
    )
    .unwrap();
    let controller = CpuController::new(
        CpuPlanner::without_workers(),
        SeatId::Two,
        9,
        [31; 32],
        profile,
    );
    let notice = runtime.current_notice().unwrap();
    let (notices, receiver) = watch::channel(RosterOwnerNotice::Publication(notice.clone()));
    drop(receiver);
    let random_fill: Arc<RandomFill> = Arc::new(|bytes| {
        bytes.fill(11);
        Ok(())
    });
    Driver::new(
        runtime,
        notice,
        notices,
        Instant::now() + std::time::Duration::from_secs(300),
        random_fill,
        vec![controller],
    )
}

#[test]
fn repeated_driver_snapshots_are_non_destructive_and_take_still_resets() {
    let mut owner = driver(CpuProfile::HARD_V70);
    owner.enable_authentic_cost_for_experiment().unwrap();

    let first = owner.snapshot_authentic_cost_for_experiment();
    let repeated = owner.snapshot_authentic_cost_for_experiment();
    let taken = owner.take_authentic_cost_for_experiment();
    let reset = owner.snapshot_authentic_cost_for_experiment();

    assert_eq!(first, repeated);
    assert_eq!(taken, first);
    assert_eq!(reset.unwrap().active, [false, true, false, false]);
    assert_eq!(reset.unwrap().observation, [Default::default(); 4]);
}

#[test]
fn driver_snapshot_rejects_open_spans_then_includes_completed_later_work() {
    let mut owner = driver(CpuProfile::HARD_V70);
    owner.enable_authentic_cost_for_experiment().unwrap();

    let began = owner.authentic_cost.begin_observation(SeatId::Two);
    let open_observation = owner.snapshot_authentic_cost_for_experiment();
    owner
        .authentic_cost
        .finish_observation(ObservationExclusions::default());
    let after_observation = owner.snapshot_authentic_cost_for_experiment();

    let began_service = owner.authentic_cost.begin_service(SeatId::Two);
    let open_service = owner.snapshot_authentic_cost_for_experiment();
    owner
        .authentic_cost
        .finish_service(ServiceDiagnosticExclusions::default());
    let after_service = owner.snapshot_authentic_cost_for_experiment();
    let repeated = owner.snapshot_authentic_cost_for_experiment();
    let taken = owner.take_authentic_cost_for_experiment();
    let reset = owner.snapshot_authentic_cost_for_experiment();

    assert!(began);
    assert_eq!(open_observation, None);
    assert_eq!(after_observation.unwrap().observation[1].calls, 1);
    assert!(began_service);
    assert_eq!(open_service, None);
    assert_eq!(after_service.unwrap().service[1].calls, 1);
    assert_eq!(repeated, after_service);
    assert_eq!(taken, after_service);
    assert_eq!(reset.unwrap().observation[1].calls, 0);
    assert_eq!(reset.unwrap().service[1].calls, 0);
}

#[test]
fn disabled_and_unsupported_driver_snapshots_read_no_clock_and_disable_is_unchanged() {
    let mut owner = driver(CpuProfile::HARD_V70);
    owner.set_authentic_observation_clock_for_test(panic_clock);
    let disabled = owner.snapshot_authentic_cost_for_experiment();
    owner.enable_authentic_cost_for_experiment().unwrap();
    let enabled = owner.snapshot_authentic_cost_for_experiment();
    let disabled_snapshot = owner.disable_authentic_cost_for_experiment();
    let after_disable = owner.snapshot_authentic_cost_for_experiment();
    assert_eq!(disabled, None);
    assert!(enabled.is_some());
    assert_eq!(disabled_snapshot, enabled);
    assert_eq!(after_disable, None);

    let mut unsupported = driver(CpuProfile::HARD_V69);
    unsupported.set_authentic_observation_clock_for_test(panic_clock);
    let enable = unsupported.enable_authentic_cost_for_experiment();
    let snapshot = unsupported.snapshot_authentic_cost_for_experiment();
    assert!(enable.is_err());
    assert_eq!(snapshot, None);
}
