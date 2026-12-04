use super::{EpisodeSession, SessionCase, SessionError};

fn case(simulation_seed: u8, update_cap: u64) -> SessionCase {
    SessionCase {
        arena_seed: 11,
        simulation_seed,
        opponent_seed: 31,
        update_cap,
    }
}

#[test]
fn identical_resets_and_steps_repeat_exactly() {
    let mut first = EpisodeSession::new(case(101, 12)).unwrap();
    let mut second = EpisodeSession::new(case(101, 12)).unwrap();
    let initial = first.snapshot().unwrap();
    assert_eq!(initial, second.snapshot().unwrap());
    assert_eq!((initial.physical_tick, initial.running_updates), (180, 0));

    first.apply_action(9).unwrap();
    second.apply_action(9).unwrap();
    let advanced = first.advance_three().unwrap();
    assert_eq!(advanced, second.advance_three().unwrap());
    assert_eq!((advanced.physical_tick, advanced.running_updates), (183, 3));

    let first_finish = first.finish().unwrap();
    let second_finish = second.finish().unwrap();
    assert_eq!(first_finish, second_finish);
    assert!(first_finish.shadow_exact && first_finish.replay_exact);
    assert_eq!(first_finish.outstanding_queue, 0);
}

#[test]
fn private_simulation_rng_does_not_change_the_initial_fair_vector() {
    let first = EpisodeSession::new(case(101, 12)).unwrap();
    let second = EpisodeSession::new(case(202, 12)).unwrap();
    assert_eq!(
        first.snapshot().unwrap().features,
        second.snapshot().unwrap().features
    );
    assert!(first.finish().unwrap().replay_exact);
    assert!(second.finish().unwrap().replay_exact);
}

#[test]
fn invalid_action_does_not_advance_or_change_the_snapshot() {
    let mut session = EpisodeSession::new(case(101, 12)).unwrap();
    let before = session.snapshot().unwrap();
    assert_eq!(session.apply_action(10), Err(SessionError::InvalidAction));
    assert_eq!(session.snapshot().unwrap(), before);
    assert_eq!(session.advance_three(), Err(SessionError::ActionRequired));
    session.apply_action(0).unwrap();
    assert_eq!(session.apply_action(0), Err(SessionError::AdvanceRequired));
    assert!(session.finish().unwrap().replay_exact);
}

#[test]
fn update_cap_truncates_at_the_actual_final_fair_observation() {
    let mut session = EpisodeSession::new(case(101, 2)).unwrap();
    let initial = session.snapshot().unwrap();
    session.apply_action(2).unwrap();
    let step = session.advance_three().unwrap();
    assert!(!step.terminated);
    assert!(step.truncated);
    assert_eq!(step.reward, 0.0);
    assert_eq!(step.running_updates, 2);
    assert_eq!(step.physical_tick, 182);
    assert_ne!(step.features, initial.features);
    assert!(step.features[8 * 195] > initial.features[8 * 195]);
    assert_eq!(step, session.snapshot().unwrap());
    assert!(session.finish().unwrap().replay_exact);
}

#[test]
fn hard_update_cap_never_overshoots_action_quantum_boundaries() {
    let mut one = EpisodeSession::new(case(101, 1)).unwrap();
    one.apply_action(2).unwrap();
    let one_step = one.advance_three().unwrap();
    assert_eq!((one_step.running_updates, one_step.physical_tick), (1, 181));
    assert!(one_step.truncated);
    assert!(one.finish().unwrap().replay_exact);

    let mut four = EpisodeSession::new(case(101, 4)).unwrap();
    four.apply_action(2).unwrap();
    let first = four.advance_three().unwrap();
    assert_eq!((first.running_updates, first.physical_tick), (3, 183));
    assert!(!first.truncated);
    four.apply_action(2).unwrap();
    let second = four.advance_three().unwrap();
    assert_eq!((second.running_updates, second.physical_tick), (4, 184));
    assert!(second.truncated);
    assert!(four.finish().unwrap().replay_exact);
}

#[test]
fn natural_loss_terminates_without_becoming_a_truncation() {
    let mut session = EpisodeSession::new(case(101, 240)).unwrap();
    let mut step = session.snapshot().unwrap();
    for action_index in 0..80 {
        let action = if action_index == 0 { 5 } else { 0 };
        session.apply_action(action).unwrap();
        step = session.advance_three().unwrap();
        if step.terminated || step.truncated {
            break;
        }
    }
    assert!(step.terminated, "{step:?}");
    assert!(!step.truncated);
    assert_eq!(step.reward, -1.0);
    let finish = session.finish().unwrap();
    assert!(finish.shadow_exact && finish.replay_exact);
    assert_eq!(finish.outstanding_queue, 0);
}
