# Hard70 passive refuge with current arena mechanics

This opt-in experiment brings the [passive refuge rule](cpu-map11-passive-refuge-2026-12-14.md)
to the current Hard70 planner with respawning lairs. Only Bomb Capacity and Blast
Range can pass the pickup guard on the scoped short pulse. The pulse still needs
its usual hazard, motion, stopped-suffix and mob contact certificates.

The paired Replay43 screen uses one scripted human and three Hard70 bots on
four established 15×13 development maps. All items, ×5 Bomb Capacity weighting,
the storm, one mob per lair, and default spikes are enabled. The experiment is
scoped to one bot seat per run. Both human scripts and all three bot seats give
24 pairs from eight distinct default setups.

The 24 pairs have identical deterministic reports, focal movement inputs,
pickups and mob exposure. Two mobs appear in each round. The scoped arm enters
3,281 eligible planner decisions and reaches the relaxed pulse selector 4,712
times. It considers 140 blocked pickup contacts and finds zero passive pickup
contacts in refuge search. Six ordinary pickups are collected across the focal
trials. The experimental witness records zero successful passive overlaps,
including unused candidates.

Focused geometry tests do certify a passive crossing and verify its concurrent
mob lease. Other cases refuse a speed or controls pickup, a live mob, and an
imminent birth. A visible pickup outside the sweep produces no witness.
This establishes focused feasibility and equivalence in the sampled default
rounds. A native activated crossing and a gameplay benefit with the default
hazards remain open.

## Reproduction

Apply the [current-source fixture](fixtures/cpu-hard70-current-passive-refuge.patch)
to commit `e85e34dbb3689f8f0eb23003d0067fe5d9ceda11`. Build the core and
server library tests with Rust 1.100.1 and `cpu-experiments`. Run
`current_hard70_passive_refuge --ignored --nocapture` in the server tests.
Run `passive` and `cpu::experimental` in the core tests. All three native test
shards, nine focused tests, 171 core experiment tests and release-mode build
without the experiment feature pass. The fixture changes or adds 17 files and
preserves 3,238. Local evidence is under `target/cpu-hard70-current-refuge/`.

| Local evidence | SHA-256 |
| --- | --- |
| `source-proof.json` | `26cf061b7b6f0463638f61b07066449a2616c1c715f9445c3333321181194cce` |
| `grenadiers-core-hard70-current-refuge-final` | `b47eafc8a062fbe4bce2cdcfa4325171a27441d6af48e46dffb866bb156aeb7b` |
| `grenadiers-server-hard70-current-refuge-final` | `e43a0b7afb8c3e9c3976a4c5d6607832978c8df554708c8d03841507bbe92b6c` |
| `build-final.jsonl` | `14073b92a5cb1e9364bb99115bee46b6968475e871f0b1397b241ea2b76ffc64` |
| `build-default.log` | `1e4e914963b25a2ed4c3fa56ae3ce4b3b35c8818e88de6a82cbbf7afce6fe9e5` |
| `native-final.log` | `0602bc578de73648e43657566c2bfc725d97ba00f5de52558dd4dafb46b1e5de` |
| `core-focused-final.log` | `1b23365b9e9d96827b86868f025eaa5cf5c335aa6034d1c1cb5b400413e3876f` |
| `core-experimental-final.log` | `b0f0cf3c622b7d726282945e6b3559587892f27847b05a15ffa310fd09b4d62a` |
