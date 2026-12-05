use super::super::super::super::replay_v43;
use super::super::super::super::roster_runtime::EvaluationOperation;
use super::{
    intervention_capture::{CaptureLog, MAX_CAPTURED_OPERATIONS, select_checkpoint_update},
    intervention_scope::SupportedScopeFacts,
    runtime::fixture,
};
use grenadiers_core::game::SeatId;

#[test]
fn checkpoint_selection_keeps_sixty_to_one_hundred_nineteen_update_lead() {
    assert_eq!(select_checkpoint_update(&[0, 60], 30), Some(0));
    assert_eq!(select_checkpoint_update(&[0, 60], 119), Some(0));
    assert_eq!(select_checkpoint_update(&[0, 60], 120), Some(60));
    assert_eq!(select_checkpoint_update(&[60, 120], 179), Some(60));
}

#[test]
fn capture_log_rotates_to_two_checkpoints_and_discards_older_operations() {
    let mut log = CaptureLog::default();
    log.checkpoint(0).unwrap();
    log.slot(0).unwrap();
    log.operations([EvaluationOperation::InputFence(SeatId::One)])
        .unwrap();
    log.checkpoint(60).unwrap();
    log.slot(60).unwrap();
    log.operations([EvaluationOperation::InputFence(SeatId::Two)])
        .unwrap();
    log.checkpoint(120).unwrap();

    assert_eq!(log.checkpoint_updates(), [60, 120]);
    assert_eq!(log.ordinary_operation_count(), 1);
    assert_eq!(log.operations_from(60).unwrap().len(), 2);
}

#[test]
fn capture_log_latches_operation_overflow_without_growing() {
    let mut log = CaptureLog::default();
    log.checkpoint(0).unwrap();
    for _ in 0..MAX_CAPTURED_OPERATIONS {
        log.operations([EvaluationOperation::InputFence(SeatId::One)])
            .unwrap();
    }

    let failure = log
        .operations([EvaluationOperation::InputFence(SeatId::One)])
        .unwrap_err();
    assert_eq!(failure, "death intervention operation cap exceeded");
    assert_eq!(log.ordinary_operation_count(), MAX_CAPTURED_OPERATIONS);
}

#[test]
fn scope_rejects_changed_fuse_and_flame_timings() {
    let supported = current_scope_facts();
    assert!(supported.validate().is_ok(), "{supported:?}");

    let mut changed_fuse = supported.clone();
    changed_fuse.fuse_ticks = 179;
    assert!(changed_fuse.validate().is_err());

    let mut changed_flame = supported;
    changed_flame.flame_ticks = 31;
    assert!(changed_flame.validate().is_err());
}

#[test]
fn scope_rejects_unsupported_bombs_and_dynamic_hazards() {
    let supported = current_scope_facts();

    let mut unsupported_bomb = supported.clone();
    unsupported_bomb.active_bombs_supported = false;
    assert!(unsupported_bomb.validate().is_err());

    let mut dynamic_hazard = supported;
    dynamic_hazard.active_dynamic_hazard = true;
    assert!(dynamic_hazard.validate().is_err());
}

#[test]
fn scope_rejects_active_actor_equipment_or_effects() {
    let mut facts = current_scope_facts();
    facts.active_actor_mechanic = true;
    assert!(facts.validate().is_err());
}

fn current_scope_facts() -> SupportedScopeFacts {
    let mut recording = replay_v43::RecordingRosterRuntime::new_for_evaluation(
        fixture::configuration(),
        fixture::settings(),
        fixture::generation_seeds(39),
        [93; 32],
        Vec::new(),
    )
    .unwrap();
    fixture::start_round(&mut recording).unwrap();
    SupportedScopeFacts::from_state(recording.runtime().state_for_test().unwrap())
}
