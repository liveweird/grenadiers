# Checking urgent fuses on the plant-first policy

The [urgency guard](cpu-future-fuse-urgency-2026-12-14.md)
restored the Map 23 draws and preserved the Map 37 recovery on
the frontier control. These two 96-case arms test that guard
on the [plant-first control](cpu-plant-first-hard70-2026-12-13.md),
first by itself and then with the longer frontier plant.

| Policy | Wins | Draws | Losses | Points out of 96 | Non-exempt stationary rate |
| --- | ---: | ---: | ---: | ---: | ---: |
| Plant-first | 22 | 74 | 0 | 59 | 0.932% |
| Plant-first with urgent fuses | 22 | 74 | 0 | 59 | 0.936% |
| Plant-first with urgent fuses and frontier plants | 20 | 76 | 0 | 58 | 0.956% |

Urgent fuses alone change four trajectories and preserve every
outcome. Adding the frontier plant gives Seat Two its Map 37
Reactive win, but gives up the Standard62 wins in Map 17 Seat
Two and Map 37 Seat One. Both seed labels repeat those changes.

At the first changed Standard62 decisions, the ordinary move
already gains 153 and 75 units of committed progress. For the
gained Reactive win it loses 75 units. Check whether offering
the longer plant only when the ordinary move loses progress
preserves the two Standard62 wins. Keep plant-first as control.

## Reproduction

Apply the [paired plant-first fixture](fixtures/retained-search-plant-first-urgent-fuse.patch)
after the [urgency fixture](cpu-future-fuse-urgency-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`plant_first_urgent_fuse_development --ignored --nocapture --test-threads=12`.
All 16 native shards and 217 core CPU experiment tests pass.
The fixture changes or adds two files and preserves 2,923.
Local evidence is under `target/cpu-plant-first-urgent-fuse/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-core-plant-first-urgent-fuse-preview` | `e676c3bddfa137ba9913a8fa1148b99ac2905d12f991ebe0d148aaf25c66e383` |
| `grenadiers-server-plant-first-urgent-fuse-preview` | `8fa2dbcc79afe10400bcb463f1c6730e6f387341a98928f1af9498d5b5f10a62` |
| `source-proof.json` | `72ffd13fa7c4b2a19f5ac68ee0dbdc75057a98af451055813b8705ec331cff35` |
| `build-probe.jsonl` | `e99bbcc59ef707a5995683fa11e7f19ccd48c26364b304fb192240485e010579` |
| `development-preview.log` | `444118421235c129243c13ae0ea733d16da4793de31767707f2afafbef6f80d1` |
| `development-summary.json` | `0fb0bcad984064cf6b51afc23dfe2ee3dc38c1d4d455b22845e302654b69bed2` |
| `core-preview.log` | `87dfa88f8c607729431f52d521a2e90b8561cceb602c53f9ace048d7a32eb7c0` |

## Requiring an ordinary move that loses progress

The next arm offers the frontier plant only when the ordinary
move loses committed goal progress. In the two Standard62
matchups it defers the first new plant by one three-update
decision cadence. Both still draw. The Map 37 Seat Two Reactive
win keeps fingerprint `84be389c0e7b1cd9`. The score stays at 58
with the same outcome changes and no losses. Controller work
falls from 6.034 to 5.987 billion units as trajectories diverge.
Check progress over several observations before using movement
to trigger an extra plant.

Apply the [retreat frontier fixture](fixtures/retained-search-plant-first-frontier-retreat.patch)
after the paired plant-first fixture above. It changes four
files and preserves 2,923. Run
`selected_retreat_frontier_plant_first_urgency_map_ --ignored --nocapture --test-threads=8`.
All eight native shards and 218 core experiment tests pass.
Local evidence is under `target/cpu-plant-first-frontier-retreat/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-core-plant-first-frontier-retreat-preview` | `3658b7eb58ca45d82966a27c790ff48e1f0e43b308f82fb6cf33c452cec61c81` |
| `grenadiers-server-plant-first-frontier-retreat-preview` | `b3d8a2ba14c2fbc3a1ce4941330fb63f475792cc763390b4e53c482f98949d4e` |
| `source-proof.json` | `36f3823c74371d0aa7b65649b554ee4f1b0c1702fa73f335219f241f70c93a40` |
| `build-probe.jsonl` | `5c7c0cd2a8594a5beea194f7e3462d026462007ccac365fa3613607ccd4758e6` |
| `development-preview.log` | `39610164b219252b0f47fd097aa3821ab8e9d7591fb4755921f890705353da13` |
| `development-summary.json` | `2dc67b50d0c3726edc891af2a92db0ce46d8f793ac4e1d6c7e02f68bee5fecf8` |
| `core-preview.log` | `222b47a5eeee6e95846fc47eef7b9dbecfee0dfbb15ab690a5d032b477d76d26` |
