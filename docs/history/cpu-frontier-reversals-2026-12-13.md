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

## Closed-loop replays with a later turn

At one decision in each match, the experiment evaluates a plant that
uses the second tile of a visible corridor to turn into a refuge. It
keeps the existing movement choice as a fallback and uses the same
65,536-unit allowance. Both plants complete all four fresh-board
rollouts, with at least two marginal soft-block destructions in each.
Each preserves the original terminal and winning-branch scores, binds
a continuation and improves the overall score through demolition.

| Case | Plant | Turn | Stop and refuge | Native outcome |
| --- | ---: | --- | --- | --- |
| Map 17 vs Standard62 | 418 at `(13, 9)` | South then west at 457 | 481 at `(12, 11)` | Search wins at 10771, fingerprint `16872d1df559b8bd` |
| Map 31 vs Hard70 | 868 at `(3, 1)` | West then south at 907 | 931 at `(1, 2)` | Search wins at 4753, fingerprint `111cd7d8b0010cbf` |

Physical steps, admitted Search inputs and publication schedules match
their respective timeouts before the intervention. Search executes the
turns and Stops, survives each tested bomb's detonation and remains alive
through the continuation retirement at ticks 640 and 1090. In both
matches it later collects an upgrade from a tile that was blocked at the
intervention. The replay establishes useful progression. The per-branch
demolition counts come from the model. The probe adds 8,552 units on
map 17 and 9,418 on map 31.

Materialize the archive through the
[96-case side-exit screen](cpu-connectivity-development-2026-12-13.md#reproduction)
and apply the [later-turn delta](fixtures/retained-search-frontier-late-turn.patch).
The delta reproduces nine changes or additions and 2,819 unchanged files.
Use the same offline release build and run
`game::rooms::roster_owner::cpu_challenger::league::frontier_late_turn_tests::selected_frontier_late_turn_probe`
with `--exact --ignored --nocapture --test-threads=1`.
Both native results pass exact shadow, Replay43 and ordinary input checks.
The map-29 side-exit probe also passes in this executable. All 187
experimental Core tests pass in release. Local records are in
`target/cpu-frontier-late-turn/`.

| Evidence | SHA-256 |
| --- | --- |
| Frozen comparison scope | `fbf800aef7836f770c9b1c5ce1bd1bdb97cafafc087ad5c9d7327dbbff1aa218` |
| Server executable | `e534e40071fd6f266688e6f9e221d257d8999f761862d62c32f036b91b952e4e` |
| Native traces | `7761a2ad4adceea337c4d720c69613cd440a4c0854fe9bb30a0bd5cbf87ec780` |
| Assessment | `5249f88bf4f7af7f4f7145704d80230f9eb22a5ebb204738d141cc8e0a8559d6` |
| Source proof | `e91f0ffbd8bb1f7f145e0428f504d7e21932e8fad810dfd4bd8aa20052e9ae08` |
