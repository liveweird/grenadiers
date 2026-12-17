# Map 23 escape options after the fourth decision

## Paired escape probe

The probe starts after the same three committed updates in each arm.
It preserves the projected bombs and actor grace from each arm and
pairs the Continue and Counter rival hypotheses in both movement
orders. It runs each of the four directions for 12 more updates and
checks the safety of holding the resulting position through the projected
flames separately.

At Map 23 update 4729, the two arms produce identical immediate movement
and survival in all four branch pairs. South enters `(1,2)` after five
more updates in each arm. The plant arm clears the bomb's footprint
after 12 updates. The other directions stay in the original tile.
All four endpoints can wait through the forecast in the omission arm.
Each plant-arm endpoint needs further movement before the bomb goes off.

| First compared basis | Original decision work | Decision and complete probe work | Fits 65,536 |
| --- | ---: | ---: | --- |
| Map 23 vs Reactive, first choice | 49,204 | 66,688 | No |
| Map 23 vs Reactive, fourth choice | 43,080 | 58,072 | Yes |
| Map 41 vs Hard70, first changed choice | 46,962 | 64,336 | Yes |
| Map 41 vs Reactive, first changed choice | 48,123 | 66,447 | No |

The Map 41 Hard70 case shows the same waiting advantage in every
branch. The earlier substitution turns that case's draw into a loss,
so the waiting advantage does not identify a safe substitution.
The Map 41 Reactive and first Map 23 comparisons give the same result
in the evaluator and exceed the decision budget. The diagnostic
preserves the original decisions and replay.

## What the controllers actually did

The [omission prefix replay](cpu-map23-attack-position-2026-12-17.md#native-replay-of-the-omitted-bombs)
isolates the fourth frontier decision at execution tick 4729. Search
submits South in both arms. The plant arm also submits Bomb
at `(1,1)`. The native position trace uses the same accepted input
history before that decision.

| Physical update | Plant arm, Search tile | Omission arm, Search tile |
| ---: | --- | --- |
| 4743 | `(1,2)` | `(1,2)` |
| 4756 | Enters the chosen lane at `(1,3)` | Enters the chosen lane at `(1,3)` |
| 4804 | `(1,5)` | `(1,5)` |
| 4849 | `(1,5)` | `(3,5)` |
| 4909 | `(1,5)` | `(3,5)` |

Search first differs in fixed-point position at update 4804, 75 updates
after the command. At drain tick 4803 the plant arm submits Stop and
the omission arm submits South. The omission arm first moves east at
4807. The plant arm first moves east at 4944, 137 updates later.
Reactive's position is identical throughout the 241-update sample.

Both commands at the split come from retained bomb escapes. In the
plant arm the bot planted again in `(1,2)` at 4744. Its escape
reaches a planned Stop at 4804 and retires at 4939 after the chain blast.
In the omission arm the bot placed its next bomb in `(1,4)` at 4786.
That escape continues to an East turn at 4807 and reaches `(3,5)`.
The original corner decision changes later bomb placements and the
escape the bot follows.

## What the late Search bomb contributed

The winning replay originally placed a Search bomb at `(9,8)` on update
8980. The trial removed only that accepted bomb request and preserved
the movement. Search replanted in the same tile at 8983. Reactive
died to its own bomb at 9139 in both arms.

A second arm omitted the two Search bomb requests at `(9,8)` through
the original detonation at 9139. The controllers continued to respond
through ordinary inputs. Search planted instead in `(9,7)` at 9007.
Reactive survived its own blast and died in `(9,8)` to Search's later
blast at 9187. The intervention also withdraws the proposed bomb's
continuation, so it leaves the effect of blocking the tile by itself open.

## Reproduction

Start from separate copies of the
[frontier-lane native outcomes source](cpu-frontier-lane-outcomes-2026-12-13.md#verification-and-reproduction).
Apply the named deltas with `git apply --unidiff-zero`. Build the server
library tests with Rust 1.99.1 and `cpu-experiments`. The selectors
are opt-in and use ordinary admissions, exact shadow and Replay43.
The terminal intervention used the debug test profile. The other
two used release.

| Trace | Deltas in order | Ignored test selector |
| --- | --- | --- |
| Paired options | [Next escape](fixtures/retained-search-map23-next-escape.patch) | `selected_frontier_lane_native_outcomes` |
| Native exit | [Omission prefixes](fixtures/retained-search-map23-omission-prefix.patch), [native exit](fixtures/retained-search-map23-native-exit.patch) | `selected_map23_frontier_lane_prefix_boundary` |
| Terminal interventions | [Terminal intervention](fixtures/retained-search-map23-terminal-intervention.patch) | `selected_map23_terminal_search_bomb_` |

| Local run under `target/challenger-map23-*` | SHA-256 |
| --- | --- |
| `next-escape/final-diagnostic.stdout` | `82511f2c27b4f0941235aa99c57a37e89d22169247fddff8f3984ed114df4149` |
| `native-exit/native-exit.log` | `1dfcceaadb407503f3260c88991fb0c6fda82a335f7d1aff9b051b38703bd0e8` |
| `terminal-intervention/final.log` | `4f6be277be94aa6c072261ecf8ef5da802ed3b4acf8a56d427fb2ef5694fbb33` |
