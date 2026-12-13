# Reached-frontier loops on maps 17 and 31

The [combined Search candidate](cpu-map41-rival-stop-2026-12-12.md)
placed one bomb against Standard62 on map 17 and two against Hard70 on
map 31. Both matches used simulation seed 101, Search seed 47 and
opponent seed 31. Both ended in timeout. Native observations, accepted
commands and every physical update identify where Search stopped
advancing.

| Case | Final frontier | Consecutive updates on tile | First observed hazard-free loop |
| --- | --- | ---: | --- |
| Map 17, seat Two vs Standard62 | `(13, 9)` | 10,743, from tick 238 through 10980 | West/east on observations 417–438 |
| Map 31, seat One vs Hard70 | `(3, 1)` | 10,372, from tick 609 through 10980 | East/north on observations 867–888 |

In both windows Search targets the frontier tile it already occupies,
admits the alternating movement and has no visible bombs or flames.
On map 17, soft blocks flank the tile to the north and west, a wall
borders it to the east, and the south neighbor is open. On map 31, a
soft block is east and the north edge is a wall. The west and south
neighbors are open. Search stays on its frontier throughout the rest
of each match, including later moves within the tile and waits.

Search makes 1,421 and 1,551 hazard-free observations respectively on
these tiles. Every one sees nearby soft blocks. Neither produces a new
bomb admission. The native wait classifier reports 476 and 432
non-exempt stationary updates for the two matches. That count measures
zero displacement. The physical occupancy trace also captures the
reversals that move Search without leaving the frontier.

## Reproduction

Materialize the archive through the
[map-29 observer](cpu-map29-protected-2026-12-13.md#reproduction)
and apply the [low-bomb observer delta](fixtures/retained-search-low-bomb-stall-observer.patch).
The delta changes one server test file and leaves 2,821 files intact.
Use the same offline release build and run
`game::rooms::roster_owner::cpu_challenger::league::frontier_map17_native_tests::selected_low_bomb_development_stall_replays`
with `--exact --ignored --nocapture --test-threads=1`.

The map-17 fingerprint is `e02bf7f8a3ea7efe` and the map-31 fingerprint
is `5654de81ed118a95`. Both full reports match their saved combined
development reports outside the diagnostic tail and timing. Exact shadow,
Replay43, ordinary input admission and queue drainage passed. Local
records are in `target/cpu-development-stall-matrix/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `9ec22dd8ada6eef0b88c49fba55ad67f8d82044b277eadf5a066512f5d6a446c` |
| Native traces | `92ed5184d5e3465e6c4e8ef6fe8b80e287f92df75becaf7609bd65aad2442e0f` |
| Assessment | `9ebad9116eaea53bf29cb7cab28ecd3eebabca1610c8094863fb96d0a4faf5b0` |
| Source proof | `8486ae96a0aa0e48a1e94cb8bfe83876f894d6c4e882a6790e0d86cde4f82045` |

## Why Search keeps reversing

A second observer captured the eight consecutive choices in each
hazard-free window. All four movement roots completed at every choice.
The southbound move on map 17 and the westbound move on map 31 tied the
selected move on every early score component. Final approach to the
current frontier center favored reversing in all 16 comparisons.

All 64 straight plant attempts failed in their first `Continue` rollout
with the focal actor moving first. In each failing rollout the only bomb
was the projected focal plant. Search was still in its range-two blast
at offset 180. For the outward routes that position was `(13824, 11968)`
on map 17 and `(1344, 1536)` on map 31. The planner tried no turning plant
in these windows. The ordinary bend generator looks for a turn after
one tile, while these two retreats have a junction farther from the plant.

Apply the [candidate observer delta](fixtures/retained-search-frontier-reversal-candidates.patch)
after the low-bomb observer. It reproduces five changes or additions
and 2,818 unchanged files. Use the same offline release build and run
`game::rooms::roster_owner::cpu_challenger::league::frontier_reversal_tests::selected_frontier_reversal_candidates`
with `--exact --ignored --nocapture --test-threads=1`.
Both full reports match the earlier replays outside timing and the
diagnostic tail, with identical work and normal replay checks. The
original map-29 candidate observer test also passes in this executable.
Local evidence is in `target/cpu-frontier-reversal-candidates/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `59087d836475fc5993683543fa82dbfa99c74402945645cafa579b947cb14879` |
| Candidate traces | `06330a9648413c30babc1d2a82c1c82eaa6e31098c4202704c349945034da295` |
| Assessment | `7970fdaf80e5d99294e1ebd864bc1376d2b6b957ad331128465693c17cacdc27` |
| Source proof | `aeecc658a8c05c5bcd23799dd244179ff0121567e8b272b1f8a87b58df6b494f` |
