# Repeated bombing without contact on maps 11 and 31

The [development comparison](cpu-plant-first-hard70-2026-12-13.md)
finds several Search draws with higher bomb counts than a Hard70 win
against the same opponent. This audit follows two distinct physical
matchups against Reactive, map 11 with Seat Two and map 31 with Seat One.
Both use simulation seed 101 and controller seeds 47 and 31. Four native
replays reproduce the saved fingerprints and verify ordinary input,
exact shadow and Replay43.

| Match and focal policy | Focal bombs | Distinct placement tiles | Closest actor separation | Focal detonations aligned with the rival |
| --- | ---: | ---: | ---: | ---: |
| Map 11, Search | 94 | 10 | 12 | 0 |
| Map 11, Hard70 | 8 | 7 | 2 | 1 |
| Map 31, Search | 91 | 24 | 10 | 0 |
| Map 31, Hard70 | 19 | 17 | 1 | 1 |

Separation is Manhattan distance between the actors' tiles. Alignment
means the rival's tile is on the bomb's row or column and within its
range. This count measures geometry. The terminal checks also inspect
actual flames, including terrain occlusion.

On map 11, Search places 86 of its 94 bombs in four tiles in column 13.
Hard70's bomb 29 at `(10,1)` is the only detonation at physical tick 6040.
Its new flame reaches Reactive at `(8,1)` and ends the round. On map 31,
Search places 45 of its 91 bombs in four tiles in row 3. Hard70's bomb
43 at `(7,3)` is the only detonation at physical tick 7378, and its flame
eliminates Reactive at `(8,3)`. The preceding tick has no active
flames in either Hard70 win.

## The first late plant wins on its scripted approach

The last two accepted Search plants in each match occur with an
ordinary Pickup objective. At the first plant, the view has zero visible
bombs and flames. The completed same-direction Move ties the selected
Plant on terminal score, winning branches, demolition, upgrades and
three-update progress. Every branch of the chosen Plant scores zero for
wins, demolition and upgrades.

| Map | Execution | Direction | Three-update progress | Plant approach | Move approach |
| --- | ---: | --- | ---: | ---: | ---: |
| 11 | 10924 | North | 153 | −6336 | −6413 |
| 31 | 10840 | East | 153 | −5312 | −5386 |

Both programs complete at rollout offset 222. The scripted Move travels
in its initial direction for 12 updates and the Plant for 60. Their final
approach scores compare those different suffixes. At the
next captured plant, execution 10939 or 10855, the first bomb is live.
Every ordinary Move root rejects. The only completed root in the captured
pass adds a chain bomb.

## Reproduction

Materialize the [map-37 pressure audit fixture](cpu-map37-offense-2026-12-13.md#reproduction)
and apply the [two-case pressure audit delta](fixtures/retained-search-reactive-pressure-audit.patch).
The delta changes one file and preserves 2,850 byte for byte.
Build with Rust 1.99.1 and `cpu-experiments`.

- `reactive_pressure --ignored --nocapture`
- `selected_map37_seat_two_reactive_offense_audit --ignored --nocapture`

For the ranking run, materialize the [map-37 root ranking fixture](cpu-map37-offense-2026-12-13.md#why-east-loses-the-ordinary-comparison)
and apply the [two-case ranking delta](fixtures/retained-search-reactive-pressure-ranking.patch).
It changes two files and preserves 2,851 byte for byte. Run
`pickup_plant_ranking --ignored --nocapture` and the inactive
`selected_map37_frontier_ranking` control. Both replays preserve the
development fingerprints.

Local evidence is in `target/cpu-reactive-pressure-audit/` and
`target/cpu-reactive-pressure-ranking/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-reactive-pressure` | `9eee91de1c3f651d1152e3436be36c0615edd096e4f05cc325d46b2506f37a8e` |
| Pressure source proof | `cbd58e69b198dabf22a94dc9538bc49bef24504e352fa39cc7274d20d2595de7` |
| `reactive-pressure-build.jsonl` | `03aff496d417af854f5c0f5bd3a8e353b3e307dba23627e7dfa5620174d83d56` |
| `reactive-pressure-pair.log` | `7b868bf96bf070a6a4cb5e67f70079fcfca4bc478d8c8170f0682b68247c92c2` |
| `reactive-pressure-control.log` | `6102ca2c6dbe31579ad0b4b69907bceba6a9d22b162fdaf51242a3fabb7caa18` |
| `grenadiers-server-reactive-ranking` | `2db68bbee69626218dc052ffde8cc0350e18302873ec20016703228a86ddf607` |
| Ranking source proof | `e5a8bd5dda3364c91159698a527e81a8048224bfc15abbe59531cda62b73abd8` |
| `reactive-ranking-isolated-build.jsonl` | `f1e740c6cedfcdfd138e649d475bc7721725df36d9a04b2ff20cc6e2c10480d0` |
| `reactive-ranking-pair.log` | `04251eca1a51dd6eaa14fd3292c6e61763a1fd7e021e62c1e05fa0e18d228691` |
| `reactive-ranking-control.log` | `3ba6bbbd915c5791ca112483a034c32dc7f307069041c43f413e222fea65af0d` |
