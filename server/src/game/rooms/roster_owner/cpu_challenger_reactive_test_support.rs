use grenadiers_core::{
    cpu::{
        BombKnowledge, Observation, ObservationParts, ObservedActor, ObservedArena, ObservedBomb,
        ObservedBombTrigger, ObservedEnvironment, ObservedPickup, ObservedRules, UnknownActorFacts,
        UnknownBombFacts, VisibleActor, WorldId,
    },
    game::{
        BlastKind, CellId, Direction, EntityId, PickupKind, Position, SeatId, SpeedLevel,
        StormCloudConfig, Terrain, Tick,
    },
    room::RoomSettings,
};

pub(super) fn observation(tick: u64) -> Observation {
    let width = 15;
    let height = 13;
    let terrain = (0..height)
        .flat_map(|row| {
            (0..width).map(move |column| {
                if column == 0 || row == 0 || column + 1 == width || row + 1 == height {
                    Terrain::Wall
                } else {
                    Terrain::Floor
                }
            })
        })
        .collect();
    rebuild(ObservationParts {
        world: WorldId {
            room_instance: 51,
            physical_round: 1,
        },
        tick: Tick(tick),
        recipient: SeatId::One,
        rules: ObservedRules {
            version: 10,
            punch_activation_policy: grenadiers_core::game::PunchActivationPolicy::ContactV2,
            tick_rate: 60,
            running_updates: u16::try_from(tick).unwrap(),
            remaining_ticks: u16::try_from(10_800 - tick).unwrap(),
            settings: RoomSettings::DEFAULT,
        },
        arena: ObservedArena {
            width,
            height,
            terrain,
            blocks: Vec::new(),
        },
        actors: vec![
            actor(1, SeatId::One, CellId::new(5, 5), Direction::East),
            actor(2, SeatId::Two, CellId::new(9, 5), Direction::West),
        ],
        bombs: BombKnowledge::Visible(Vec::new()),
        flames: Vec::new(),
        oil: Vec::new(),
        pickups: Vec::new(),
    })
}

pub(super) fn rebuild(parts: ObservationParts) -> Observation {
    let actors = parts
        .actors
        .iter()
        .map(|actor| match actor {
            ObservedActor::Visible(_) => Some(0),
            ObservedActor::Hidden { .. } => None,
        })
        .collect();
    Observation::new_rules_v10(
        parts,
        ObservedEnvironment::new(StormCloudConfig::Disabled, None, actors),
        None,
        None,
    )
    .unwrap()
}

pub(super) fn actor(id: u32, seat: SeatId, cell: CellId, heading: Direction) -> ObservedActor {
    ObservedActor::Visible(VisibleActor {
        id: EntityId(id),
        seat,
        position: Position::center(cell),
        heading,
        speed: SpeedLevel::Base,
        alive: true,
        bomb_capacity: 2,
        bomb_range: 2,
        live_bomb_count: 0,
        equipment: None,
        weapon: None,
        effects: Vec::new(),
        damage_grace_remaining_ticks: 0,
        voluntary_actions_frozen: false,
        last_teleport_tick: None,
        unknown: UnknownActorFacts::ALL,
    })
}

pub(super) fn timed_bomb(
    id: u32,
    owner: u32,
    cell: CellId,
    placed_at: u64,
    remaining: u16,
    range: u16,
) -> ObservedBomb {
    ObservedBomb {
        id: EntityId(id),
        placed_at: Tick(placed_at),
        cell,
        owner: EntityId(owner),
        range,
        trigger: ObservedBombTrigger::Timed {
            remaining_ticks: remaining,
            paused: false,
        },
        blast: BlastKind::Standard,
        unknown: UnknownBombFacts::ALL,
    }
}

pub(super) fn own_mut(parts: &mut ObservationParts) -> &mut VisibleActor {
    visible_mut(parts, SeatId::One)
}

pub(super) fn rival_mut(parts: &mut ObservationParts) -> &mut VisibleActor {
    visible_mut(parts, SeatId::Two)
}

fn visible_mut(parts: &mut ObservationParts, seat: SeatId) -> &mut VisibleActor {
    parts
        .actors
        .iter_mut()
        .find_map(|actor| match actor {
            ObservedActor::Visible(actor) if actor.seat == seat => Some(actor),
            _ => None,
        })
        .unwrap()
}

pub(super) fn basic_pickup(cell: CellId, kind: PickupKind) -> ObservedPickup {
    ObservedPickup { cell, kind }
}
