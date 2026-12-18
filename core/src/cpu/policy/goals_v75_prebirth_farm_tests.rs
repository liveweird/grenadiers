use crate::cpu::{ObservedRespawnLairs, WorkBudget};
use crate::game::{CellId, Direction, EntityId, LairStatusView, MobView, Position, Tick};
use crate::room::{RespawnLairConfig, RespawnLairSettings};

use super::{
    Candidate, StrategicObjectiveKind, StrategicTarget, charge_empty_lairs, has_imminent_birth,
    select_safer_farm,
};

fn farm(column: u16) -> Candidate {
    let cell = CellId::new(column, 5);
    Candidate {
        objective: StrategicObjectiveKind::Farm,
        target: StrategicTarget::Block { cell },
        approach: CellId::new(column, 4),
        score: 2,
        distance: column,
        first_step: CellId::new(1, 2),
    }
}

fn lairs(next_spawn_at: Option<Tick>, mobs: Vec<MobView>) -> ObservedRespawnLairs {
    ObservedRespawnLairs::new(
        RespawnLairConfig::Enabled(RespawnLairSettings::DEFAULT),
        vec![LairStatusView {
            cell: CellId::new(6, 6),
            next_spawn_at,
            living_mobs: u8::from(!mobs.is_empty()),
        }],
        mobs,
    )
}

fn mob() -> MobView {
    MobView {
        id: EntityId(50),
        lair: 0,
        position: Position::center(CellId::new(6, 6)),
        heading: Direction::North,
        frozen: false,
    }
}

#[test]
fn no_birth_inside_fuse_horizon_keeps_the_baseline() {
    let mut work = WorkBudget::new(16);
    let observed = lairs(Some(Tick(121)), Vec::new());
    assert_eq!(charge_empty_lairs(&observed, &mut work), Some(true));
    assert!(!has_imminent_birth(&observed, Tick(120)));
    assert_eq!(work.spent(), 1);
}

#[test]
fn an_existing_living_mob_disables_the_prebirth_preference() {
    let mut work = WorkBudget::new(16);
    assert_eq!(
        charge_empty_lairs(&lairs(Some(Tick(100)), vec![mob()]), &mut work),
        Some(false)
    );
    assert_eq!(work.spent(), 0);
}

#[test]
fn a_clear_baseline_is_not_replaced() {
    let baseline = farm(2);
    let alternative = farm(4);
    let mut work = WorkBudget::new(16);
    let selected = select_safer_farm(
        baseline,
        &[baseline, alternative],
        None,
        &mut work,
        |_, _| Some(true),
    );
    assert!(selected.is_none());
    assert_eq!(work.spent(), 0);
}

#[test]
fn no_clear_alternative_keeps_the_risky_baseline() {
    let baseline = farm(2);
    let alternative = farm(4);
    let mut work = WorkBudget::new(16);
    let selected = select_safer_farm(
        baseline,
        &[baseline, alternative],
        None,
        &mut work,
        |_, _| Some(false),
    );
    assert!(selected.is_none());
    assert_eq!(work.spent(), 2);
}

#[test]
fn exhausted_optional_work_keeps_the_baseline() {
    let baseline = farm(2);
    let alternative = farm(4);
    let mut work = WorkBudget::new(0);
    let selected = select_safer_farm(
        baseline,
        &[baseline, alternative],
        None,
        &mut work,
        |candidate, _| Some(candidate.target != baseline.target),
    );
    assert!(selected.is_none());
    assert_eq!(work.spent(), 0);
}

#[test]
fn a_stalled_target_is_not_selected_again() {
    let baseline = farm(2);
    let stalled = farm(4);
    let alternative = farm(6);
    let mut work = WorkBudget::new(16);
    let selected = select_safer_farm(
        baseline,
        &[baseline, stalled, alternative],
        Some(stalled.target),
        &mut work,
        |candidate, _| Some(candidate.target != baseline.target),
    )
    .unwrap();
    assert_eq!(selected.target, alternative.target);
}

#[test]
fn the_first_reachable_safer_farm_is_preferred() {
    let baseline = farm(2);
    let risky = farm(4);
    let safer = farm(6);
    let later = farm(8);
    let mut work = WorkBudget::new(16);
    let selected = select_safer_farm(
        baseline,
        &[baseline, risky, safer, later],
        None,
        &mut work,
        |candidate, _| {
            Some(matches!(candidate.target, StrategicTarget::Block { cell } if cell.column >= 6))
        },
    )
    .unwrap();
    assert_eq!(selected.target, safer.target);
    assert_eq!(work.spent(), 3);
}

#[test]
fn hard75_inherits_hard70_except_for_its_opening_mode() {
    crate::cpu::policy::planner::version::assert_hard75_inherits_hard70();
}
