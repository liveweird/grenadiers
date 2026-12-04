use std::collections::BTreeSet;
use std::num::NonZeroU32;

use crate::cpu::{
    BombKnowledge, ManualIntent, MovementIntent, ObservedActor, ObservedBomb, ObservedBombTrigger,
    ObservedFlame, ObservedPickup, UnknownBombFacts, WorkBudget,
};
use crate::game::{
    ActorInit, Arena, BombTrigger, Direction, InputAction, Position, RoundAssignment, SeatId,
    SeatInput, State, Terrain, Tick, World,
};

use super::search_tests::seed17_blocks;
use super::tests::{confirmed_history, observation, rebuild};
use super::{OwnAdmission, decide};

#[test]
fn seed17_frontier_uses_the_safe_west_then_south_plant_root() {
    let mut parts = seed17_stall_snapshot().into_parts();
    let ObservedActor::Visible(own) = &mut parts.actors[1] else {
        unreachable!()
    };
    own.position = Position::center(crate::game::CellId::new(2, 1));
    let observed = rebuild(parts);
    let decision = decide(
        &observed,
        &confirmed_history(&observed),
        Tick(199),
        &mut WorkBudget::new(65_536),
    );
    let proposal = decision.proposal.expect("the corner escape is safe");
    assert_eq!(
        proposal.intent.movement,
        MovementIntent::Direction(Direction::West)
    );
    assert_eq!(proposal.intent.manual, Some(ManualIntent::Bomb));
}

#[test]
fn exhaustion_during_late_bend_work_retains_the_best_completed_root() {
    let observed = seed17_stall_snapshot();
    let decision = decide(
        &observed,
        &confirmed_history(&observed),
        Tick(199),
        &mut WorkBudget::new(30_000),
    );
    assert!(decision.proposal.is_ok());
    assert_eq!(decision.diagnostics.completed_candidates, 4);
    assert_eq!(decision.diagnostics.work_spent, 30_000);
    assert_eq!(decision.continuation, None);
}

#[test]
fn seed17_bent_plant_redecides_through_real_detonation_and_flame_expiry() {
    for round in [1, 2] {
        let mut observed = seed17_stall_snapshot();
        let mut real = real_state(&observed, round);
        let mut history = confirmed_history(&observed);
        let mut bomb_proposals = 0;
        let mut turned_south = false;

        loop {
            let execution_tick = Tick(observed.parts().tick.0 + 1);
            let decision = decide(
                &observed,
                &history,
                execution_tick,
                &mut WorkBudget::new(65_536),
            );
            let proposal = decision.proposal.unwrap_or_else(|error| {
                panic!(
                    "the observed suffix remains safe at {:?} {:?}: {error:?}",
                    observed.parts().tick,
                    own_position(&observed),
                )
            });
            bomb_proposals += usize::from(proposal.intent.manual == Some(ManualIntent::Bomb));
            turned_south |= proposal.intent.movement == MovementIntent::Direction(Direction::South);
            history.remember_decision(&decision);
            history
                .admitted(OwnAdmission {
                    key: history.key(),
                    execution_tick,
                    movement: Some(MovementIntent::Stop),
                    bomb_accepted: false,
                })
                .unwrap();
            history
                .admitted(OwnAdmission {
                    key: history.key(),
                    execution_tick,
                    movement: Some(proposal.intent.movement),
                    bomb_accepted: proposal.intent.manual == Some(ManualIntent::Bomb),
                })
                .unwrap();

            let mut inputs = vec![SeatInput {
                seat: SeatId::Two,
                action: match proposal.intent.movement {
                    MovementIntent::Direction(direction) => InputAction::Press(direction),
                    MovementIntent::Stop => InputAction::Clear,
                },
            }];
            if proposal.intent.manual == Some(ManualIntent::Bomb) {
                inputs.push(SeatInput {
                    seat: SeatId::Two,
                    action: InputAction::PlaceBomb,
                });
            }
            real.step(&inputs).unwrap();
            real.step(&[]).unwrap();
            real.step(&[]).unwrap();
            observed = reobserve(&observed, &real);
            history
                .observe(&observed, &mut WorkBudget::new(8_192))
                .unwrap();

            if history.continuation().is_none() {
                break;
            }
        }
        assert_eq!(bomb_proposals, 1, "round {round} replanted");
        assert!(turned_south, "round {round} never took the bend");
        assert!(real.actors()[SeatId::Two.index()].alive());
        assert!(
            matches!(&observed.parts().bombs, BombKnowledge::Visible(bombs) if bombs.is_empty())
        );
        assert!(observed.parts().flames.is_empty());
    }
}

pub(super) fn seed17_stall_snapshot() -> crate::cpu::Observation {
    let mut parts = observation(198).into_parts();
    for row in (2..parts.arena.height - 1).step_by(2) {
        for column in (2..parts.arena.width - 1).step_by(2) {
            let index = usize::from(row) * usize::from(parts.arena.width) + usize::from(column);
            parts.arena.terrain[index] = Terrain::Wall;
        }
    }
    parts.arena.blocks = seed17_blocks();
    let ObservedActor::Visible(rival) = &mut parts.actors[0] else {
        unreachable!()
    };
    rival.position = Position {
        x: 13_210,
        y: 11_776,
    };
    let ObservedActor::Visible(own) = &mut parts.actors[1] else {
        unreachable!()
    };
    own.position = Position { x: 2_150, y: 1_536 };
    own.heading = Direction::East;
    rebuild(parts)
}

fn real_state(observed: &crate::cpu::Observation, round: u32) -> State {
    let parts = observed.parts();
    let terrain = parts.arena.terrain.clone().try_into().unwrap();
    let arena = Arena::new(
        terrain,
        parts.arena.blocks.iter().copied().collect::<BTreeSet<_>>(),
        [
            crate::game::CellId::new(1, 1),
            crate::game::CellId::new(13, 11),
        ],
    )
    .unwrap();
    let actors = parts
        .actors
        .iter()
        .filter_map(|actor| match actor {
            ObservedActor::Visible(actor) => Some(ActorInit {
                id: actor.id,
                seat: actor.seat,
                position: actor.position,
                heading: actor.heading,
                speed: actor.speed,
            }),
            ObservedActor::Hidden { .. } => None,
        })
        .collect::<Vec<_>>();
    State::new_at_tick_with_assignment(
        super::model_differential_tests::rules(observed),
        World::new(arena),
        actors,
        parts.tick,
        RoundAssignment::new(NonZeroU32::new(round).unwrap()),
    )
    .unwrap()
}

fn reobserve(template: &crate::cpu::Observation, real: &State) -> crate::cpu::Observation {
    let view = real.public_view();
    let mut parts = template.clone().into_parts();
    parts.tick = view.tick;
    parts.rules.running_updates = u16::try_from(view.running_updates).unwrap();
    parts.rules.remaining_ticks = u16::try_from(view.remaining_ticks).unwrap();
    parts.arena.blocks = view.arena.blocks;
    for actor in &mut parts.actors {
        let ObservedActor::Visible(actor) = actor else {
            continue;
        };
        let current = view
            .actors
            .iter()
            .find(|current| current.seat == actor.seat)
            .unwrap();
        actor.position = current.position;
        actor.heading = current.heading;
        actor.alive = current.alive;
        actor.live_bomb_count = u16::try_from(current.live_bomb_count).unwrap();
    }
    parts.bombs = BombKnowledge::Visible(
        view.bombs
            .iter()
            .map(|bomb| ObservedBomb {
                id: bomb.id,
                placed_at: bomb.placed_at,
                cell: bomb.cell,
                owner: bomb.owner,
                range: bomb.range,
                trigger: match bomb.trigger {
                    BombTrigger::Timed { detonates_at } => ObservedBombTrigger::Timed {
                        remaining_ticks: u16::try_from(detonates_at.0 - view.tick.0).unwrap(),
                        paused: false,
                    },
                    BombTrigger::Remote => ObservedBombTrigger::Remote,
                    BombTrigger::Contact => ObservedBombTrigger::Contact,
                },
                blast: bomb.blast,
                unknown: UnknownBombFacts::ALL,
            })
            .collect(),
    );
    parts.flames = view
        .flames
        .iter()
        .map(|flame| ObservedFlame {
            cell: flame.cell,
            remaining_ticks: u16::try_from(flame.expires_at.0 - view.tick.0).unwrap(),
        })
        .collect();
    parts.pickups = view
        .pickups
        .iter()
        .map(|pickup| ObservedPickup {
            cell: pickup.cell,
            kind: pickup.kind,
        })
        .collect();
    rebuild(parts)
}

fn own_position(observed: &crate::cpu::Observation) -> Position {
    observed
        .parts()
        .actors
        .iter()
        .find_map(|actor| match actor {
            ObservedActor::Visible(actor) if actor.seat == SeatId::Two => Some(actor.position),
            _ => None,
        })
        .unwrap()
}
