use std::collections::BTreeSet;
use std::num::NonZeroU32;

use crate::cpu::{MovementIntent, ObservedActor, WorkBudget};
use crate::game::{
    ActorInit, Arena, Direction, InputAction, Position, RoundAssignment, SeatId, SeatInput, State,
    Terrain, Tick, World,
};

use super::search_tests::seed17_blocks;
use super::tests::{confirmed_history, observation, rebuild};
use super::{OwnAdmission, decide};

#[test]
fn seed17_commitment_advances_after_each_real_three_update_redecision() {
    for round in [1, 2] {
        let basis = seed17_stall_snapshot();
        let mut real = real_state(&basis, round);
        let mut observed = basis;
        let mut history = confirmed_history(&observed);
        let mut previous_x = own_position(&observed).x;

        for _ in 0..2 {
            let execution_tick = Tick(observed.parts().tick.0 + 1);
            let decision = decide(
                &observed,
                &history,
                execution_tick,
                &mut WorkBudget::new(65_536),
            );
            let proposal = decision.proposal.expect("the frontier has a safe move");
            assert_eq!(
                proposal.intent.movement,
                MovementIntent::Direction(Direction::East)
            );
            assert_eq!(proposal.intent.manual, None);

            history
                .admitted(OwnAdmission {
                    key: history.key(),
                    execution_tick,
                    movement: Some(proposal.intent.movement),
                    bomb_accepted: false,
                })
                .unwrap();
            real.step(&[SeatInput {
                seat: SeatId::Two,
                action: InputAction::Press(Direction::East),
            }])
            .unwrap();
            real.step(&[]).unwrap();
            real.step(&[]).unwrap();

            observed = reobserve(&observed, &real);
            history
                .observe(&observed, &mut WorkBudget::new(8_192))
                .unwrap();
            let current_x = own_position(&observed).x;
            assert!(current_x > previous_x, "round {round} did not advance");
            previous_x = current_x;
        }
    }
}

fn seed17_stall_snapshot() -> crate::cpu::Observation {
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
