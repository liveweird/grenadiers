use std::collections::{BTreeMap, BTreeSet};

use super::mob_rewards::mob_reward_kind;
use super::{ActorInit, State, StateError};
use crate::game::{
    BombTrigger, CellId, Direction, EnabledItems, EntityId, MobRewardPolicy, Pickup, PickupKind,
    Position, RoundAssignment, RulesConfig, SeatId, SimulationSeed, SpeedLevel, StepError,
    StormCloudConfig, Tick, World, fixed_arena,
};
use crate::room::{
    RespawnLairConfig, RespawnLairSettings, RoomSettings, SpikePitConfig, SpikePitSettings,
};

const ORIGIN: CellId = CellId::new(3, 3);

pub(super) fn actors() -> [ActorInit; 2] {
    let arena = fixed_arena();
    SeatId::DUEL.map(|seat| ActorInit {
        id: EntityId(10 + seat.index() as u32),
        seat,
        position: Position::center(arena.spawns()[seat.index()]),
        heading: Direction::East,
        speed: SpeedLevel::Base,
    })
}

fn rules(policy: MobRewardPolicy) -> RulesConfig {
    rules_with(policy, RoomSettings::DEFAULT, SpikePitConfig::Disabled)
}

pub(super) fn rules_with(
    policy: MobRewardPolicy,
    settings: RoomSettings,
    spike_pits: SpikePitConfig,
) -> RulesConfig {
    RulesConfig::environment_v10(
        settings,
        StormCloudConfig::Disabled,
        RespawnLairConfig::Enabled(RespawnLairSettings::new(5).unwrap()),
        spike_pits,
    )
    .with_mob_reward_policy(policy)
}

fn state(policy: MobRewardPolicy) -> State {
    let mut world = World::new(fixed_arena());
    world.arena.remove_blocks(&BTreeSet::from([ORIGIN]));
    State::new_at_tick_with_assignment_and_seed(
        rules(policy),
        world,
        actors(),
        Tick(0),
        RoundAssignment::first(),
        SimulationSeed::new([7; 32]),
    )
    .unwrap()
}

pub(super) fn assert_immediate_capture_valid(game: &State) {
    crate::protocol::v21::capture_expanded(game, &[]).unwrap();
}

#[test]
fn enabled_rewards_require_simulation_randomness_even_when_all_items_are_off() {
    assert_eq!(
        State::new(rules(MobRewardPolicy::BasicUpgradeV1), World::new(fixed_arena()), actors()),
        Err(StateError::MissingSimulationRandomness)
    );
}

#[test]
fn reward_policy_is_inert_before_rules_ten() {
    let mut arena = fixed_arena();
    arena.remove_blocks(&BTreeSet::from([ORIGIN]));
    let legacy_rules = RulesConfig::environment_v9(
        RoomSettings::DEFAULT,
        StormCloudConfig::Disabled,
        RespawnLairConfig::Enabled(RespawnLairSettings::new(5).unwrap()),
    )
    .with_mob_reward_policy(MobRewardPolicy::BasicUpgradeV1);
    let mut game = State::new(legacy_rules, World::new(arena), actors()).unwrap();
    game.insert_test_mob(EntityId(50), Position::center(ORIGIN), Direction::East);
    game.insert_test_flame(ORIGIN, Tick(2));

    game.step(&[]).unwrap();

    assert!(game.world.pickups.iter().next().is_none());
    assert!(game.pending_mob_rewards.is_empty());
}

#[test]
fn fire_death_reward_stays_pending_at_death_cell_until_overlapping_flames_clear() {
    let mut game = state(MobRewardPolicy::BasicUpgradeV1);
    game.insert_test_mob(EntityId(50), Position::center(ORIGIN), Direction::East);
    game.insert_test_flame(ORIGIN, Tick(4));

    game.step(&[]).unwrap();

    assert!(game.mobs().iter().all(|mob| mob.id != EntityId(50)));
    assert_eq!(game.world.pickups.pending.len(), 1);
    assert!(game.world.exposed_pickups().is_empty());
    assert!(game.world.pickups.pending.contains_key(&ORIGIN));
    assert!(game.world.pickups.pending.values().all(|pickup| matches!(
        pickup.kind(),
        PickupKind::BombCapacity | PickupKind::BlastRange | PickupKind::MovementSpeed
    )));
    assert_immediate_capture_valid(&game);

    game.step(&[]).unwrap();
    game.step(&[]).unwrap();
    assert!(game.world.pickups.pending.contains_key(&ORIGIN));
    assert!(game.world.exposed_pickups().is_empty());

    game.set_test_actor_pose(SeatId::One, Position::center(ORIGIN), Direction::East);
    let report = game.step(&[]).unwrap();
    assert!(game.world.pickups.pending.is_empty());
    assert!(game.world.exposed_pickups().is_empty());
    assert!(report.events.iter().any(|event| matches!(
        event.kind,
        crate::game::StepEventKind::PickupCollected { seat: SeatId::One, .. }
    )));
}

#[test]
fn disabled_policy_preserves_legacy_random_stream_and_creates_no_reward() {
    let mut game = state(MobRewardPolicy::Disabled);
    game.insert_test_mob(EntityId(50), Position::center(ORIGIN), Direction::East);
    game.insert_test_flame(ORIGIN, Tick(2));
    let before = game.randomness.as_ref().unwrap().words_consumed();

    game.step(&[]).unwrap();

    assert_eq!(game.randomness.as_ref().unwrap().words_consumed(), before);
    assert!(game.world.pickups.iter().next().is_none());
}

#[test]
fn one_actual_death_cannot_enqueue_twice_and_retrying_placement_uses_no_rng() {
    let mut game = state(MobRewardPolicy::BasicUpgradeV1);
    game.insert_test_mob(EntityId(50), Position::center(ORIGIN), Direction::East);
    let killed = BTreeSet::from([EntityId(50)]);
    game.kill_mobs_for_rewards(&killed, Tick(1)).unwrap();
    game.kill_mobs_for_rewards(&killed, Tick(1)).unwrap();
    assert_eq!(game.pending_mob_rewards.len(), 1);

    let words = game.randomness.as_ref().unwrap().words_consumed();
    let all_floor = (0..game.world.arena.height())
        .flat_map(|row| (0..game.world.arena.width()).map(move |column| CellId::new(column, row)))
        .filter(|&cell| game.world.arena.terrain(cell) == Some(crate::game::Terrain::Floor))
        .collect::<BTreeSet<_>>();
    for cell in all_floor {
        game.world
            .pickups
            .exposed
            .insert(cell, Pickup::new(PickupKind::BombCapacity));
    }
    game.flush_pending_mob_rewards(Tick(1));
    game.flush_pending_mob_rewards(Tick(2));

    assert_eq!(game.pending_mob_rewards.len(), 1);
    assert_eq!(game.randomness.as_ref().unwrap().words_consumed(), words);
}

#[test]
fn simultaneous_same_cell_deaths_preserve_existing_pickups_and_place_two_rewards() {
    let mut game = state(MobRewardPolicy::BasicUpgradeV1);
    game.world.arena.remove_blocks(&BTreeSet::from([
        CellId::new(3, 2),
        CellId::new(2, 3),
        CellId::new(4, 3),
        CellId::new(3, 4),
    ]));
    game.world
        .pickups
        .exposed
        .insert(ORIGIN, Pickup::new(PickupKind::MovementSpeed));
    game.insert_test_mob(EntityId(50), Position::center(ORIGIN), Direction::East);
    game.insert_test_mob(EntityId(51), Position::center(ORIGIN), Direction::West);

    game.kill_mobs_for_rewards(&BTreeSet::from([EntityId(50), EntityId(51)]), Tick(1))
        .unwrap();
    game.flush_pending_mob_rewards(Tick(1));

    assert_eq!(
        game.world.exposed_pickups().get(&ORIGIN).unwrap().kind(),
        PickupKind::MovementSpeed
    );
    assert_eq!(game.world.exposed_pickups().len(), 3);
    assert!(!game.world.pickups.pending.contains_key(&ORIGIN));
    assert!(
        game.world
            .pickups
            .exposed
            .contains_key(&CellId::new(3, 2)),
        "equal-distance placement must break ties by row, then column"
    );
    assert_eq!(
        game.world
            .pickups
            .exposed
            .keys()
            .copied()
            .collect::<BTreeSet<_>>()
            .len(),
        3
    );
    assert_immediate_capture_valid(&game);
}

#[test]
fn identical_seed_and_deaths_produce_identical_rewards_and_state() {
    let mut first = state(MobRewardPolicy::BasicUpgradeV1);
    first.insert_test_mob(EntityId(50), Position::center(ORIGIN), Direction::East);
    first.insert_test_flame(ORIGIN, Tick(2));
    let mut second = first.clone();

    let first_report = first.step(&[]).unwrap();
    let second_report = second.step(&[]).unwrap();

    assert_eq!(first_report, second_report);
    assert_eq!(first, second);
}

#[test]
fn placement_excludes_oil_and_every_spike_pit_cell() {
    let mut arena = fixed_arena();
    arena.remove_blocks(&BTreeSet::from([ORIGIN]));
    let world = World::with_pickups_and_oil(
        arena,
        BTreeMap::new(),
        BTreeMap::new(),
        BTreeMap::new(),
        BTreeMap::from([(ORIGIN, crate::game::OilState::Unlit)]),
    )
    .unwrap();
    let mut oil = State::new_at_tick_with_assignment_and_seed(
        rules_with(
            MobRewardPolicy::BasicUpgradeV1,
            RoomSettings::DEFAULT.with_enabled_items(EnabledItems::OIL_BARREL),
            SpikePitConfig::Disabled,
        ),
        world,
        actors(),
        Tick(0),
        RoundAssignment::first(),
        SimulationSeed::new([7; 32]),
    )
    .unwrap();
    oil.insert_test_mob(EntityId(50), Position::center(ORIGIN), Direction::East);
    oil.kill_mobs_for_rewards(&BTreeSet::from([EntityId(50)]), Tick(1))
        .unwrap();
    oil.flush_pending_mob_rewards(Tick(1));
    assert!(!oil.world.exposed_pickups().contains_key(&ORIGIN));
    assert_immediate_capture_valid(&oil);

    let mut pit_arena = fixed_arena();
    pit_arena.remove_blocks(&BTreeSet::from([ORIGIN]));
    let mut pit = State::new_at_tick_with_assignment_and_seed(
        rules_with(
            MobRewardPolicy::BasicUpgradeV1,
            RoomSettings::DEFAULT,
            SpikePitConfig::Enabled(SpikePitSettings::DEFAULT),
        ),
        World::new(pit_arena),
        actors(),
        Tick(0),
        RoundAssignment::first(),
        SimulationSeed::new([7; 32]),
    )
    .unwrap();
    pit.set_test_spike_pit_cell(0, ORIGIN);
    pit.insert_test_mob(EntityId(50), Position::center(ORIGIN), Direction::East);
    pit.kill_mobs_for_rewards(&BTreeSet::from([EntityId(50)]), Tick(1))
        .unwrap();
    pit.flush_pending_mob_rewards(Tick(1));
    assert!(!pit.world.exposed_pickups().contains_key(&ORIGIN));
    assert_immediate_capture_valid(&pit);
}

#[test]
fn post_explosion_fire_death_is_immediately_capturable_as_pending_at_death_cell() {
    let mut game = state(MobRewardPolicy::BasicUpgradeV1);
    game.insert_test_mob(EntityId(50), Position::center(ORIGIN), Direction::East);
    game.insert_test_bomb(
        EntityId(90),
        ORIGIN,
        EntityId(10),
        0,
        Tick(0),
        BombTrigger::Timed {
            detonates_at: Tick(1),
        },
    )
    .unwrap();

    game.step(&[]).unwrap();

    assert!(game.mobs().iter().all(|mob| mob.id != EntityId(50)));
    assert!(game.world.pickups.pending.contains_key(&ORIGIN));
    assert_immediate_capture_valid(&game);
}

#[test]
fn later_step_failure_rolls_back_reward_queue_and_random_stream() {
    let mut game = state(MobRewardPolicy::BasicUpgradeV1);
    game.tick = Tick(299);
    game.next_entity_id = u64::from(u32::MAX) + 1;
    game.insert_test_mob(EntityId(50), Position::center(ORIGIN), Direction::East);
    game.insert_test_flame(ORIGIN, Tick(400));
    let before = game.clone();

    assert_eq!(game.step(&[]), Err(StepError::EntityIdOverflow));
    assert_eq!(game, before);
}

#[test]
fn weight_boundaries_map_to_capacity_range_and_speed() {
    assert_eq!(mob_reward_kind(0, 5), PickupKind::BombCapacity);
    assert_eq!(mob_reward_kind(199, 5), PickupKind::BombCapacity);
    assert_eq!(mob_reward_kind(200, 5), PickupKind::BlastRange);
    assert_eq!(mob_reward_kind(239, 5), PickupKind::BlastRange);
    assert_eq!(mob_reward_kind(240, 5), PickupKind::MovementSpeed);
    assert_eq!(mob_reward_kind(259, 5), PickupKind::MovementSpeed);
}
