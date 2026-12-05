use grenadiers_core::game::SeatId;

use super::{Focal, LeagueCase, ReferenceProfile};

pub(super) const ARENA_SEEDS: [u8; 8] = [11, 17, 23, 29, 31, 37, 41, 43];
pub(super) const SIMULATION_SEEDS: [u8; 2] = [101, 211];
pub(super) const FOCAL_SEED: u8 = 47;
pub(super) const REFERENCE_SEED: u8 = 31;
pub(super) const ORIGINAL_DEVELOPMENT_CASE_COUNT: usize = 128;
pub(super) const DEVELOPMENT_CASE_COUNT: usize = 192;

pub(super) fn development_cases() -> Vec<LeagueCase> {
    let mut cases = Vec::with_capacity(DEVELOPMENT_CASE_COUNT);
    for focal in [Focal::Search, Focal::Hard70] {
        for arena_seed in ARENA_SEEDS {
            for focal_seat in [SeatId::One, SeatId::Two] {
                for simulation_seed in SIMULATION_SEEDS {
                    for reference in [ReferenceProfile::Hard70, ReferenceProfile::Standard62] {
                        cases.push(LeagueCase {
                            label: match focal {
                                Focal::Search => "development-search",
                                Focal::Hard70 => "development-hard70",
                            },
                            arena_seed,
                            simulation_seed,
                            focal_seed: FOCAL_SEED,
                            reference_seed: REFERENCE_SEED,
                            focal,
                            focal_seat,
                            reference,
                        });
                    }
                }
            }
        }
    }
    for focal in [Focal::Search, Focal::Hard70] {
        for arena_seed in ARENA_SEEDS {
            for focal_seat in [SeatId::One, SeatId::Two] {
                for simulation_seed in SIMULATION_SEEDS {
                    cases.push(LeagueCase {
                        label: match focal {
                            Focal::Search => "development-search-reactive",
                            Focal::Hard70 => "development-hard70-reactive",
                        },
                        arena_seed,
                        simulation_seed,
                        focal_seed: FOCAL_SEED,
                        reference_seed: REFERENCE_SEED,
                        focal,
                        focal_seat,
                        reference: ReferenceProfile::AggressiveReactive,
                    });
                }
            }
        }
    }
    debug_assert_eq!(cases.len(), DEVELOPMENT_CASE_COUNT);
    cases
}
