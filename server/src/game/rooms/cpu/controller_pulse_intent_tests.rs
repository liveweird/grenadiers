use super::*;

fn committed_terminal_pulse(
    profile: grenadiers_core::room::CpuProfile,
) -> (
    CpuController,
    grenadiers_core::cpu::Observation,
    grenadiers_core::cpu::routing::PoseBounds,
) {
    let mut controller = CpuController::new(
        CpuPlanner::without_workers(),
        SeatId::Two,
        7,
        [5; 32],
        profile,
    );
    controller.reset_world(3);
    let basis = hard_pulse_basis();
    assert!(controller.accept_observation(&basis));
    controller.settled_stop_tick = Some(basis.parts().tick);
    let key = key_for(&controller);
    let forecast = forecast(
        &basis,
        &ObservedHazardMemory::new(key),
        None,
        ForecastLimits::default(),
        &mut WorkBudget::new(65_536),
    )
    .unwrap();
    let (lease, contact) = certify_lair_pulse(
        &basis,
        &forecast,
        PulseRequest {
            movement: grenadiers_core::cpu::MovementIntent::Direction(Direction::West),
            hold_ticks: 12,
            start_window: TickWindow {
                start: Tick(21),
                end: Tick(22),
            },
            stopped_safe_until: Tick(50),
            mode: RouteMode::CertifiedOnly,
            settled_stop_tick: Tick(20),
        },
        &mut WorkBudget::new(65_536),
    )
    .unwrap();
    let final_pose = lease.pose_after(12);
    let strategic = test_strategy();
    let mut memory_rng = CpuRng::from_seed(key, [4; 32]);
    let next_memory = plan(
        &crate::game::rooms::cpu::tests::observation(),
        &UtilityMemory::new(key),
        &mut memory_rng,
        &mut WorkBudget::new(256),
    )
    .unwrap()
    .next_memory
    .with_strategic_intent(strategic);
    assert!(next_memory.route().iter().any(Option::is_some));
    let intent = Intent::moving(Direction::West);
    let pulse_decision = decision(&controller);
    inject_plan_with_contact(
        &mut controller,
        pulse_decision,
        SurvivalPlan {
            control: ControlPlan {
                intent,
                hold_ticks: 12,
                next_memory,
            },
            lease: Some(lease),
            execution: None,
        },
        basis.clone(),
        CpuRng::from_seed(key, [8; 32]),
        Some(contact),
    );
    let accepted = controller.poll(Tick(20), 4).unwrap();
    controller.on_movement_admitted();
    controller.commit(accepted, intent);
    assert!(
        controller
            .memory
            .unwrap()
            .route()
            .iter()
            .any(Option::is_some)
    );
    (controller, basis, final_pose)
}

fn hard_pulse_basis() -> grenadiers_core::cpu::Observation {
    let base = crate::game::rooms::cpu::tests::spike_observation();
    let environment = base.environment().unwrap().clone();
    let mut parts = base.into_parts();
    let cells =
        grenadiers_core::game::lair_layout_v1(grenadiers_core::room::BoardSize::FifteenByThirteen);
    for cell in cells {
        let index =
            usize::from(cell.row) * usize::from(parts.arena.width) + usize::from(cell.column);
        parts.arena.terrain[index] = grenadiers_core::game::Terrain::Wall;
    }
    let lairs = cells
        .into_iter()
        .map(|cell| grenadiers_core::game::LairStatusView {
            cell,
            next_spawn_at: Some(Tick(300)),
            living_mobs: 0,
        })
        .collect();
    grenadiers_core::cpu::Observation::new_rules_v10(
        parts,
        environment,
        Some(grenadiers_core::cpu::ObservedRespawnLairs::new(
            grenadiers_core::room::RespawnLairConfig::Enabled(
                grenadiers_core::room::RespawnLairSettings::new(5).unwrap(),
            ),
            lairs,
            Vec::new(),
        )),
        None,
    )
    .unwrap()
}

fn terminal_stop_with_new_block(
    basis: &grenadiers_core::cpu::Observation,
    final_pose: grenadiers_core::cpu::routing::PoseBounds,
) -> grenadiers_core::cpu::Observation {
    basis
        .clone()
        .map_parts(|parts| {
            parts.tick = Tick(33);
            parts.rules.running_updates += 13;
            parts.rules.remaining_ticks -= 13;
            parts.arena.blocks.push(CellId::new(5, 5));
            let grenadiers_core::cpu::ObservedActor::Visible(cpu) =
                &mut parts.actors[SeatId::Two.index()]
            else {
                unreachable!()
            };
            cpu.position = final_pose.min();
            cpu.heading = [
                Direction::North,
                Direction::East,
                Direction::South,
                Direction::West,
            ]
            .into_iter()
            .find(|direction| {
                let bit = match direction {
                    Direction::North => 1,
                    Direction::East => 2,
                    Direction::South => 4,
                    Direction::West => 8,
                };
                final_pose.heading_mask() & bit != 0
            })
            .unwrap();
        })
        .unwrap()
}

#[test]
fn only_retained_guidance_profiles_accept_a_fresh_confirmed_terminal_stop() {
    for (profile, expected) in [
        (grenadiers_core::room::CpuProfile::HARD_V72, false),
        (grenadiers_core::room::CpuProfile::HARD_V73, true),
        (grenadiers_core::room::CpuProfile::HARD_V74, true),
        (grenadiers_core::room::CpuProfile::HARD_V75, true),
    ] {
        let (mut controller, basis, final_pose) = committed_terminal_pulse(profile);
        controller.on_stop_admitted(Tick(32));
        let stopped = terminal_stop_with_new_block(&basis, final_pose);
        assert!(controller.accept_observation(&stopped));
        assert_eq!(controller.settled_stop_tick, Some(Tick(33)));
        assert_eq!(
            controller.retains_terminal_graph_guidance(&stopped, Tick(33)),
            expected
        );
    }
}

#[test]
fn retained_guidance_profiles_still_revoke_pulse_pending_and_execution_authority() {
    for profile in [
        grenadiers_core::room::CpuProfile::HARD_V73,
        grenadiers_core::room::CpuProfile::HARD_V74,
        grenadiers_core::room::CpuProfile::HARD_V75,
    ] {
        let (mut controller, basis, final_pose) = committed_terminal_pulse(profile);
        controller.on_stop_admitted(Tick(32));
        let stopped = terminal_stop_with_new_block(&basis, final_pose);
        assert!(controller.accept_observation(&stopped));
        assert!(controller.committed_contact.is_some());
        assert_eq!(
            controller.validate_contact(&stopped, Tick(33)),
            Some(super::super::contact::ContactStatus::Continue)
        );
        let (sender, receiver) = sync_channel(1);
        controller.pending = Some(Pending {
            decision: grenadiers_core::cpu::DecisionId {
                world: stopped.parts().world,
                command_epoch: 4,
                observation_tick: Tick(33),
                checked_request_serial: 2,
            },
            receiver,
            live: Arc::new(AtomicBool::new(true)),
            completed: None,
            refuge_handoff: None,
            continuation: None,
        });
        assert!(controller.retains_terminal_graph_guidance(&stopped, Tick(33)));
        assert_eq!(
            controller.validate_pulse(&stopped, Tick(33)),
            Some(PulseStatus::Invalidated)
        );
        assert!(controller.committed_pulse.is_none());
        assert!(controller.committed_contact.is_none());
        assert!(!controller.has_pending());
        assert_eq!(
            controller.memory.unwrap().strategic_intent(),
            Some(test_strategy())
        );
        assert!(
            controller
                .memory
                .unwrap()
                .route()
                .iter()
                .all(Option::is_none)
        );
        drop(sender);
    }
}

#[test]
fn cpu24_pulse_invalidation_retains_strategy_but_revokes_pulse_authority() {
    let mut controller = controller();
    let basis = crate::game::rooms::cpu::tests::observation();
    assert!(controller.accept_observation(&basis));
    controller.settled_stop_tick = Some(basis.parts().tick);
    let key = key_for(&controller);
    let forecast = forecast(
        &basis,
        &ObservedHazardMemory::new(key),
        None,
        ForecastLimits::default(),
        &mut WorkBudget::new(65_536),
    )
    .unwrap();
    let lease = certify_pulse(
        &basis,
        &forecast,
        PulseRequest {
            movement: grenadiers_core::cpu::MovementIntent::Direction(Direction::West),
            hold_ticks: 12,
            start_window: TickWindow {
                start: Tick(21),
                end: Tick(22),
            },
            stopped_safe_until: Tick(50),
            mode: RouteMode::CertifiedOnly,
            settled_stop_tick: Tick(20),
        },
        &mut WorkBudget::new(65_536),
    )
    .unwrap();
    let strategic = test_strategy();
    let intent = Intent::moving(Direction::West);
    let pulse_decision = decision(&controller);
    inject_plan(
        &mut controller,
        pulse_decision,
        SurvivalPlan {
            control: ControlPlan {
                intent,
                hold_ticks: 12,
                next_memory: UtilityMemory::new(key).with_strategic_intent(strategic),
            },
            lease: Some(lease),
            execution: None,
        },
        basis.clone(),
        CpuRng::from_seed(key, [8; 32]),
    );
    let accepted = controller.poll(Tick(20), 4).unwrap();
    controller.commit(accepted, intent);
    let invalid = basis
        .map_parts(|parts| {
            let grenadiers_core::cpu::ObservedActor::Visible(cpu) = &mut parts.actors[1] else {
                unreachable!()
            };
            cpu.position = Position::center(CellId::new(11, 9));
        })
        .unwrap();
    assert_eq!(
        controller.validate_pulse(&invalid, Tick(20)),
        Some(PulseStatus::Invalidated)
    );
    assert!(controller.committed_pulse.is_none());
    assert_eq!(
        controller.memory.unwrap().strategic_intent(),
        Some(strategic)
    );
    assert!(
        controller
            .memory
            .unwrap()
            .route()
            .iter()
            .all(Option::is_none)
    );
}
