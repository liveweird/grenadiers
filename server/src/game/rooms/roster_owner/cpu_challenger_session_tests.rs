use std::collections::BTreeSet;

use serde::Deserialize;

use super::{EpisodeSession, SessionCase, SessionError};

const ACTION_PROGRAM_CASES: &str = include_str!("cpu_challenger_action_program_cases.json");

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ActionProgramCorpus {
    cases: Vec<ActionProgramCase>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ActionProgramCase {
    name: String,
    segments: Vec<ActionProgramSegment>,
    bomb_on_start: bool,
    actions: Vec<u8>,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ActionProgramSegment {
    #[serde(rename = "movement")]
    _movement: FixtureMovement,
    chunks: u8,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum FixtureMovement {
    Stop,
    North,
    East,
    South,
    West,
}

fn case(simulation_seed: u8, update_cap: u64) -> SessionCase {
    SessionCase {
        arena_seed: 11,
        simulation_seed,
        opponent_seed: 31,
        update_cap,
    }
}

fn action_program_cases() -> Vec<ActionProgramCase> {
    serde_json::from_str::<ActionProgramCorpus>(ACTION_PROGRAM_CASES)
        .expect("shared action-program corpus must be valid")
        .cases
}

fn assert_fair_observation(step: &super::SessionStep) {
    assert_eq!(step.features.len(), super::encoder::FEATURE_COUNT);
    assert!(step.features.iter().all(|feature| feature.is_finite()));
    assert!(
        step.features
            .iter()
            .all(|feature| (-1.0..=1.0).contains(feature))
    );
}

fn challenger_physical_bombs(session: &EpisodeSession) -> usize {
    let state = session.driver.runtime.state_for_test().unwrap();
    let challenger = state.actors()[0].id();
    state
        .world()
        .bombs()
        .values()
        .filter(|bomb| bomb.owner() == challenger)
        .count()
}

#[test]
fn shared_action_program_cases_cover_primitive_ids_and_declared_bounds() {
    let cases = action_program_cases();
    let initial_actions = cases
        .iter()
        .map(|case| case.actions[0])
        .collect::<BTreeSet<_>>();

    assert_eq!(cases.len(), 10);
    assert_eq!(initial_actions, (0..10).collect());
    for case in cases {
        assert!(!case.name.is_empty());
        assert!((1..=3).contains(&case.segments.len()), "{}", case.name);
        assert!((2..=4).contains(&case.actions.len()), "{}", case.name);
        assert_eq!(case.actions.last(), Some(&0), "{}", case.name);

        let chunks = case
            .segments
            .iter()
            .map(|segment| usize::from(segment.chunks))
            .sum::<usize>();
        assert!((1..=3).contains(&chunks), "{}", case.name);
        for segment in case.segments {
            assert!((1..=3).contains(&segment.chunks), "{}", case.name);
        }
        assert!(case.actions.iter().all(|action| *action < 10));
        assert!(case.actions.len() * 3 <= 12);
        assert_eq!(
            case.actions
                .iter()
                .enumerate()
                .filter(|(_, action)| **action >= 5)
                .map(|(index, _)| index)
                .collect::<Vec<_>>(),
            if case.bomb_on_start { vec![0] } else { vec![] },
            "{}",
            case.name
        );
        assert_eq!(
            case.actions.iter().filter(|action| **action >= 5).count(),
            usize::from(case.bomb_on_start),
            "{}",
            case.name
        );
    }
}

#[test]
fn shared_action_program_primitives_preserve_fair_replay_and_cleanup() {
    for (index, program) in action_program_cases().into_iter().enumerate() {
        let mut session = EpisodeSession::new(case(101 + index as u8, 12)).unwrap();
        assert_fair_observation(&session.snapshot().unwrap());
        let mut attempted = 0;
        let mut position_before_stop = None;
        let mut position_after_stop = None;
        for action in &program.actions {
            if attempted + 1 == program.actions.len() {
                let features = session.snapshot().unwrap().features;
                position_before_stop = Some([features[8 * 195], features[8 * 195 + 1]]);
            }
            session.apply_action(*action).unwrap();
            attempted += 1;
            let step = session.advance_three().unwrap();
            assert_fair_observation(&step);
            if attempted == program.actions.len() {
                position_after_stop = Some([step.features[8 * 195], step.features[8 * 195 + 1]]);
            }
            if step.terminated || step.truncated {
                break;
            }
        }

        assert_eq!(attempted, program.actions.len(), "{}", program.name);
        assert_eq!(
            position_after_stop, position_before_stop,
            "the final Stop must hold the fair position for {}",
            program.name
        );
        assert_eq!(
            session.snapshot().unwrap().running_updates,
            3 * program.actions.len() as u64,
            "{}",
            program.name
        );
        let bomb_requests = usize::try_from(session.manual_id).unwrap();
        assert_eq!(
            bomb_requests,
            usize::from(program.bomb_on_start),
            "{}",
            program.name
        );
        assert!(bomb_requests <= 1, "{}", program.name);
        let physical_placements = challenger_physical_bombs(&session);
        assert!(physical_placements <= bomb_requests, "{}", program.name);
        let finish = session.finish().unwrap();
        assert!(
            finish.shadow_exact && finish.replay_exact,
            "{}",
            program.name
        );
        assert_eq!(finish.outstanding_queue, 0, "{}", program.name);
    }
}

#[test]
fn truncation_caps_stop_action_programs_before_later_chunks_are_attempted() {
    let program = action_program_cases()
        .into_iter()
        .find(|case| case.actions == [7, 2, 3, 0])
        .expect("turning maximum-length fixture");

    for (cap, expected_attempts) in [(1, 1), (2, 1), (4, 2), (7, 3)] {
        let mut session = EpisodeSession::new(case(101, cap)).unwrap();
        let mut attempted = 0;
        let mut final_step = session.snapshot().unwrap();
        for action in &program.actions {
            session.apply_action(*action).unwrap();
            attempted += 1;
            final_step = session.advance_three().unwrap();
            if final_step.terminated || final_step.truncated {
                break;
            }
        }

        assert!(final_step.truncated && !final_step.terminated, "cap {cap}");
        assert_eq!(final_step.running_updates, cap, "cap {cap}");
        assert_eq!(attempted, expected_attempts, "cap {cap}");
        assert!(attempted < program.actions.len(), "cap {cap}");
        assert_eq!(session.manual_id, 1, "cap {cap}");
        let finish = session.finish().unwrap();
        assert!(finish.shadow_exact && finish.replay_exact, "cap {cap}");
        assert_eq!(finish.outstanding_queue, 0, "cap {cap}");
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
fn natural_loss_stops_a_declared_program_before_its_later_stop() {
    let mut session = EpisodeSession::new(case(101, 240)).unwrap();
    session.apply_action(5).unwrap();
    let mut step = session.advance_three().unwrap();
    while step.running_updates < 180 {
        assert!(!step.terminated && !step.truncated, "{step:?}");
        session.apply_action(0).unwrap();
        step = session.advance_three().unwrap();
    }
    assert_eq!(step.running_updates, 180);

    let program = action_program_cases()
        .into_iter()
        .find(|case| case.name == "stop_without_bomb")
        .expect("non-Bomb Stop fixture");
    let mut attempted = 0;
    for action in &program.actions {
        session.apply_action(*action).unwrap();
        attempted += 1;
        step = session.advance_three().unwrap();
        if step.terminated || step.truncated {
            break;
        }
    }
    assert!(step.terminated, "{step:?}");
    assert!(!step.truncated);
    assert_eq!(step.reward, -1.0);
    assert!((181..=183).contains(&step.running_updates), "{step:?}");
    assert_eq!(
        attempted, 1,
        "later Stop must not be sent after termination"
    );
    assert!(attempted < program.actions.len());
    assert_eq!(session.manual_id, 1);
    assert_eq!(challenger_physical_bombs(&session), 0);
    let finish = session.finish().unwrap();
    assert!(finish.shadow_exact && finish.replay_exact);
    assert_eq!(finish.outstanding_queue, 0);
}
