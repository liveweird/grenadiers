use crate::cpu::WorkBudget;
use crate::game::{
    ActorInit, Direction, EntityId, MobNavigationPolicy, Position, RulesConfig, SeatId, SpeedLevel,
    State, StormCloudConfig, Tick, World, fixed_arena,
};
use crate::room::{RespawnLairConfig, RespawnLairSettings, RoomSettings, SpikePitConfig};

use super::MobContactEnvelope;

#[test]
fn two_physical_v5_patrol_traces_remain_inside_the_existing_contact_envelope() {
    let settings = RoomSettings::DEFAULT;
    let lairs = RespawnLairSettings::new(5).unwrap();
    let rules = RulesConfig::environment_v10_with_mob_navigation(
        settings,
        StormCloudConfig::Disabled,
        RespawnLairConfig::Enabled(lairs),
        SpikePitConfig::Disabled,
        MobNavigationPolicy::SightPatrolV5,
    );
    let mut arena = fixed_arena();
    arena.remove_blocks(&arena.blocks().clone());
    let actors = [SeatId::One, SeatId::Two].map(|seat| ActorInit {
        id: EntityId(1 + seat.index() as u32),
        seat,
        position: Position::center(arena.spawns()[seat.index()]),
        heading: Direction::East,
        speed: SpeedLevel::Base,
    });
    let mut state = State::new(rules, World::new(arena), actors).unwrap();
    for _ in 0..lairs.spawn_ticks() {
        state.step(&[]).unwrap();
    }
    let basis = crate::cpu::survival::observe_with_lairs(&state, (settings, lairs));
    let initial = state.mobs();
    assert_eq!(initial.len(), 2);
    let envelope = MobContactEnvelope::new(&basis, &mut WorkBudget::new(100)).unwrap();
    let safe_until = Tick(basis.parts().tick.0 + 121);
    for _ in 0..120 {
        state.step(&[]).unwrap();
        let current = crate::cpu::survival::observe_with_lairs(&state, (settings, lairs));
        assert_eq!(state.mobs().len(), 2);
        assert_eq!(
            envelope.contains(&current, safe_until, &mut WorkBudget::new(1_000)),
            Ok(true),
        );
    }
    for (before, after) in initial.iter().zip(state.mobs()) {
        assert_ne!(before.position, after.position);
    }
}
