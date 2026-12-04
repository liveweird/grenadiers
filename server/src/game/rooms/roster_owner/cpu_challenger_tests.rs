use grenadiers_core::{
    cpu::{Intent, ManualIntent, MovementIntent, Observation},
    game::{Direction, SeatId, Tick},
};

use super::{
    AcceptedHistory, ChallengerController, ControllerDecision, ControllerProposal,
    ControllerRefusal, MovementLease, OBSERVATION_INTERVAL_UPDATES, ReferenceController,
    ScheduledDecision,
    runner::{ChallengerCase, run},
};

#[test]
fn challenger_schedule_samples_every_three_updates_and_executes_next_update() {
    let proposal = ControllerProposal {
        intent: Intent::moving(Direction::East),
        hold_updates: 3,
    };
    for update in 0..12 {
        let observed = Tick(180 + update);
        assert_eq!(
            ScheduledDecision::at_cadence(Tick(update), observed, proposal)
                .map(|value| value.execution_tick),
            update
                .is_multiple_of(OBSERVATION_INTERVAL_UPDATES)
                .then_some(Tick(181 + update)),
        );
    }
}

#[test]
fn movement_lease_honors_one_and_twelve_update_holds() {
    let one = MovementLease::new(0, 1).unwrap();
    assert!(!one.stop_due(0));
    assert!(one.stop_due(1));

    let twelve = MovementLease::new(7, 12).unwrap();
    assert!(!twelve.stop_due(18));
    assert!(twelve.stop_due(19));
    assert!(MovementLease::new(0, 0).is_none());
    assert!(MovementLease::new(0, 13).is_none());
}

#[test]
fn accepted_history_is_bounded_and_never_records_rejected_input() {
    let mut history = AcceptedHistory::new(SeatId::One);
    history.record_rejection();
    assert!(history.admissions().is_empty());

    for tick in 1..=40 {
        history.record_admission(
            Tick(tick),
            Some(MovementIntent::Direction(Direction::South)),
            tick % 2 == 0,
        );
    }
    assert_eq!(history.admissions().len(), 32);
    assert_eq!(
        history.admissions().front().unwrap().execution_tick,
        Tick(9)
    );
    assert_eq!(
        history.admissions().back().unwrap().execution_tick,
        Tick(40)
    );
    assert_eq!(history.ordinary_input_rejections(), 1);
}

#[test]
fn reference_controller_declares_bomb_requests_without_claiming_placement() {
    let first = ReferenceController::proposal_for(Tick(0));
    assert_eq!(first.intent.movement, MovementIntent::Stop);
    assert_eq!(first.intent.manual, Some(ManualIntent::Bomb));
    assert_eq!(first.hold_updates, 3);

    let next = ReferenceController::proposal_for(Tick(3));
    assert_eq!(next.intent, Intent::moving(Direction::East));
    assert_eq!(next.hold_updates, 3);
}

#[test]
fn refusal_categories_remain_distinct_from_engine_rejection() {
    assert_ne!(
        ControllerDecision::Refusal(ControllerRefusal::UnsupportedScene),
        ControllerDecision::Refusal(ControllerRefusal::Strategic),
    );
    assert_ne!(
        ControllerDecision::Refusal(ControllerRefusal::Strategic),
        ControllerDecision::Refusal(ControllerRefusal::WorkExhausted),
    );
}

#[test]
fn cpu_challenger_smoke() {
    const CASES: [ChallengerCase; 8] = [
        ChallengerCase {
            label: "smoke-01",
            arena_seed: 11,
            simulation_seed: 101,
            cpu_seed: 31,
        },
        ChallengerCase {
            label: "smoke-02",
            arena_seed: 17,
            simulation_seed: 103,
            cpu_seed: 37,
        },
        ChallengerCase {
            label: "smoke-03",
            arena_seed: 23,
            simulation_seed: 107,
            cpu_seed: 41,
        },
        ChallengerCase {
            label: "smoke-04",
            arena_seed: 29,
            simulation_seed: 109,
            cpu_seed: 43,
        },
        ChallengerCase {
            label: "smoke-05",
            arena_seed: 31,
            simulation_seed: 113,
            cpu_seed: 47,
        },
        ChallengerCase {
            label: "smoke-06",
            arena_seed: 37,
            simulation_seed: 127,
            cpu_seed: 53,
        },
        ChallengerCase {
            label: "smoke-07",
            arena_seed: 41,
            simulation_seed: 131,
            cpu_seed: 59,
        },
        ChallengerCase {
            label: "smoke-08",
            arena_seed: 43,
            simulation_seed: 137,
            cpu_seed: 61,
        },
    ];
    let mut reports = Vec::new();
    for case in CASES {
        let report = run(case, 240, &mut ReferenceController).unwrap();
        assert!(report.shadow_exact && report.replay_exact, "{report:?}");
        assert_eq!(report.observation_interval_updates, 3);
        assert_eq!(report.input_delay_updates, 1);
        assert!(!report.non_exempt_stall_metrics_available);
        assert_eq!(report.schedule[0].sampled_running_update, 0);
        assert_eq!(report.schedule[0].observed_tick, 180);
        assert_eq!(report.schedule[0].execution_tick, 181);
        assert!(report.opponent_queue.delivered > 0, "{report:?}");
        assert_eq!(report.actions.bombs_proposed, 1, "{report:?}");
        assert_eq!(report.actions.bombs_admitted, 1, "{report:?}");
        assert_eq!(report.actions.bombs_physically_placed, 1, "{report:?}");
        assert_eq!(report.actions.bombs_detonated, 1, "{report:?}");
        assert!(report.schedule.iter().all(|sample| {
            sample.observed_tick.is_multiple_of(3)
                && sample.execution_tick == sample.observed_tick + 1
        }));
        reports.push(report);
    }
    assert_eq!(
        reports[0],
        run(CASES[0], 240, &mut ReferenceController).unwrap(),
    );
    for report in &reports {
        println!(
            "GRENADIERS_CPU_CHALLENGER_REPORT={}",
            serde_json::to_string(report).unwrap()
        );
    }
}

struct ExhaustingController {
    calls: usize,
}

impl ChallengerController for ExhaustingController {
    fn identity(&self) -> &'static str {
        "exhaustion-test-controller"
    }

    fn decide(
        &mut self,
        _observation: &Observation,
        _accepted: &AcceptedHistory,
    ) -> ControllerDecision {
        self.calls += 1;
        if self.calls == 1 {
            ControllerDecision::Proposal(ControllerProposal {
                intent: Intent::moving(Direction::East),
                hold_updates: 12,
            })
        } else {
            ControllerDecision::Refusal(ControllerRefusal::WorkExhausted)
        }
    }
}

#[test]
fn work_exhaustion_stops_prior_movement_and_preserves_controller_identity() {
    let report = run(
        ChallengerCase {
            label: "exhaustion",
            arena_seed: 11,
            simulation_seed: 101,
            cpu_seed: 31,
        },
        5,
        &mut ExhaustingController { calls: 0 },
    )
    .unwrap();
    assert_eq!(report.experiment_identity, "exhaustion-test-controller");
    assert_eq!(report.actions.work_exhausted, 1);
    assert_eq!(report.actions.fallback_stops, 1);
}

struct OneUpdateController;

impl ChallengerController for OneUpdateController {
    fn identity(&self) -> &'static str {
        "one-update-test-controller"
    }

    fn decide(
        &mut self,
        _observation: &Observation,
        _accepted: &AcceptedHistory,
    ) -> ControllerDecision {
        ControllerDecision::Proposal(ControllerProposal {
            intent: Intent::moving(Direction::East),
            hold_updates: 1,
        })
    }
}

#[test]
fn one_update_hold_admits_an_expiry_stop_before_the_next_cadence() {
    let report = run(
        ChallengerCase {
            label: "hold-one",
            arena_seed: 11,
            simulation_seed: 101,
            cpu_seed: 31,
        },
        3,
        &mut OneUpdateController,
    )
    .unwrap();
    assert_eq!(report.actions.lease_expiry_stops, 1);
}
