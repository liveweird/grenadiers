# Letting Hard70 retreat through passive pickups

The [Map 11 pulse audit](cpu-map11-hard70-pulse-audit-2026-12-14.md)
found a valid West pulse whose refuge was excluded by a Bomb
Capacity pickup. This opt-in UtilityV70 trial allows Bomb
Capacity and Blast Range in refuge steering and short
stationary-assumption pulses on boards without lairs. The
normal hazard, motion, stopped-suffix and admission checks
remain in use. The worker replans after a pickup changes the
observed scene.

| Opponent | First West execution | Capacity collected | Full blast-lane clearance | Trial fingerprint |
| --- | ---: | ---: | ---: | --- |
| Hard70 | 6913 | 6949 | 6961 | `97f4eb4123afef81` |
| Standard62 | 5917 | 5953 | 5965 | `04fe9f463680b3ac` |

The cutoff trial matches every prior native input, then
chooses `(4, 1)` as its refuge. Hard70 survives both original
detonations in each matchup. Both control losses become
timeout draws. Enabling the trial from the start gives the
same two physical fingerprints as the cutoff runs.

This establishes a recovery on two native matchups. The next
screen compares the rule across the full Hard70 development
set and checks for new regressions.

## Reproduction

Apply the [passive refuge fixture](fixtures/retained-search-map11-passive-refuge.patch)
after the [pulse audit fixture](cpu-map11-hard70-pulse-audit-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_map11_passive_pickup_refuge_trial --ignored --nocapture`.
All six native replays, 213 core experiment tests and two
pickup pulse tests pass. The fixture changes or adds 13 files
and preserves 2,912. Local evidence is under
`target/cpu-map11-passive-refuge/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-core-map11-passive-refuge-pinned` | `215e26f137499ed4b77b854cdcffb24a0bf03a364f5e1901130d565e365ff4e1` |
| `grenadiers-server-map11-passive-refuge-pinned` | `d2b473e08c409033674de4113333e62b4fdd9825619b51d2a48669f2cbb7aa0f` |
| `source-proof.json` | `05620f65b56a887338b289801ecc57628fd273315f0bffdf11a9ee261920e7c6` |
| `build-pinned.jsonl` | `7087b85dbf55ff018c0de45244ca963644a685fd21ba97e7c2f2d8ba7bb17e34` |
| `core-pinned.log` | `a70b341e77f485db99266f38150a3028f95fbc1408cce375bca78643c8097f3d` |
| `pulse-core-pinned.log` | `343af9d32e8ea2af645f789e1c3045f19f3db2b17b72803be0711f755610af98` |
| `native-pinned.log` | `da5eb17880138af5acd0132d6529201c11f0a014b0f0aa2101892172a3938843` |
