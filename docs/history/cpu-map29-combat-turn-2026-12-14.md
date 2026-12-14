# Modeling the turns out of the Map 29 corridor

The [short-command trial](cpu-map29-short-combat-2026-12-14.md)
changed Search's movement against Hard70 and left it in the same
corridor. This read-only probe checks both side turns at each end
of that corridor at execution 9349. Search starts in `(7, 6)`
at sub-tile position `[7680, 6979]`. The north junction is
`(7, 5)`, the south junction is `(7, 7)`, and no bomb or
flame is visible.

| Route | Modeled turn offsets | Forecast outcome |
| --- | --- | --- |
| North then West | 24, 27 | Both variants complete. Continue blocks both before Search clears the original tile. |
| North then East | 24, 27 | Counter rejects both variants in the first checked movement order. |
| South then West | 12, 15 | Both variants complete and clear the original tile in all four branches. |
| South then East | 12, 15 | Both variants complete and clear the original tile in all four branches. |

Both southern exits move away from the rival during the first
three updates. South then East at offset 12 retains the same
terminal score and modeled wins as South then West and scores
better on the final approach. All four of its branches end at
`[10665, 7680]`. The two modeled Counter wins come from the
rival's hypothetical bomb. The projection shows an exit and
does not establish an offensive win in the real match.

The isolated probe pays 57,753 work units to evaluate all eight
candidates. Ordinary controller work at this decision is
35,568. Both seed labels preserve the timeout draw at 10,800
updates, fingerprint `ded37781d2b5582f`, and the ordinary
inputs, physical states, commands and controller work. The
next native trial checks whether Search can revalidate the
South–East turn on each observation under the shared work cap.

## Reproduction

Apply the [combat-turn fixture](fixtures/retained-search-map29-combat-turn.patch)
after the [short-command fixture](cpu-map29-short-combat-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_map29_combat_turn_native_probe --ignored --nocapture`.
The pinned selector passes all four native runs, and all 213 core
CPU experiment tests pass. The fixture changes or adds eight files
and preserves 2,894. Local evidence is under
`target/cpu-map29-combat-turn/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-core-map29-combat-turn-pinned` | `85d65067b0cc5e8c407366262c52d34b5b1753dbad2ac8e51c3441920b44c3df` |
| `grenadiers-server-map29-combat-turn-pinned` | `0bb5af6eab6f815e795aaf433d4bd53eea43b91426e2b6157fe38c69e14b5faa` |
| `source-proof.json` | `3a45a5e8d8b425004fb110d2851c7a103313a0f1e4b3f9f00d982540a706a79b` |
| `build-pinned.jsonl` | `eb1736fb4206422d4aaa93d1d2a0ccce97e5cc06d2db67775485d641f15a364a` |
| `pinned.stdout` | `02c8cc79e11a739b8dfbc5b4fd44dbaf56bf9e697f8240c689f5f47686acac30` |
| `core-pinned.stdout` | `d86a9aac86d3c90790ed76f7f40e6eebe90a460957a8ec55079ab39ad99aeaac` |
