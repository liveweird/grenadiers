use crate::game::{
    ActorInit, Direction, EffectKind, EnabledItems, EntityId, Position, RulesConfig, SeatId,
    SpeedLevel, State, Tick, World, fixed_arena,
};
use crate::room::RoomSettings;

fn stopwatch_state() -> State {
    let arena = fixed_arena();
    let spawns = arena.spawns().to_vec();
    State::new(
        RulesConfig::expanded_v5(RoomSettings::DEFAULT.with_enabled_items(EnabledItems::STOPWATCH)),
        World::new(arena),
        SeatId::DUEL.map(|seat| ActorInit {
            id: EntityId(seat.index() as u32 + 1),
            seat,
            position: Position::center(spawns[seat.index()]),
            heading: Direction::East,
            speed: SpeedLevel::Base,
        }),
    )
    .expect("stopwatch state")
}

#[test]
fn next_update_freeze_observation_uses_execution_tick_at_effect_expiry() {
    let mut state = stopwatch_state();
    state.actors[0]
        .effects
        .apply(EffectKind::Stopwatch, Tick(0))
        .expect("apply stopwatch");
    for _ in 0..179 {
        state.step(&[]).expect("advance stopwatch");
    }

    assert!(state.voluntary_actions_frozen()[SeatId::Two.index()]);
    assert_eq!(
        state
            .voluntary_actions_frozen_next_update()
            .expect("next tick exists"),
        [false, false]
    );
}
