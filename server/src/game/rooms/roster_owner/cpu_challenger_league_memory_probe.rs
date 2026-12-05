use grenadiers_core::game::SeatId;
use serde::Serialize;

use super::{Focal, LeagueCase, LeagueReport, ReferenceProfile};

const ENV_SELECTOR: &str = "GRENADIERS_CPU_MEMORY_CASE";
const UPDATE_CAP: u64 = 1_200;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProcessMemorySummary {
    scope: &'static str,
    selector: &'static str,
    update_cap: u64,
    cost_mode: &'static str,
    report: LeagueReport,
}

const fn native(
    selector: &'static str,
    arena_seed: u8,
    simulation_seed: u8,
    focal_seat: SeatId,
) -> (&'static str, LeagueCase) {
    (
        selector,
        LeagueCase {
            label: "development-authentic-partial-cost",
            arena_seed,
            simulation_seed,
            focal_seed: 47,
            reference_seed: 31,
            focal: Focal::Hard70,
            focal_seat,
            reference: ReferenceProfile::Standard62,
        },
    )
}

const fn laboratory(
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

pub(super) const fn catalog() -> [(&'static str, LeagueCase); 10] {
    [
        native("native-0", 11, 101, SeatId::One),
        native("native-1", 17, 211, SeatId::Two),
        native("native-2", 29, 211, SeatId::One),
        native("native-3", 31, 101, SeatId::Two),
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

pub(super) fn case_by_selector(selector: &str) -> Result<LeagueCase, String> {
    catalog()
        .into_iter()
        .find_map(|(candidate, league_case)| (selector == candidate).then_some(league_case))
        .ok_or_else(|| {
            format!("invalid {ENV_SELECTOR} {selector:?}; expected native-0..3 or laboratory-0..5")
        })
}

pub(super) fn case_from_selector(selector: Option<&str>) -> Result<LeagueCase, String> {
    let selector = selector.ok_or_else(|| format!("{ENV_SELECTOR} is required"))?;
    case_by_selector(selector)
}

pub(super) fn summary_json(selector: &str, report: LeagueReport) -> Result<String, String> {
    let (selector, _) = catalog()
        .into_iter()
        .find(|(candidate, _)| selector == *candidate)
        .ok_or_else(|| format!("invalid {ENV_SELECTOR} {selector:?}"))?;
    serde_json::to_string(&ProcessMemorySummary {
        scope: "league-process-memory-episode-v1",
        selector,
        update_cap: UPDATE_CAP,
        cost_mode: "disabled",
        report,
    })
    .map_err(|error| format!("serialize process-memory summary: {error}"))
}

pub(super) fn run() -> Result<(), String> {
    let selector = std::env::var(ENV_SELECTOR)
        .map_err(|_| format!("{ENV_SELECTOR} is required and must be valid UTF-8"))?;
    let league_case = case_from_selector(Some(&selector))?;
    let report = super::run(league_case, UPDATE_CAP)?;
    let summary = summary_json(&selector, report)?;
    println!("GRENADIERS_CPU_PROCESS_MEMORY_SUMMARY={summary}");
    Ok(())
}
