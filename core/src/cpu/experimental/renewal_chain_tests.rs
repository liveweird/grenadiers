use crate::cpu::forecast::scenario::{OwnedBombContext, forecast_owned_scenario};
use crate::cpu::forecast::{ForecastLimits, ObservedHazardMemory};
use crate::cpu::{
    BombKnowledge, MemoryKey, ObservedActor, ObservedBomb, ObservedBombTrigger, UnknownBombFacts,
    WorkBudget,
};
use crate::game::{BlastKind, CellId, Direction, EntityId, Tick};

use super::renewal_scenario::validate_expected_chain;
use super::tests::{observation, rebuild};
use super::{EscapeContinuation, NoPlan};

#[test]
fn renewal_rederives_the_expected_observed_chain_by_public_bomb_id() {
    let chained = observed(true);
    let chained_scenario = scenario(&chained);
    let continuation = continuation();
    assert_eq!(
        validate_expected_chain(
            &chained,
            &chained_scenario,
            continuation,
            &mut WorkBudget::new(65_536),
        ),
        Ok(())
    );

    let unchained = observed(false);
    let unchained_scenario = scenario(&unchained);
    assert_eq!(
        validate_expected_chain(
            &unchained,
            &unchained_scenario,
            continuation,
            &mut WorkBudget::new(65_536),
        ),
        Err(NoPlan::NoCompletedCandidate)
    );
}

fn observed(include_chain: bool) -> crate::cpu::Observation {
    let own = bomb(2, 2, CellId::new(7, 5), 169);
    let foreign = bomb(1, 1, CellId::new(5, 5), 10);
    let mut bombs = vec![own];
    if include_chain {
        bombs.push(foreign);
    }
    let mut parts = observation(12).into_parts();
    parts.bombs = BombKnowledge::Visible(bombs);
    for actor in &mut parts.actors {
        let ObservedActor::Visible(actor) = actor else {
            unreachable!()
        };
        actor.live_bomb_count = if actor.id == EntityId(2) || include_chain {
            1
        } else {
            0
        };
    }
    rebuild(parts)
}

fn bomb(id: u32, owner: u32, cell: CellId, remaining: u16) -> ObservedBomb {
    ObservedBomb {
        id: EntityId(id),
        placed_at: if id == 2 { Tick(1) } else { Tick(0) },
        cell,
        owner: EntityId(owner),
        range: 3,
        trigger: ObservedBombTrigger::Timed {
            remaining_ticks: remaining,
            paused: false,
        },
        blast: BlastKind::Standard,
        unknown: UnknownBombFacts::ALL,
    }
}

fn scenario(
    observed: &crate::cpu::Observation,
) -> crate::cpu::forecast::scenario::ScenarioForecast {
    let key = MemoryKey {
        world: observed.parts().world,
        cpu_seat: observed.parts().recipient,
    };
    forecast_owned_scenario(
        observed,
        &ObservedHazardMemory::new(key),
        &[],
        OwnedBombContext::renewal(None, None),
        ForecastLimits {
            horizon_ticks: 224,
            max_intervals_per_cell: 32,
        },
        &mut WorkBudget::new(65_536),
    )
    .unwrap()
}

fn continuation() -> EscapeContinuation {
    EscapeContinuation {
        owner: EntityId(2),
        bomb_cell: CellId::new(7, 5),
        bomb_range: 3,
        placed_at: Tick(1),
        started_at: Tick(1),
        root: Direction::West,
        turn: Direction::West,
        switch_at: Tick(10),
        end_at: Tick(20),
        retire_at: Tick(52),
        expected_detonation: Some(Tick(22)),
        observed_bomb: Some(EntityId(2)),
        speed: crate::game::SpeedLevel::Base,
        initial_residual: 0,
    }
}
