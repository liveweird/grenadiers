use std::collections::{BTreeMap, BTreeSet};

use grenadiers_core::game::SeatId;

use super::{
    Focal, LeagueCase, ReferenceProfile,
    cases::{
        ARENA_SEEDS, DEVELOPMENT_CASE_COUNT, FOCAL_SEED, REFERENCE_SEED, SIMULATION_SEEDS,
        development_cases,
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
fn development_matrix_has_complete_focal_pairs_for_every_case_key() {
    assert_development_matrix(&development_cases());
}

#[test]
#[ignore = "opt-in 128-episode equal-delivery development measurement"]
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
        let focal = matches!(case.focal, Focal::Hard70);
        let seat = case.focal_seat.index();
        let reference = matches!(case.reference, ReferenceProfile::Standard62);
        assert!(full.insert((
            focal,
            case.arena_seed,
            seat,
            case.simulation_seed,
            reference
        )));
        pairs
            .entry((case.arena_seed, seat, case.simulation_seed, reference))
            .or_default()
            .insert(focal);
    }
    assert_eq!(pairs.len(), DEVELOPMENT_CASE_COUNT / 2);
    assert!(
        pairs
            .values()
            .all(|focals| focals == &BTreeSet::from([false, true]))
    );
    for arena in ARENA_SEEDS {
        for seat in 0..2 {
            for simulation in SIMULATION_SEEDS {
                for standard in [false, true] {
                    assert!(pairs.contains_key(&(arena, seat, simulation, standard)));
                }
            }
        }
    }
}
