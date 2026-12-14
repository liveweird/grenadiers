# Testing a shorter move in the Map 29 combat loop

In the [Map 29 lost-win audit](cpu-route-lost-wins-2026-12-14.md),
Search alternates North and South in `(7, 6)` against Hard70. At
execution 9349 a 12-update North forecast fails when the modeled rival
plants at `(8, 5)`. The real movement command lasts only three
updates. This trial checks a North move that lasts exactly those three
updates and then stops in the forecast.

The shorter North move completes all ordinary forecast branches.
It preserves the original South move's terminal score and modeled
win count. Its committed progress is +154 units, compared with
−154 for South. Search pays 3,615 additional model work units to
evaluate the replacement at this decision.

The first changed input drains at 9348 and executes at 9349. Search
moves North, reaches the center of the corridor and starts issuing
East and West commands. It remains in `(7, 6)` throughout the next
60 updates. The sampled window records seven reversals instead of ten.
Both matches draw with 134 non-exempt stationary updates, and work
rises from 79.8 million to 81.5 million controller units. The two seed
labels reproduce each result.

| Policy | Running updates | Result | Replay fingerprint |
| --- | ---: | --- | --- |
| Qualified route | 10,800 | Draw | `ded37781d2b5582f` |
| Short North move at 9349 | 10,800 | Draw | `777db98731e8135f` |

A short safe move gets away from the original North–South loop and
leaves Search in the same corridor. The next probe tests modeled turns
through the neighboring junctions and checks whether any can clear the
tile under the ordinary rival hypotheses.

## Reproduction

Apply the [short-move fixture](fixtures/retained-search-map29-short-combat.patch)
after the [lost-win audit fixture](cpu-route-lost-wins-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_map29_short_combat_move_native --ignored --nocapture`.
The selector checks both control fingerprints, both first changed
inputs and both exact accepted-input replays. It pins the trial
fingerprint and exact work charge for seed 101. Seed 211 reproduces
them in the recorded run. All 212 core CPU experiment tests passed.
Local evidence is under `target/cpu-map29-short-combat/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-core-map29-short-combat-pinned` | `7b2d307559af11faebd3c5f67f8040993ab03c9639fa4b91cfc86af9a691e862` |
| `grenadiers-server-map29-short-combat-pinned` | `9c2858e3a56d61a176b251241743a840f0d28d137fa89b65ea1365aea9dab92a` |
| `source-proof.json` | `a82677cd88da049439a046ea819467c6571b4087ac92b39dd7b0056125136dc5` |
| `build-pinned.jsonl` | `31c045ac7f281d55b36f1c8f043c95fbee5b6ab5eba98a7275841a56854ac7e9` |
| `pinned.stdout` | `0a80aaf7679c3890672714470ad53cd29594ab0e9460064e650e3b01f023d02a` |
| `core-pinned.stdout` | `a0bf6ae35f223f9534430551e24f52b4cd795f9c1a99793ec73c0a1a3ff3ae3c` |
