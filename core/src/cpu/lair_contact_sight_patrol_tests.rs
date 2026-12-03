use crate::cpu::WorkBudget;
use crate::game::{
    ActorInit, Direction, EntityId, MobNavigationPolicy, Position, RulesConfig, SeatId, SpeedLevel,
    State, StormCloudConfig, Tick, World, fixed_arena,
};
use crate::room::{RespawnLairConfig, RespawnLairSettings, RoomSettings, SpikePitConfig};

use super::MobContactEnvelope;

#[test]
fn two_physical_v5_patrol_traces_remain_inside_the_existing_contact_envelope() {
    check_physical_traces(MobNavigationPolicy::SightPatrolV5, false);
}

#[test]
fn physical_v6_bomb_escape_and_patrol_stay_inside_the_existing_contact_envelope() {
    check_physical_traces(MobNavigationPolicy::SightEscapeV6, true);
}

#[test]
fn physical_v7_bomb_escape_and_patrol_stay_inside_the_existing_contact_envelope() {
    check_physical_traces(MobNavigationPolicy::SightEscapeV7, true);
}

fn check_physical_traces(navigation: MobNavigationPolicy, bomb_escape: bool) {
    let settings = RoomSettings::DEFAULT;
    let lairs = RespawnLairSettings::new(5).unwrap();
    let rules = RulesConfig::environment_v10_with_mob_navigation(
        settings,
        StormCloudConfig::Disabled,
        RespawnLairConfig::Enabled(lairs),
        SpikePitConfig::Disabled,
        navigation,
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
    if bomb_escape {
        let mob = state.mobs()[0];
        let cell = mob.position.cell().unwrap();
        assert_eq!(cell, crate::game::CellId::new(6, 5));
        state
            .insert_test_bomb(
                EntityId(500),
                crate::game::CellId::new(cell.column - 2, cell.row),
                EntityId(1),
                3,
                state.tick(),
                crate::game::BombTrigger::Timed {
                    detonates_at: Tick(state.tick().0 + 100),
                },
            )
            .unwrap();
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
