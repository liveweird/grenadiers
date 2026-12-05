use crate::cpu::{
    BombKnowledge, ObservedActor, ObservedBomb, ObservedBombTrigger, ObservedPickup,
    UnknownBombFacts, WorkBudget,
};
use crate::game::{BlastKind, CellId, EntityId, PickupKind, Position, SpeedLevel, Tick};

use super::tests::{confirmed_history, observation, rebuild};
use super::{HistoryError, TacticalScene};

fn newborn(remaining: u16) -> crate::cpu::Observation {
    let mut parts = observation(15).into_parts();
    parts.rules.remaining_ticks -= 3;
    let cell = CellId::new(1, 1);
    let ObservedActor::Visible(rival) = &mut parts.actors[0] else {
        unreachable!()
    };
    rival.position = Position::center(cell);
    rival.live_bomb_count = 1;
    parts.bombs = BombKnowledge::Visible(vec![ObservedBomb {
        id: EntityId(9),
        placed_at: Tick(13),
        cell,
        owner: rival.id,
        range: rival.bomb_range,
        trigger: ObservedBombTrigger::Timed {
            remaining_ticks: remaining,
            paused: false,
        },
        blast: BlastKind::Standard,
        unknown: UnknownBombFacts::ALL,
    }]);
    rebuild(parts)
}

#[test]
fn consecutive_public_views_certify_only_the_current_canonical_newborn_overlap() {
    let basis = observation(12);
    let mut history = confirmed_history(&basis);
    let current = newborn(178);
    history
        .observe(&current, &mut WorkBudget::new(1_000))
        .unwrap();
    let grace = history.rival_origin_grace(Tick(15)).unwrap();
    assert_eq!(
        (grace.bomb, grace.cell, grace.owner),
        (EntityId(9), CellId::new(1, 1), EntityId(1))
    );
    assert_eq!(history.rival_origin_grace(Tick(18)), None);

    let mut scene_work = WorkBudget::new(1_000);
    assert!(TacticalScene::new(&current, &history, &mut scene_work).is_ok());
    let altered = rebuild({
        let mut parts = current.clone().into_parts();
        let BombKnowledge::Visible(bombs) = &mut parts.bombs else {
            unreachable!()
        };
        bombs[0].range += 1;
        parts
    });
    let mut scene_work = WorkBudget::new(1_000);
    assert_eq!(
        TacticalScene::new(&altered, &history, &mut scene_work)
            .unwrap()
            .rival_origin_grace,
        None
    );
    let unobserved = rebuild({
        let mut parts = current.into_parts();
        parts.tick = Tick(18);
        parts.rules.running_updates += 3;
        parts.rules.remaining_ticks -= 3;
        parts
    });
    let mut scene_work = WorkBudget::new(1_000);
    assert_eq!(
        TacticalScene::new(&unobserved, &history, &mut scene_work)
            .unwrap()
            .rival_origin_grace,
        None
    );
}

#[test]
fn noncanonical_timer_and_exit_never_mint_or_revive_grace() {
    let basis = observation(12);
    let mut bad = confirmed_history(&basis);
    bad.observe(&newborn(177), &mut WorkBudget::new(1_000))
        .unwrap();
    assert_eq!(bad.rival_origin_grace(Tick(15)), None);

    let mut history = confirmed_history(&basis);
    let current = newborn(178);
    history
        .observe(&current, &mut WorkBudget::new(1_000))
        .unwrap();
    let mut exited = current.into_parts();
    exited.tick = Tick(18);
    exited.rules.running_updates += 3;
    exited.rules.remaining_ticks -= 3;
    let ObservedActor::Visible(rival) = &mut exited.actors[0] else {
        unreachable!()
    };
    rival.position = Position::center(CellId::new(1, 2));
    let BombKnowledge::Visible(bombs) = &mut exited.bombs else {
        unreachable!()
    };
    let ObservedBombTrigger::Timed {
        remaining_ticks, ..
    } = &mut bombs[0].trigger
    else {
        unreachable!()
    };
    *remaining_ticks -= 3;
    history
        .observe(&rebuild(exited.clone()), &mut WorkBudget::new(1_000))
        .unwrap();
    assert_eq!(history.rival_origin_grace(Tick(18)), None);
    let ObservedActor::Visible(rival) = &mut exited.actors[0] else {
        unreachable!()
    };
    rival.position = Position::center(CellId::new(1, 1));
    exited.tick = Tick(21);
    exited.rules.running_updates += 3;
    exited.rules.remaining_ticks -= 3;
    let BombKnowledge::Visible(bombs) = &mut exited.bombs else {
        unreachable!()
    };
    let ObservedBombTrigger::Timed {
        remaining_ticks, ..
    } = &mut bombs[0].trigger
    else {
        unreachable!()
    };
    *remaining_ticks -= 3;
    history
        .observe(&rebuild(exited), &mut WorkBudget::new(1_000))
        .unwrap();
    assert_eq!(history.rival_origin_grace(Tick(21)), None);
}

#[test]
fn unpaid_certificate_history_fails_closed_at_the_measured_boundary() {
    let basis = observation(12);
    let current = newborn(178);
    let mut measured = confirmed_history(&basis);
    let mut ample = WorkBudget::new(1_000);
    measured.observe(&current, &mut ample).unwrap();
    let required = ample.spent();

    let mut below = confirmed_history(&basis);
    assert_eq!(
        below.observe(&current, &mut WorkBudget::new(required - 1)),
        Err(HistoryError::WorkExhausted)
    );
    assert_eq!(below.rival_origin_grace(Tick(15)), None);
    let mut exact = confirmed_history(&basis);
    exact
        .observe(&current, &mut WorkBudget::new(required))
        .unwrap();
    assert!(exact.rival_origin_grace(Tick(15)).is_some());
}

#[test]
fn supported_basic_upgrade_does_not_break_newborn_certification() {
    let mut basis = observation(12).into_parts();
    basis.pickups.push(ObservedPickup {
        cell: CellId::new(1, 1),
        kind: PickupKind::MovementSpeed,
    });
    let basis = rebuild(basis);
    let mut history = confirmed_history(&basis);
    let mut current = newborn(178).into_parts();
    let ObservedActor::Visible(rival) = &mut current.actors[0] else {
        unreachable!()
    };
    rival.speed = SpeedLevel::One;
    history
        .observe(&rebuild(current), &mut WorkBudget::new(1_000))
        .unwrap();
    assert!(history.rival_origin_grace(Tick(15)).is_some());
}

#[test]
fn unrelated_early_chain_disappearance_does_not_clear_surviving_newborn_grace() {
    let bomb = |id, placed_at, cell, remaining| ObservedBomb {
        id: EntityId(id),
        placed_at: Tick(placed_at),
        cell,
        owner: EntityId(2),
        range: 2,
        trigger: ObservedBombTrigger::Timed {
            remaining_ticks: remaining,
            paused: false,
        },
        blast: BlastKind::Standard,
        unknown: UnknownBombFacts::ALL,
    };
    let mut basis = observation(200).into_parts();
    basis.bombs = BombKnowledge::Visible(vec![
        bomb(20, 22, CellId::new(4, 4), 2),
        bomb(21, 120, CellId::new(5, 4), 100),
    ]);
    let basis = rebuild(basis);
    let mut history = confirmed_history(&basis);
    let mut current = observation(203).into_parts();
    current.rules.remaining_ticks -= 3;
    let cell = CellId::new(1, 1);
    let ObservedActor::Visible(rival) = &mut current.actors[0] else {
        unreachable!()
    };
    rival.position = Position::center(cell);
    current.bombs = BombKnowledge::Visible(vec![ObservedBomb {
        id: EntityId(9),
        placed_at: Tick(201),
        cell,
        owner: rival.id,
        range: rival.bomb_range,
        trigger: ObservedBombTrigger::Timed {
            remaining_ticks: 178,
            paused: false,
        },
        blast: BlastKind::Standard,
        unknown: UnknownBombFacts::ALL,
    }]);
    history
        .observe(&rebuild(current), &mut WorkBudget::new(1_000))
        .unwrap();
    assert!(history.rival_origin_grace(Tick(203)).is_some());
}
