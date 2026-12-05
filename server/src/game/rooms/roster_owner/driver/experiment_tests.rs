use std::sync::Arc;

use grenadiers_core::{
    game::{EnabledItems, MobNavigationPolicy, SeatId, SimulationSeed, StormCloudConfig},
    protocol::{RoomCode, RoomId},
    room::{
        BoardSize, CpuDifficulty, CpuProfile, RespawnLairTuning, RoomConfiguration, RoomSettings,
        SeatControl, SpikePitTuning,
    },
};
use tokio::{sync::watch, time::Instant};

use super::Driver;
use crate::{
    game::rooms::{
        RandomFill,
        cpu::{CpuController, CpuPlanner},
        roster_owner::RosterOwnerNotice,
        roster_runtime::{
            EvaluationOperation, RosterAction, RosterIdentity, RosterRuntime, RosterRuntimeError,
            SpikeRuntimeEnvironment,
        },
    },
    round_seed::RoundSeedSource,
};

#[test]
fn human_cpu_output_experiment_has_an_explicit_fallible_opt_in() {
    let enable: fn(&mut Driver) -> Result<(), RosterRuntimeError> =
        Driver::enable_human_cpu_output_for_experiment;
    let _ = enable;
}

#[test]
fn human_output_mode_requires_distinct_human_controllers_and_no_optional_items() {
    let mut empty = driver(
        &[SeatControl::Human, SeatControl::Human],
        None,
        EnabledItems::EMPTY,
        &[],
    );
    assert_eq!(
        empty.enable_human_cpu_output_for_experiment(),
        Err(RosterRuntimeError::UnsupportedConfiguration)
    );
    let mut duplicate = driver(
        &[SeatControl::Human, SeatControl::Human],
        None,
        EnabledItems::EMPTY,
        &[SeatId::Two, SeatId::Two],
    );
    assert_eq!(
        duplicate.enable_human_cpu_output_for_experiment(),
        Err(RosterRuntimeError::UnsupportedConfiguration)
    );
    let mut cpu_seat = driver(
        &[SeatControl::Human, SeatControl::Cpu],
        Some(CpuDifficulty::Hard),
        EnabledItems::EMPTY,
        &[SeatId::Two],
    );
    assert_eq!(
        cpu_seat.enable_human_cpu_output_for_experiment(),
        Err(RosterRuntimeError::UnsupportedConfiguration)
    );
    let mut optional_items = driver(
        &[SeatControl::Human, SeatControl::Human],
        None,
        EnabledItems::PUNCH,
        &[SeatId::Two],
    );
    assert_eq!(
        optional_items.enable_human_cpu_output_for_experiment(),
        Err(RosterRuntimeError::UnsupportedConfiguration)
    );
}

#[test]
fn human_output_records_ordinary_actions_and_rejects_disabled_equipment_without_recording() {
    let mut driver = running_driver(
        &[SeatControl::Human, SeatControl::Human],
        None,
        &[SeatId::Two],
    );
    driver.enable_human_cpu_output_for_experiment().unwrap();
    driver.runtime.enable_evaluation_trace_for_test();
    let epoch = driver.runtime.lifecycle().round_attempt();
    driver
        .submit_cpu_output(SeatId::Two, epoch, RosterAction::Movement(None))
        .unwrap();
    assert_eq!(
        driver.runtime.drain_evaluation_trace_for_test().unwrap(),
        [EvaluationOperation::HumanAction {
            seat: SeatId::Two,
            epoch,
            action: RosterAction::Movement(None),
        }]
    );
    assert_eq!(driver.next_cpu_manual_action(SeatId::Two), Some(1));
    assert_eq!(driver.next_cpu_manual_action(SeatId::Two), Some(2));
    assert_eq!(
        driver.submit_cpu_output(SeatId::Two, epoch, RosterAction::Equipment(2)),
        Err(RosterRuntimeError::InvalidPhase)
    );
    assert_eq!(
        driver.human_cpu_output_rejections_for_experiment(),
        [0, 1, 0, 0]
    );
    assert!(
        driver
            .runtime
            .drain_evaluation_trace_for_test()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn hard70_native_and_human_output_have_the_same_physical_input_tape() {
    let (mut native, native_planner) = running_driver_with_planner(
        &[SeatControl::Human, SeatControl::Cpu],
        Some(CpuDifficulty::Hard),
        &[SeatId::Two],
    );
    let (mut laboratory, laboratory_planner) = running_driver_with_planner(
        &[SeatControl::Human, SeatControl::Human],
        None,
        &[SeatId::Two],
    );
    laboratory.enable_human_cpu_output_for_experiment().unwrap();
    assert_eq!(
        native.runtime.state_for_test(),
        laboratory.runtime.state_for_test()
    );
    let mut native_tape = Vec::new();
    let mut laboratory_tape = Vec::new();
    for _ in 0..180 {
        native_planner.pump_for_test(usize::MAX);
        laboratory_planner.pump_for_test(usize::MAX);
        native.tick(Instant::now()).unwrap();
        laboratory.tick(Instant::now()).unwrap();
        native_tape.push(format!(
            "{:?}",
            native.runtime.last_step_trace_for_test().unwrap().0
        ));
        laboratory_tape.push(format!(
            "{:?}",
            laboratory.runtime.last_step_trace_for_test().unwrap().0
        ));
    }
    assert_eq!(native_tape, laboratory_tape);
    assert_eq!(
        native.runtime.state_for_test(),
        laboratory.runtime.state_for_test()
    );
}

#[path = "wait_witness_tests.rs"]
mod wait_witness_tests;

#[path = "submission_cost_experiment_tests.rs"]
mod submission_cost_experiment_tests;

fn running_driver(
    controls: &[SeatControl],
    difficulty: Option<CpuDifficulty>,
    cpu_seats: &[SeatId],
) -> Driver {
    running_driver_with_planner(controls, difficulty, cpu_seats).0
}

fn running_driver_with_planner(
    controls: &[SeatControl],
    difficulty: Option<CpuDifficulty>,
    cpu_seats: &[SeatId],
) -> (Driver, CpuPlanner) {
    let (mut driver, planner) =
        driver_with_planner(controls, difficulty, EnabledItems::EMPTY, cpu_seats);
    for seat in controls.iter().enumerate().filter_map(|(index, control)| {
        (*control == SeatControl::Human).then_some(SeatId::ALL[index])
    }) {
        let admission = driver.runtime.prepare_join(seat).unwrap();
        driver.runtime.commit_admission(admission);
    }
    for seat in controls.iter().enumerate().filter_map(|(index, control)| {
        (*control == SeatControl::Human).then_some(SeatId::ALL[index])
    }) {
        driver
            .runtime
            .action(
                seat,
                1,
                RosterAction::Ready {
                    ready: true,
                    settings_revision: 1,
                },
            )
            .unwrap();
    }
    for _ in 0..grenadiers_core::room::COUNTDOWN_TICKS {
        driver.runtime.settle_boundary([None; 4]).unwrap();
    }
    let notice = driver.runtime.current_notice().unwrap();
    driver.publish(notice);
    (driver, planner)
}

fn driver(
    controls: &[SeatControl],
    difficulty: Option<CpuDifficulty>,
    enabled_items: EnabledItems,
    cpu_seats: &[SeatId],
) -> Driver {
    driver_with_planner(controls, difficulty, enabled_items, cpu_seats).0
}

fn driver_with_planner(
    controls: &[SeatControl],
    difficulty: Option<CpuDifficulty>,
    enabled_items: EnabledItems,
    cpu_seats: &[SeatId],
) -> (Driver, CpuPlanner) {
    let configuration =
        RoomConfiguration::new(controls, difficulty, BoardSize::FifteenByThirteen).unwrap();
    let identity = RosterIdentity {
        id: RoomId::new("0123456789abcdef0123456789abcdef").unwrap(),
        code: RoomCode::new("ABCDEFGH").unwrap(),
        registry_serial: 9,
        configuration,
    };
    let mut runtime = RosterRuntime::new_spike_v21_opportunity_with_navigation(
        identity,
        RoomSettings::DEFAULT.with_enabled_items(enabled_items),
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
    let planner = CpuPlanner::without_workers();
    let cpus = cpu_seats
        .iter()
        .map(|&seat| CpuController::new(planner.clone(), seat, 9, [31; 32], CpuProfile::HARD_V70))
        .collect();
    let notice = runtime.current_notice().unwrap();
    let (notices, receiver) = watch::channel(RosterOwnerNotice::Publication(notice.clone()));
    drop(receiver);
    let random_fill: Arc<RandomFill> = Arc::new(|bytes| {
        bytes.fill(11);
        Ok(())
    });
    (
        Driver::new(
            runtime,
            notice,
            notices,
            Instant::now() + std::time::Duration::from_secs(300),
            random_fill,
            cpus,
        ),
        planner,
    )
}
