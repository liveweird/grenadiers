use super::{Focal, LeagueCase};

pub(super) fn cost_attribution(case: LeagueCase) -> &'static str {
    if case.reference.authentic_profile().is_some() {
        "search is decision-local; authentic reference planning is per-seat worker execution"
    } else if case.focal == Focal::Hard70 {
        "reactive ingestion and planning are decision-local; authentic focal planning is per-seat worker execution"
    } else {
        "search and reactive ingestion and planning are decision-local"
    }
}

pub(super) fn cost_coverage(case: LeagueCase) -> &'static str {
    if case.reference.authentic_profile().is_some() {
        "reference excludes queue wait and synchronous renewal work; continuation ticks are first-lifecycle and counters cumulative"
    } else if case.focal == Focal::Hard70 {
        "reactive work and time include ingestion and planning; focal excludes queue wait and synchronous renewal work"
    } else {
        "laboratory policy ingestion, planning work and decision time are cumulative"
    }
}
