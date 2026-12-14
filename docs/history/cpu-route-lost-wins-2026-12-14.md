# Tracing two plant-first wins that become route draws

The [56-point route candidate](cpu-corridor-side-exit-2026-12-14.md)
runs fewer losses than the earlier qualified route and still trails
plant-first on score. This comparison follows two plant-first wins
that become draws and one Map 29 route win worth preserving. Both
simulation seed labels reproduce each trajectory.

| Seat Two matchup | Plant-first | Qualified route with the side-exit check |
| --- | --- | --- |
| Map 17 vs. Standard62 | Win `16872d1df559b8bd` | Draw `8bb731189d95583d` |
| Map 29 vs. Hard70 | Win `dd04e460668d3873` | Draw `ded37781d2b5582f` |
| Map 29 vs. Standard62 | Draw `3d06b447470e9f0f` | Win `3f7afe74e9a9cb20` |

## The different endings

On Map 17, both controllers make their first different input at drain
183, replacing West with North in the route arm. The plant-first
replay ends at update 10771. Standard62 dies in `(12, 3)` when its own
range-four bomb at `(13, 3)` detonates. Search is in `(11, 6)`.
At the same update in the route replay, Search is in `(13, 1)` and
Standard62 is in `(11, 9)`. The terminal bomb does not occur in that
replay at that time.

On Map 29 against Hard70 the first changed input drains at 183, from
North to West. In the plant-first replay Hard70 dies at 9361 in
`(8, 3)`, to its own range-three bomb planted at `(7, 3)` at 9181.
Search waits safely in `(4, 5)`. In the route draw at the same update,
Search is in `(7, 6)`, one row and one column from Hard70 in `(8, 5)`.
The outcome difference follows two different confrontations, with
Search in closer contact at this sampled point of the draw.

The two Map 29 reference opponents share the route's first command
change, opening breach and scan work. Against Standard62 the route
uses the opportunity to plant at `(9, 5)` at 8161. Its range-three
blast kills Standard62 in `(10, 5)` at 8341. Both lost plant-first
wins came from the rival's own bomb, and the protected route win came
from Search's bomb. Preserve the active win while investigating why
Search cannot press its closer position against Hard70.

## The Map 29 North–South loop

From executions 9346 through 9358, Search alternates North and South
every three updates while its position toggles between about 6979 and
7133 on the vertical axis of `(7, 6)`. It can reach Hard70 by terrain.
It observes no bombs or flames. Each North selection follows a
completed North rollout. Each South selection follows a North rollout
that the model rejects under its rival-counter hypothesis.

At 9346 the counter branch adds a hypothetical Hard70 bomb at `(8, 5)`.
The 12-update North script stops Search at `[7680, 6518]`, with its
footprint outside the blast. At 9349 the same hypothetical placement
causes the North rollout to stop at `[7680, 6365]`. Its footprint
overlaps the blast in row 5 and the model rejects it at detonation.
The ordinary command at either decision lasts three updates. A shorter
North program can therefore be tested through the same hazard model
before changing the movement that the queue admits.

## Reproduction

Apply the [lost wins fixture](fixtures/retained-search-route-lost-wins.patch)
after the [side-exit fixture](cpu-corridor-side-exit-2026-12-14.md#reproduction).
Build the server library tests with Rust 1.99.1 and `cpu-experiments`.
Run `selected_route_lost_and_protected_wins_native --ignored --nocapture`.
All 12 native replays passed with exact shadow and accepted-input
replay, empty queues and zero rejections. The fixture changes or adds
three files and preserves 2,894 files. Local evidence is under
`target/cpu-route-lost-wins/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-route-lost-wins-pinned` | `b5c7075778358bd2047ebb8da06fa4e6a0c80d26996eeb27c9e6a13c6ae319c0` |
| `source-proof.json` | `dd32cafa146e081c00930e6d719a3adb6ba59c2b1c8a7e60c8a4baa909746ff0` |
| `build-pinned.jsonl` | `37496d91b426138af9ef78dc4d02119bb9f46593eedca5bbbc1571ddecae9ce8` |
| `pinned.stdout` | `f21e4d3ca3983311796a840149f511b32b7d272f5d7714040e1ace777739b37a` |
