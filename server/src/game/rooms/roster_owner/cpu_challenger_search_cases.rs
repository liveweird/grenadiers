use super::super::runner::ChallengerCase;

pub(in super::super) const SMOKE_CASES: [ChallengerCase; 8] = [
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

pub(in super::super) const DEVELOPMENT_CASES: [ChallengerCase; 16] = [
    development("development-11-101", 11, 101),
    development("development-11-211", 11, 211),
    development("development-17-101", 17, 101),
    development("development-17-211", 17, 211),
    development("development-23-101", 23, 101),
    development("development-23-211", 23, 211),
    development("development-29-101", 29, 101),
    development("development-29-211", 29, 211),
    development("development-31-101", 31, 101),
    development("development-31-211", 31, 211),
    development("development-37-101", 37, 101),
    development("development-37-211", 37, 211),
    development("development-41-101", 41, 101),
    development("development-41-211", 41, 211),
    development("development-43-101", 43, 101),
    development("development-43-211", 43, 211),
];

const fn development(label: &'static str, arena_seed: u8, simulation_seed: u8) -> ChallengerCase {
    ChallengerCase {
        label,
        arena_seed,
        simulation_seed,
        cpu_seed: 31,
    }
}
