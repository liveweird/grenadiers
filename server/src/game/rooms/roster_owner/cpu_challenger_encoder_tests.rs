use grenadiers_core::{
    cpu::{
        BombKnowledge, Observation, ObservationParts, ObservedActor, ObservedArena, ObservedBomb,
        ObservedBombTrigger, ObservedEnvironment, ObservedFlame, ObservedPickup, ObservedRules,
        UnknownActorFacts, UnknownBombFacts, VisibleActor, WorldId,
    },
    game::{
        BlastKind, CellId, Direction, EntityId, PickupKind, Position, PunchActivationPolicy,
        SeatId, SpeedLevel, StormCloudConfig, Terrain, Tick, fixed_arena,
    },
    room::RoomSettings,
};

use super::{
    BOMB_CAPACITY_MAX, BOMB_RANGE_MAX, EncodeError, FEATURE_COUNT, SPEED_MAX_UNITS_PER_SECOND,
    encode,
};

const WIDTH: usize = 15;
const CELLS: usize = 195;

#[test]
fn fair_encoder_has_the_frozen_shape_order_denominators_and_bounds() {
    let encoded = encode(&fixture()).unwrap();
    assert_eq!(encoded.len(), FEATURE_COUNT);
    assert!(
        encoded
            .iter()
            .all(|value| value.is_finite() && (-1.0..=1.0).contains(value))
    );
    assert_eq!(SPEED_MAX_UNITS_PER_SECOND, 5_120);
    assert_eq!(BOMB_CAPACITY_MAX, 8);
    assert_eq!(BOMB_RANGE_MAX, 8);

    assert_eq!(encoded[cell(0, 0)], 1.0);
    assert_eq!(encoded[CELLS + cell(5, 1)], 1.0);
    assert!((encoded[2 * CELLS + cell(3, 1)] - 0.505).abs() < 0.000_01);
    assert_eq!(encoded[3 * CELLS + cell(4, 1)], 0.5);
    assert!((encoded[4 * CELLS + cell(5, 1)] - 1.0 / 3.0).abs() < 0.000_01);
    assert_eq!(encoded[5 * CELLS + cell(1, 1)], 1.0);
    assert_eq!(encoded[6 * CELLS + cell(13, 11)], 1.0);
    assert!(
        encoded[7 * CELLS..8 * CELLS]
            .iter()
            .all(|value| *value == 0.5)
    );

    let scalars = &encoded[8 * CELLS..];
    assert!((scalars[0] - 0.1).abs() < 0.000_01);
    assert!((scalars[2] - 0.9).abs() < 0.000_01);
    assert_eq!(&scalars[4..8], &[1.0, 0.0, -1.0, 0.0]);
    assert_eq!(&scalars[8..10], &[0.6, 0.6]);
    assert_eq!(&scalars[10..12], &[0.125, 0.125]);
    assert_eq!(&scalars[12..14], &[0.25, 0.25]);
    assert_eq!(&scalars[14..16], &[0.0, 0.0]);
}

#[test]
fn non_feature_entity_identity_does_not_change_fair_features() {
    let baseline = fixture();
    let changed = baseline
        .clone()
        .map_parts(|parts| {
            let ObservedActor::Visible(rival) = &mut parts.actors[1] else {
                unreachable!();
            };
            rival.id = EntityId(99);
            let BombKnowledge::Visible(bombs) = &mut parts.bombs else {
                unreachable!();
            };
            bombs[0].owner = EntityId(99);
            bombs[0].id = EntityId(100);
        })
        .unwrap();
    assert_eq!(encode(&baseline), encode(&changed));
}

#[test]
fn unsupported_hidden_and_optional_mechanics_fail_explicitly() {
    let mut hidden_parts = fixture().into_parts();
    hidden_parts.actors[1] = ObservedActor::Hidden {
        id: EntityId(2),
        seat: SeatId::Two,
        alive: true,
    };
    let hidden = Observation::new_rules_v10(
        hidden_parts,
        ObservedEnvironment::new(StormCloudConfig::Disabled, None, vec![Some(0), None]),
        None,
        None,
    )
    .unwrap();
    assert_eq!(encode(&hidden), Err(EncodeError::HiddenActor));

    let remote = fixture()
        .map_parts(|parts| {
            let BombKnowledge::Visible(bombs) = &mut parts.bombs else {
                unreachable!();
            };
            bombs[0].trigger = ObservedBombTrigger::Remote;
        })
        .unwrap();
    assert_eq!(encode(&remote), Err(EncodeError::UnsupportedBomb));

    let unavailable = fixture()
        .map_parts(|parts| parts.bombs = BombKnowledge::Unavailable)
        .unwrap();
    assert_eq!(encode(&unavailable), Err(EncodeError::BombsUnavailable));

    let optional_pickup = fixture()
        .map_parts(|parts| parts.pickups[0].kind = PickupKind::Heart)
        .unwrap();
    assert_eq!(
        encode(&optional_pickup),
        Err(EncodeError::UnsupportedPickup)
    );
}

fn fixture() -> Observation {
    let arena = fixed_arena();
    let mut terrain = Vec::new();
    for row in 0..arena.height() {
        for column in 0..arena.width() {
            terrain.push(
                arena
                    .terrain(CellId::new(column, row))
                    .unwrap_or(Terrain::Wall),
            );
        }
    }
    let parts = ObservationParts {
        world: WorldId {
            room_instance: 9,
            physical_round: 1,
        },
        tick: Tick(5_400),
        recipient: SeatId::One,
        rules: ObservedRules {
            version: 10,
            punch_activation_policy: PunchActivationPolicy::ContactV2,
            tick_rate: 60,
            running_updates: 5_400,
            remaining_ticks: 5_400,
            settings: RoomSettings::DEFAULT,
        },
        arena: ObservedArena {
            width: 15,
            height: 13,
            terrain,
            blocks: arena.blocks().iter().copied().collect(),
        },
        actors: vec![
            visible(SeatId::One, 1, CellId::new(1, 1), Direction::East),
            visible(SeatId::Two, 2, CellId::new(13, 11), Direction::West),
        ],
        bombs: BombKnowledge::Visible(vec![ObservedBomb {
            id: EntityId(3),
            placed_at: Tick(5_300),
            cell: CellId::new(3, 1),
            owner: EntityId(1),
            range: 2,
            trigger: ObservedBombTrigger::Timed {
                remaining_ticks: 90,
                paused: false,
            },
            blast: BlastKind::Standard,
            unknown: UnknownBombFacts::ALL,
        }]),
        flames: vec![ObservedFlame {
            cell: CellId::new(4, 1),
            remaining_ticks: 15,
        }],
        oil: Vec::new(),
        pickups: vec![ObservedPickup {
            cell: CellId::new(5, 1),
            kind: PickupKind::BombCapacity,
        }],
    };
    Observation::new_rules_v10(
        parts,
        ObservedEnvironment::new(StormCloudConfig::Disabled, None, vec![Some(0), Some(0)]),
        None,
        None,
    )
    .unwrap()
}

fn visible(seat: SeatId, id: u32, at: CellId, heading: Direction) -> ObservedActor {
    ObservedActor::Visible(VisibleActor {
        id: EntityId(id),
        seat,
        position: Position::center(at),
        heading,
        speed: SpeedLevel::Base,
        alive: true,
        bomb_capacity: 1,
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

const fn cell(column: usize, row: usize) -> usize {
    row * WIDTH + column
}
