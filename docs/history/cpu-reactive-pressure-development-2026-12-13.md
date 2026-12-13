# Contact in six Reactive development matchups

The [development comparison](cpu-plant-first-hard70-2026-12-13.md) contains six
distinct Reactive matchups drawn by plant-first Search and won by Hard70.
This native audit compares the same seats and simulation seed 101 in all six.
An earlier [pressure audit](cpu-reactive-pressure-audit-2026-12-13.md) used the
same measurement on maps 11 and 31.

| Map and seat | Search / Hard70 bombs | Search / Hard70 minimum separation | Search / Hard70 aligned detonations | Terminal bomb owner in Hard70 win |
| --- | ---: | ---: | ---: | --- |
| 11 Two | 94 / 8 | 12 / 2 | 0 / 1 | Hard70 |
| 17 One | 97 / 21 | 17 / 2 | 0 / 1 | Hard70 |
| 31 One | 91 / 19 | 10 / 1 | 0 / 1 | Hard70 |
| 37 One | 11 / 13 | 9 / 1 | 0 / 0 | Reactive |
| 37 Two | 8 / 20 | 15 / 3 | 0 / 1 | Hard70 |
| 43 One | 9 / 12 | 12 / 1 | 0 / 0 | Reactive |

Separation is Manhattan distance in tiles. Alignment counts a rival on the
detonating bomb's row or column within nominal range. All six Hard70 matches
include time within three tiles, from 69 updates on map 17 to 556 on map 11.
Search places 95 of its 97 map 17 bombs in four tiles and never comes closer
than 17 tiles. Both seats on map 37 and Seat One on map 43 miss contact with
far fewer placements.

Every Hard70 win has one terminal detonation, no active flames on the preceding
update, and the newly lit flame covers Reactive's elimination tile. Hard70
detonates bomb 32 at `(13,5)` on physical update 7297 on map 17 and bomb 31
at `(5,1)` on update 9781 as Seat Two on map 37. Reactive dies to its own
bomb 25 at `(13,4)` on update 4516 against Seat One on map 37 and its own
bomb 24 at `(7,8)` on update 5365 on map 43. The records establish bomb
ownership and contact, with no inference about how Hard70 caused rival choices.

## Verification and reproduction

Apply the [selector delta](fixtures/retained-search-reactive-pressure-development.patch)
after the [pressure audit fixture](cpu-reactive-pressure-audit-2026-12-13.md#reproduction).
It changes one test file and preserves 2,850 files byte for byte. Build with
Rust 1.99.1 and `cpu-experiments`. Run `reactive_pressure --ignored --nocapture`
for all six pairs. The three release tests pass. All 12 reports preserve the
archived outcomes, work, admissions, physical fingerprints, shadow and Replay43.
The comparison excludes the case label, four elapsed fields and the additional
Search decision diagnostic capture.

Local evidence is in `target/cpu-reactive-pressure-development/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-pressure-development` | `56bbc04f90daea55b2077eebb58bb2f5dee2806cfa4aca28c75edfafdb199baf` |
| `source-proof.json` | `dcc569544faf900ffe25a1df1d2e540ddeaefd1a3919559765bb50a42ded9aaf` |
| `build.jsonl` | `7d223b855a053a55c5aa33cfc8b93fc17083b963b0bb5335a585442d21a4d227` |
| `all-six.stdout` | `edfca7b88ff585c6c8e6ac1d415c4f67c35759849874a28fd4f75b2e4698fd7e` |
| `summary.json` | `383fcbf25ed61730eea7f04e459ef73d37fcb9337950181a37ac598fd651249c` |
