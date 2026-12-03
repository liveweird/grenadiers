use super::*;
use crate::protocol::Counter;

#[test]
fn closed_client_corpus_checks_required_bounded_drop_multiplier() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../api/fixtures/gameplay-v21-client-conformance.json"
    )))
    .unwrap();
    for case in corpus["validMessages"].as_array().unwrap() {
        let encoded = serde_json::to_string(&case["value"]).unwrap();
        assert!(parse_client_message(&encoded).is_ok(), "{}", case["caseId"]);
    }
    for case in corpus["invalidMessages"].as_array().unwrap() {
        let encoded = serde_json::to_string(&case["value"]).unwrap();
        assert!(
            parse_client_message(&encoded).is_err(),
            "{}",
            case["caseId"]
        );
    }

    for case in corpus["validMessages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| case["value"]["type"] == "updateSettings")
    {
        let encoded = serde_json::to_string(&case["value"]).unwrap();
        assert!(crate::protocol::v20::parse_client_message(&encoded).is_err());
    }
}

#[test]
fn server_fixture_is_the_v20_shape_with_v21_settings_identity() {
    let mut shared =
        serde_json::to_value(crate::protocol::v19::server_conformance_tests::corpus()).unwrap();
    shared["producer"] = serde_json::Value::String(
        "Rust gameplay v21 typed projection; ContactV2 is a closed transport identity with explicit Bomb Capacity drop weighting".into(),
    );
    shared["validMessages"][0]["caseId"] = serde_json::Value::String("v21-authenticated".into());
    shared["validMessages"][0]["value"]["protocolVersion"] = serde_json::json!(21);
    insert_drop_multiplier(&mut shared);
    let expected: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../api/fixtures/gameplay-v21-server-conformance.json"
    )))
    .unwrap();
    assert_eq!(shared, expected);
    assert_eq!(
        serde_json::to_value(GameServerMessage::Authenticated {
            protocol_version: GameplayVersion,
        })
        .unwrap(),
        serde_json::json!({"type": "authenticated", "protocolVersion": 21})
    );
}

fn insert_drop_multiplier(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Array(values) => {
            for value in values {
                insert_drop_multiplier(value);
            }
        }
        serde_json::Value::Object(fields) => {
            if fields.contains_key("startingSpeedLevel")
                && fields.contains_key("bombFuseTicks")
                && fields.contains_key("enabledItems")
                && fields.contains_key("environment")
            {
                fields.insert("bombCapacityDropMultiplier".into(), serde_json::json!(5));
            }
            for value in fields.values_mut() {
                insert_drop_multiplier(value);
            }
        }
        _ => {}
    }
}

#[test]
fn weighted_binding_accepts_typed_settings_and_old_v20_rejects_them() {
    use crate::game::{
        ActorInit, ArenaGenerationConfig, EnabledItems, PlayerCount, Position, RoundAssignment,
        RulesConfig, SeatId, SpeedLevel, StormCloudConfig, World,
        generate_weighted_multiplayer_arena,
    };
    use crate::room::{
        BoardSize as DomainBoard, BombCapacityDropMultiplier, RespawnLairConfig, RoomSettings,
        SpikePitConfig,
    };

    let multiplier = BombCapacityDropMultiplier::DEFAULT;
    let generated = generate_weighted_multiplayer_arena(
        [21; 32],
        EnabledItems::EMPTY,
        ArenaGenerationConfig {
            player_count: PlayerCount::Two,
            board: DomainBoard::FifteenByThirteen,
            assignment: RoundAssignment::first(),
        },
        multiplier,
    )
    .unwrap();
    let generation = generated.record();
    let (world, _) = World::from_generated(generated).unwrap();
    let spawns = world.arena().spawns().to_vec();
    let actors = SeatId::DUEL.map(|seat| ActorInit {
        id: crate::game::EntityId(21 + seat.index() as u32),
        seat,
        position: Position::center(spawns[seat.index()]),
        heading: crate::game::Direction::East,
        speed: SpeedLevel::Base,
    });
    let domain_settings = RoomSettings::DEFAULT.with_bomb_capacity_drop_multiplier(multiplier);
    let rules = RulesConfig::environment_v10(
        domain_settings,
        StormCloudConfig::Disabled,
        RespawnLairConfig::Disabled,
        SpikePitConfig::Disabled,
    )
    .with_punch_activation_policy(crate::game::PunchActivationPolicy::ContactV2);
    let state = crate::game::State::new(rules, world, actors).unwrap();
    let capture = capture_expanded(&state, &[]).unwrap();
    let legacy = crate::protocol::v19::server_conformance_tests::room(
        state.tick().0,
        RoomPhase::Running,
        false,
    );
    let settings = super::RoomSettings::new(
        legacy.settings.base,
        legacy.settings.environment,
        multiplier,
    );
    let room = RoomView::from_v20(legacy, settings);

    bind_expanded(&room, Counter::new(1).unwrap(), &capture, generation).unwrap();
    assert!(
        crate::protocol::v20::bind_expanded(
            &room.legacy_view(),
            Counter::new(1).unwrap(),
            &capture,
            generation,
        )
        .is_err()
    );
}

#[test]
fn weighted_binding_accepts_immediate_calm_mob_reward_after_raised_pit_death() {
    use crate::game::{
        ActorInit, ArenaGenerationConfig, Direction, EnabledItems, EntityId, MobRewardPolicy,
        PlayerCount, Position, PunchActivationPolicy, RoundAssignment, RulesConfig, SeatId,
        SimulationSeed, SpeedLevel, SpikePitPhase, StormCloudConfig, Tick, World,
        generate_weighted_multiplayer_arena,
    };
    use crate::room::{
        BoardSize as DomainBoard, BombCapacityDropMultiplier, CpuDifficulty, LairRoomConfiguration,
        LairSettings, LairTuning, RespawnLairConfig, RespawnLairSettings,
        RoomConfiguration as DomainConfiguration, RoomSettings as DomainSettings, SeatControl,
        SpikePitConfig, SpikePitSettings, SpikePitTuning, SpikeRoomConfiguration,
    };

    let multiplier = BombCapacityDropMultiplier::DEFAULT;
    let generated = generate_weighted_multiplayer_arena(
        [31; 32],
        EnabledItems::EMPTY,
        ArenaGenerationConfig {
            player_count: PlayerCount::Two,
            board: DomainBoard::FifteenByThirteen,
            assignment: RoundAssignment::first(),
        },
        multiplier,
    )
    .unwrap();
    let generation = generated.record();
    let (world, _) = World::from_generated(generated).unwrap();
    let spawns = world.arena().spawns().to_vec();
    let actors = SeatId::DUEL.map(|seat| ActorInit {
        id: EntityId(31 + seat.index() as u32),
        seat,
        position: Position::center(spawns[seat.index()]),
        heading: Direction::East,
        speed: SpeedLevel::Base,
    });
    let pit_settings = SpikePitSettings::new(6, 60).unwrap();
    let domain_settings = DomainSettings::DEFAULT.with_bomb_capacity_drop_multiplier(multiplier);
    let rules = RulesConfig::environment_v10(
        domain_settings,
        StormCloudConfig::Disabled,
        RespawnLairConfig::Enabled(RespawnLairSettings::new(5).unwrap()),
        SpikePitConfig::Enabled(pit_settings),
    )
    .with_mob_reward_policy(MobRewardPolicy::BasicUpgradeV1)
    .with_punch_activation_policy(PunchActivationPolicy::ContactV2);
    let mut state = crate::game::State::new_at_tick_with_assignment_and_seed(
        rules,
        world,
        actors,
        Tick(0),
        RoundAssignment::first(),
        SimulationSeed::new([32; 32]),
    )
    .unwrap();
    let pit = state.spike_pits().unwrap()[0].cell;
    state.set_test_actor_pose(SeatId::One, Position::center(pit), Direction::East);
    state.step(&[]).unwrap();
    state.set_test_actor_pose(SeatId::One, Position::center(spawns[0]), Direction::East);
    while state.spike_pits().unwrap()[0].phase != SpikePitPhase::Raised {
        state.step(&[]).unwrap();
    }
    state.insert_test_mob(EntityId(90), Position::center(pit), Direction::East);
    state.step(&[]).unwrap();

    let capture = capture_expanded(&state, &[]).unwrap();
    let mut legacy = crate::protocol::v19::server_conformance_tests::room(
        state.tick().0,
        RoomPhase::Running,
        true,
    );
    legacy.settings.environment.lairs.enabled = true;
    legacy.settings.environment.lairs.spawn_seconds = 5;
    let base = DomainConfiguration::new(
        &[SeatControl::Human, SeatControl::Cpu],
        Some(CpuDifficulty::Hard),
        DomainBoard::FifteenByThirteen,
    )
    .unwrap();
    legacy.configuration =
        crate::protocol::v19::RoomConfiguration::from_domain(SpikeRoomConfiguration::new(
            LairRoomConfiguration::new(
                base,
                StormCloudConfig::Disabled,
                LairTuning::new(true, LairSettings::new(5, 1).unwrap()),
            ),
            SpikePitTuning::new(true, pit_settings),
        ))
        .unwrap();
    let settings = super::RoomSettings::new(
        legacy.settings.base,
        legacy.settings.environment,
        multiplier,
    );
    let room = RoomView::from_v20(legacy, settings);

    bind_expanded_with_mob_rewards(
        &room,
        Counter::new(1).unwrap(),
        &capture,
        generation,
        crate::game::ArenaConstructionProfile::WeightedV6,
        MobRewardPolicy::BasicUpgradeV1,
    )
    .unwrap();
}
