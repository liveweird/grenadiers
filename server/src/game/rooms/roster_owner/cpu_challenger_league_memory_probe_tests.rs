use grenadiers_core::game::SeatId;
use serde_json::Value;

use super::{Focal, LeagueCase, ReferenceProfile, memory_probe, run, run_with_authentic_cost};

fn expected_catalog() -> [(&'static str, LeagueCase); 10] {
    [
        (
            "native-0",
            LeagueCase {
                label: "development-authentic-partial-cost",
                arena_seed: 11,
                simulation_seed: 101,
                focal_seed: 47,
                reference_seed: 31,
                focal: Focal::Hard70,
                focal_seat: SeatId::One,
                reference: ReferenceProfile::Standard62,
            },
        ),
        (
            "native-1",
            LeagueCase {
                label: "development-authentic-partial-cost",
                arena_seed: 17,
                simulation_seed: 211,
                focal_seed: 47,
                reference_seed: 31,
                focal: Focal::Hard70,
                focal_seat: SeatId::Two,
                reference: ReferenceProfile::Standard62,
            },
        ),
        (
            "native-2",
            LeagueCase {
                label: "development-authentic-partial-cost",
                arena_seed: 29,
                simulation_seed: 211,
                focal_seed: 47,
                reference_seed: 31,
                focal: Focal::Hard70,
                focal_seat: SeatId::One,
                reference: ReferenceProfile::Standard62,
            },
        ),
        (
            "native-3",
            LeagueCase {
                label: "development-authentic-partial-cost",
                arena_seed: 31,
                simulation_seed: 101,
                focal_seed: 47,
                reference_seed: 31,
                focal: Focal::Hard70,
                focal_seat: SeatId::Two,
                reference: ReferenceProfile::Standard62,
            },
        ),
        laboratory(
            "laboratory-0",
            11,
            101,
            Focal::Search,
            SeatId::One,
            ReferenceProfile::Hard70,
        ),
        laboratory(
            "laboratory-1",
            17,
            211,
            Focal::Search,
            SeatId::Two,
            ReferenceProfile::Hard70,
        ),
        laboratory(
            "laboratory-2",
            29,
            101,
            Focal::Search,
            SeatId::One,
            ReferenceProfile::AggressiveReactive,
        ),
        laboratory(
            "laboratory-3",
            31,
            211,
            Focal::Search,
            SeatId::Two,
            ReferenceProfile::AggressiveReactive,
        ),
        laboratory(
            "laboratory-4",
            11,
            211,
            Focal::Hard70,
            SeatId::One,
            ReferenceProfile::AggressiveReactive,
        ),
        laboratory(
            "laboratory-5",
            17,
            101,
            Focal::Hard70,
            SeatId::Two,
            ReferenceProfile::AggressiveReactive,
        ),
    ]
}

fn laboratory(
    selector: &'static str,
    arena_seed: u8,
    simulation_seed: u8,
    focal: Focal,
    focal_seat: SeatId,
    reference: ReferenceProfile,
) -> (&'static str, LeagueCase) {
    (
        selector,
        LeagueCase {
            label: "development-laboratory-projection",
            arena_seed,
            simulation_seed,
            focal_seed: 47,
            reference_seed: 31,
            focal,
            focal_seat,
            reference,
        },
    )
}

#[test]
fn selector_requires_one_exact_allowlisted_value() {
    let missing = memory_probe::case_from_selector(None);
    let invalid = memory_probe::case_from_selector(Some("native-4"));
    let empty = memory_probe::case_from_selector(Some(""));

    assert_eq!(
        missing.unwrap_err(),
        "GRENADIERS_CPU_MEMORY_CASE is required"
    );
    assert!(invalid.unwrap_err().contains("native-4"));
    assert!(empty.is_err());
}

#[test]
fn catalog_matches_the_existing_native_and_laboratory_probe_cases() {
    let expected = expected_catalog();
    let actual = memory_probe::catalog();

    assert_eq!(actual, expected);
    for (selector, league_case) in expected {
        assert_eq!(memory_probe::case_by_selector(selector), Ok(league_case));
    }
}

#[test]
fn summary_envelope_is_versioned_fixed_cap_and_cost_disabled() {
    let report = run(memory_probe::case_by_selector("native-0").unwrap(), 0).unwrap();
    let json = memory_probe::summary_json("native-0", report).unwrap();
    let value: Value = serde_json::from_str(&json).unwrap();

    assert_eq!(value["scope"], "league-process-memory-episode-v1");
    assert_eq!(value["selector"], "native-0");
    assert_eq!(value["updateCap"], 1_200);
    assert_eq!(value["costMode"], "disabled");
    assert!(value["report"].is_object());
}

#[test]
fn ordinary_cases_omit_all_sidecars_and_match_cost_mode_without_timing() {
    for selector in ["native-0", "laboratory-0", "laboratory-2", "laboratory-4"] {
        let league_case = memory_probe::case_by_selector(selector).unwrap();
        let ordinary = run(league_case, 4).expect("ordinary memory-probe case");
        let instrumented =
            run_with_authentic_cost(league_case, 4).expect("instrumented parity case");
        let value = serde_json::to_value(&ordinary).unwrap();
        let root = value.as_object().unwrap();

        super::authentic_cost_tests::assert_nontiming_parity(&instrumented, &ordinary);
        assert!(ordinary.shadow_exact && ordinary.replay_exact);
        assert_eq!(ordinary.pending_queue_after_drain, 0);
        assert_eq!(ordinary.outstanding_controllers, 0);
        for field in [
            "authenticSubmissionCost",
            "authenticProjectionCost",
            "authenticObservationCost",
            "authenticServiceCost",
            "authenticWorkerCost",
            "laboratoryProjectionCost",
            "laboratoryControlCost",
            "updateCost",
        ] {
            assert!(
                !root.contains_key(field),
                "unexpected {field} for {selector}"
            );
        }
    }
}

#[test]
#[ignore = "opt-in isolated process peak-RSS episode; run alone in a fresh child"]
fn isolated_process_memory_episode() {
    memory_probe::run().expect("isolated process memory episode");
}
