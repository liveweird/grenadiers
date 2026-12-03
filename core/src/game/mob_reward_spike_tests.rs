use super::mob_reward_tests::{actors, assert_immediate_capture_valid, rules_with};
use super::spike_pit_state_tests::{PIT, SAFE, enabled, step_to};
use super::State;
use crate::game::{
    Direction, EntityId, MobRewardPolicy, Position, RoundAssignment, SeatId, SimulationSeed, Tick,
    World, fixed_arena,
};
use crate::room::RoomSettings;

fn reward_pit_ready_to_raise() -> State {
    let mut game = State::new_at_tick_with_assignment_and_seed(
        rules_with(
            MobRewardPolicy::BasicUpgradeV1,
            RoomSettings::DEFAULT,
            enabled(),
        ),
        World::new(fixed_arena()),
        actors(),
        Tick(0),
        RoundAssignment::first(),
        SimulationSeed::new([9; 32]),
    )
    .unwrap();
    game.set_test_actor_pose(SeatId::One, Position::center(PIT), Direction::East);
    game.step(&[]).unwrap();
    game.set_test_actor_pose(SeatId::One, Position::center(SAFE), Direction::East);
    step_to(&mut game, 6);
    game
}

#[test]
fn raised_pit_position_death_places_an_exposed_reward_through_the_real_step() {
    let mut game = reward_pit_ready_to_raise();
    game.insert_test_mob(EntityId(50), Position::center(PIT), Direction::East);

    game.step(&[]).unwrap();

    assert!(game.mobs().iter().all(|mob| mob.id != EntityId(50)));
    assert_eq!(game.world.exposed_pickups().len(), 1);
    assert!(!game.world.exposed_pickups().contains_key(&PIT));
    assert_immediate_capture_valid(&game);
}

#[test]
fn physically_spawned_mobs_arm_idle_pits_then_yield_rewards_when_they_rise() {
    let mut game = State::new_at_tick_with_assignment_and_seed(
        rules_with(
            MobRewardPolicy::BasicUpgradeV1,
            RoomSettings::DEFAULT,
            enabled(),
        ),
        World::new(fixed_arena()),
        actors(),
        Tick(0),
        RoundAssignment::first(),
        SimulationSeed::new([10; 32]),
    )
    .unwrap();

    step_to(&mut game, 300);
    assert!(
        game.mobs()
            .iter()
            .any(|mob| mob.position == Position::center(PIT))
    );
    assert_eq!(
        game.spike_pits().unwrap()[0].phase,
        crate::game::SpikePitPhase::Warning
    );

    step_to(&mut game, 306);
    assert!(
        game.mobs()
            .iter()
            .all(|mob| mob.position != Position::center(PIT))
    );
    assert_eq!(game.world.exposed_pickups().len(), 2);
    assert_immediate_capture_valid(&game);
}

#[test]
fn raised_pit_trace_and_newborn_paths_each_queue_one_reward_for_next_flush() {
    let mut trace_death = reward_pit_ready_to_raise();
    trace_death.insert_test_mob(EntityId(50), Position::center(PIT), Direction::East);
    trace_death
        .advance_spike_pits_for_mob_traces(
            &[(
                EntityId(50),
                crate::game::MovementTrace::new(Position::center(PIT)),
            )],
            Tick(7),
        )
        .unwrap();
    assert_eq!(trace_death.pending_mob_rewards.len(), 1);
    assert!(trace_death.world.pickups.pending.is_empty());

    let mut newborn_death = reward_pit_ready_to_raise();
    newborn_death.insert_test_mob(EntityId(51), Position::center(PIT), Direction::East);
    newborn_death
        .advance_spike_pits_for_newborns(&[EntityId(51)], Tick(7))
        .unwrap();
    assert_eq!(newborn_death.pending_mob_rewards.len(), 1);
    assert!(newborn_death.world.pickups.pending.is_empty());

    newborn_death.step(&[]).unwrap();
    assert!(newborn_death.pending_mob_rewards.is_empty());
    assert_eq!(newborn_death.world.exposed_pickups().len(), 1);
    assert_immediate_capture_valid(&newborn_death);
}
