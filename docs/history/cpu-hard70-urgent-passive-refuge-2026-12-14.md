# Hard70 passive pickups on a threatened refuge path

The [broad passive refuge trial](cpu-hard70-passive-refuge-development-2026-12-14.md)
reduced losses and changed quiet pickup movement. The narrowed rule uses
the existing nominal danger check on the actor's current footprint. If
refuge search finds a path from that threat, it passes the first passive
pickup cell on the selected path to the short-pulse checker. The checker
can allow Bomb Capacity or Blast Range at that cell. The scope clears
each decision and each target search. Quiet movement, failed search,
active bomb origins and other pickup cells keep their existing checks.

| Hard70 arm | Wins | Draws | Losses | Points / 96 | Planner work |
| --- | ---: | ---: | ---: | ---: | ---: |
| Ordinary | 30 | 56 | 10 | 58 | 452,033,348 |
| Broad passive refuge | 28 | 64 | 4 | 60 | 468,522,522 |
| Selected-path refuge | 30 | 60 | 6 | 60 | 448,962,248 |

Only four cases change from ordinary Hard70. Map 11 Seat One against
Hard70 and Standard62 moves West, collects Bomb Capacity, clears the
blast footprint and converts both losses to draws under both seed
labels. The cutoff and full trials retain the previously pinned Map 11
fingerprints. The other 92 cases retain their physical fingerprints. That restores
the lost Map 43 win and leaves the broad arm's incidental Map 37 draw
and quicker Map 11 win outside this change.

The selected-path arm grants 160 short-pulse checks, compared with 14,870
in the broad arm. Neither changes the work cap. The paired map interval
against ordinary Hard70 is −2.84 to +7.01 percentage points and crosses
zero. This is a focused escape fix in a retained development experiment.
The native default-mechanics screen still has no activated passive crossing.

## Reproduction

Apply the [selected-path fixture](fixtures/retained-search-hard70-urgent-passive.patch)
after the [broad development fixture](cpu-hard70-passive-refuge-development-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and `cpu-experiments`.
Run `selected_hard70_urgent_passive_ --ignored --nocapture` for the six
Map 11, six quiet-control and 96 development replays. Run `passive` and
`cpu::experimental` in the core tests. All 108 native replays, nine
focused core tests and 214 core experiment tests pass. The release-mode
core check without the experiment feature passes with unused-code warnings
in the historical snapshot. The fixture changes or adds 14 files and
preserves 2,916. Local evidence is under `target/cpu-hard70-urgent-passive/`.

| Local evidence | SHA-256 |
| --- | --- |
| `source-proof.json` | `faf23d0c1c4417cad0a53c4e2ff9266f38a5b421b285c403195db6d3027950b7` |
| `grenadiers-core-hard70-urgent-passive-final` | `3b1cb8f1ce0cd18820fda27d1c405359bf1933703d9fe33df80453454cd001b2` |
| `grenadiers-server-hard70-urgent-passive-final` | `c53075209109d77595d8aa81649fbd29bdcacfe2efe610b92f6561759eca06d5` |
| `native-final.log` | `fec2ed4bb5f1d495f3883ddc879a354676cca992fecbf01681f91e4e8f580aa4` |
| `development-final.json` | `4d1daf77cc8f06781f9bc670e465afec3d5bf7afbc6b09ff60a5c34a2077205d` |
| `core-focused-final.log` | `5dcda34b25d125268d632a6eed0c2324b2c68d03764943b6dd9e9c05e26645f5` |
| `core-experimental-final.log` | `65f3d6a448a7230bb5837e735343e2e630f993bbb8c8c3fc8a70bba17d0bb69a` |
| `build-final.jsonl` | `4ee9322deaf2f2eca9aa7a9a417ea6b78dd4e7a4e5665ca5a3a3cbd587609e9d` |
| `build-default-final.log` | `2f160274007e28e41f7d06f85b069f80e4bfc3354b60af52736e0681b691fc5a` |
