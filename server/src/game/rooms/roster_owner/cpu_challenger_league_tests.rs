use std::collections::{BTreeMap, BTreeSet};

use grenadiers_core::game::SeatId;

use super::{
    Focal, LeagueCase, ReferenceProfile,
    cases::{
        ARENA_SEEDS, DEVELOPMENT_CASE_COUNT, FOCAL_SEED, ORIGINAL_DEVELOPMENT_CASE_COUNT,
        REFERENCE_SEED, SIMULATION_SEEDS, development_cases,
    },
    run,
};

const REPORT_PREFIX: &str = "GRENADIERS_CPU_LEAGUE_REPORT=";

fn case(focal: Focal, focal_seat: SeatId, reference: ReferenceProfile) -> LeagueCase {
    LeagueCase {
        label: "equal-delivery-smoke",
        arena_seed: 31,
        simulation_seed: 47,
        focal_seed: 59,
        reference_seed: 61,
        focal,
        focal_seat,
        reference,
    }
}

#[test]
fn search_smoke_rotates_physical_seats_on_the_same_map() {
    let one = run(
        case(Focal::Search, SeatId::One, ReferenceProfile::Hard70),
        9,
    )
    .expect("seat-one search league");
    let two = run(
        case(Focal::Search, SeatId::Two, ReferenceProfile::Hard70),
        9,
    )
    .expect("seat-two search league");

    assert_eq!(one.spawns, two.spawns);
    assert_eq!(one.focal_seat, "one");
    assert_eq!(two.focal_seat, "two");
    assert_eq!(one.schedule.len(), 6);
    assert_eq!(two.schedule.len(), 6);
    assert!(one.schedule.as_chunks::<2>().0.iter().all(|pair| {
        pair[0].publication_tick == pair[1].publication_tick
            && pair[0].observed_tick == pair[1].observed_tick
            && pair[0].earliest_mailbox_tick == pair[0].observed_tick + 1
    }));
    assert!(one.shadow_exact && one.replay_exact && two.shadow_exact && two.replay_exact);
    assert_eq!(one.cpu_actions + two.cpu_actions, 0);
    assert!(one.empty_cpu_provenance && two.empty_cpu_provenance);
    for report in [&one, &two] {
        let focal = if report.focal_seat == "one" { 0 } else { 1 };
        assert!(report.sides[focal].search_program_diagnostics.is_some());
        assert!(report.sides[1 - focal].search_program_diagnostics.is_none());
        let sides = serde_json::to_value(report).unwrap()["sides"]
            .as_array()
            .unwrap()
            .clone();
        assert!(sides[focal].get("searchProgramDiagnostics").is_some());
        assert!(sides[1 - focal].get("searchProgramDiagnostics").is_none());
    }
}

#[test]
fn frozen_hard70_focal_uses_the_authentic_driver_on_both_human_seats() {
    let report = run(
        case(Focal::Hard70, SeatId::Two, ReferenceProfile::Hard70),
        240,
    )
    .expect("Hard70 league baseline");

    assert_eq!(
        report.controller_identities,
        [
            ReferenceProfile::Hard70.identity(),
            Focal::Hard70.identity(),
        ]
    );
    assert_eq!(report.controller_rng_fingerprints, [Some(61), Some(59)]);
    assert!(report.human_actions > 0);
    assert_eq!(report.cpu_actions, 0);
    assert!(report.queue.dequeued > 0);
    assert_eq!(
        report.queue.dequeued,
        report.queue.delivered
            + report.queue.cancelled
            + report.queue.failed
            + report.queue.dropped
    );
    assert_eq!(report.outstanding_controllers, 0);
    assert_eq!(report.pending_queue_after_drain, 0);
    assert!(report.shadow_exact && report.replay_exact);
    assert!(
        report
            .sides
            .iter()
            .all(|side| side.search_program_diagnostics.is_none())
    );
    assert!(
        serde_json::to_value(&report).unwrap()["sides"]
            .as_array()
            .unwrap()
            .iter()
            .all(|side| side.get("searchProgramDiagnostics").is_none())
    );
    assert!(
        report
            .sides
            .iter()
            .all(|side| side.controller_refusal_reasons.is_none())
    );
    let serialized = serde_json::to_value(&report).expect("serialize authentic league report");
    assert!(serialized["sides"].as_array().unwrap().iter().all(|side| {
        side.as_object()
            .is_some_and(|side| !side.contains_key("controllerRefusalReasons"))
    }));
}

#[test]
fn standard62_opponent_uses_its_frozen_authentic_profile() {
    let report = run(
        case(Focal::Hard70, SeatId::One, ReferenceProfile::Standard62),
        3,
    )
    .expect("Standard62 league smoke");

    assert_eq!(report.reference_identity, "standard-v62-authentic-driver");
    assert_eq!(report.cpu_actions, 0);
    assert!(report.shadow_exact && report.replay_exact);
}

#[test]
fn reactive_reference_rotates_seats_with_paired_public_views_and_no_cpu_provenance() {
    for focal_seat in [SeatId::One, SeatId::Two] {
        let report = run(
            case(
                Focal::Search,
                focal_seat,
                ReferenceProfile::AggressiveReactive,
            ),
            9,
        )
        .expect("reactive reference league smoke");
        let reference_seat = match focal_seat {
            SeatId::One => SeatId::Two,
            SeatId::Two => SeatId::One,
            SeatId::Three | SeatId::Four => unreachable!(),
        };

        assert_eq!(
            report.controller_identities[reference_seat.index()],
            "aggressive-reactive-v2"
        );
        assert_eq!(
            report.controller_rng_fingerprints[reference_seat.index()],
            None
        );
        assert!(!report.reference_delays_are_intrinsic);
        assert_eq!(
            report.controller_cost_attribution,
            "search and reactive ingestion and planning are decision-local"
        );
        assert_eq!(report.schedule.len(), 6);
        assert!(report.schedule.as_chunks::<2>().0.iter().all(|pair| {
            pair[0].publication_tick == pair[1].publication_tick
                && pair[0].observed_tick == pair[1].observed_tick
                && pair[0].earliest_mailbox_tick == pair[0].observed_tick + 1
        }));
        assert_eq!(report.cpu_actions, 0);
        assert!(report.empty_cpu_provenance);
        assert!(report.shadow_exact && report.replay_exact);
        assert_eq!(report.queue.dequeued, 0);
        let reactive = &report.sides[reference_seat.index()];
        assert!(reactive.decisions > 0);
        assert!(reactive.controller_work.is_some());
        assert_eq!(reactive.planner_jobs_dequeued, 0);
        assert_eq!(reactive.planner_jobs_timed, 0);
        assert_eq!(reactive.rng_draws, 0);
        assert!(reactive.route_timing.is_empty());
        assert_eq!(reactive.continuation_first_admission_tick, None);
        assert_eq!(reactive.continuation_cumulative_command_commits, 0);
        let reasons = reactive
            .controller_refusal_reasons
            .as_ref()
            .expect("reactive refusal attribution");
        assert_eq!(
            reasons.unsupported_scene
                + reasons.strategic
                + reasons.work_exhausted
                + reasons.boundary_other,
            reactive.refusals
        );
        assert!(
            report.sides[focal_seat.index()]
                .controller_refusal_reasons
                .is_none()
        );
        let serialized = serde_json::to_value(&report).expect("serialize reactive league report");
        let sides = serialized["sides"].as_array().unwrap();
        assert!(
            sides[focal_seat.index()]
                .as_object()
                .is_some_and(|side| !side.contains_key("controllerRefusalReasons"))
        );
        assert_eq!(
            sides[reference_seat.index()]["controllerRefusalReasons"]
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect::<BTreeSet<_>>(),
            BTreeSet::from([
                "boundaryOther",
                "strategic",
                "unsupportedScene",
                "workExhausted",
            ])
        );
    }
}

#[test]
fn development_matrix_has_complete_focal_pairs_for_every_case_key() {
    assert_development_matrix(&development_cases());
}

#[test]
fn original_development_prefix_retains_its_exact_order_and_labels() {
    let cases = development_cases();
    let mut index = 0;
    for focal in [Focal::Search, Focal::Hard70] {
        for arena_seed in ARENA_SEEDS {
            for focal_seat in [SeatId::One, SeatId::Two] {
                for simulation_seed in SIMULATION_SEEDS {
                    for reference in [ReferenceProfile::Hard70, ReferenceProfile::Standard62] {
                        let case = cases[index];
                        assert_eq!(case.focal, focal);
                        assert_eq!(case.arena_seed, arena_seed);
                        assert_eq!(case.focal_seat, focal_seat);
                        assert_eq!(case.simulation_seed, simulation_seed);
                        assert_eq!(case.reference, reference);
                        assert_eq!(
                            case.label,
                            match focal {
                                Focal::Search => "development-search",
                                Focal::Hard70 => "development-hard70",
                            }
                        );
                        index += 1;
                    }
                }
            }
        }
    }
    assert_eq!(index, ORIGINAL_DEVELOPMENT_CASE_COUNT);
}

#[test]
#[ignore = "opt-in 192-episode equal-delivery development measurement"]
fn cpu_challenger_league_development() {
    let cases = development_cases();
    assert_development_matrix(&cases);
    for case in cases {
        let report = run(case, super::LEAGUE_UPDATE_CAP).expect("development league episode");
        println!(
            "{REPORT_PREFIX}{}",
            serde_json::to_string(&report).expect("serialize league report")
        );
    }
}

fn assert_development_matrix(cases: &[LeagueCase]) {
    assert_eq!(cases.len(), DEVELOPMENT_CASE_COUNT);
    let mut full = BTreeSet::new();
    let mut pairs = BTreeMap::<_, BTreeSet<_>>::new();
    for case in cases {
        assert!(ARENA_SEEDS.contains(&case.arena_seed));
        assert!(!(160..=191).contains(&case.arena_seed));
        assert!(SIMULATION_SEEDS.contains(&case.simulation_seed));
        assert_eq!(case.focal_seed, FOCAL_SEED);
        assert_eq!(case.reference_seed, REFERENCE_SEED);
        let seat = case.focal_seat.index();
        assert!(full.insert((
            case.focal,
            case.arena_seed,
            seat,
            case.simulation_seed,
            case.reference
        )));
        pairs
            .entry((case.arena_seed, seat, case.simulation_seed, case.reference))
            .or_default()
            .insert(case.focal);
    }
    assert_eq!(pairs.len(), DEVELOPMENT_CASE_COUNT / 2);
    assert!(
        pairs
            .values()
            .all(|focals| { focals == &BTreeSet::from([Focal::Search, Focal::Hard70]) })
    );
    for arena in ARENA_SEEDS {
        for seat in 0..2 {
            for simulation in SIMULATION_SEEDS {
                for reference in [
                    ReferenceProfile::Hard70,
                    ReferenceProfile::Standard62,
                    ReferenceProfile::AggressiveReactive,
                ] {
                    assert!(pairs.contains_key(&(arena, seat, simulation, reference)));
                }
            }
        }
    }
    assert!(
        cases[..ORIGINAL_DEVELOPMENT_CASE_COUNT]
            .iter()
            .all(|case| case.reference != ReferenceProfile::AggressiveReactive)
    );
    assert!(
        cases[ORIGINAL_DEVELOPMENT_CASE_COUNT..]
            .iter()
            .all(|case| case.reference == ReferenceProfile::AggressiveReactive)
    );
}
