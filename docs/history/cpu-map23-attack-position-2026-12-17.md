# Map 23 attack-position investigation

## Static board comparison

The [native frontier-lane outcome test](cpu-frontier-lane-outcomes-2026-12-13.md)
reproduced the Map 23 Reactive gain and both Map 41 regressions. The static
comparison used the three public boards at the first changed inputs. All
three had known empty bombs and flames. It counted legal floor connections
using the fixture's hard walls and visible soft blocks.

The probe compared a bomb at the original cell with a hypothetical bomb
after reaching the observed frontier lane. Each bomb stops at hard walls
and clears the first soft block on each ray. The comparison measures
geometric potential after those blocks are removed. Live movement timing,
escape safety and the rival's future position require separate proofs.

| Matchup | Open floor reachable from origin → cleared lane | Soft blocks on the least-blocked route to the current rival tile | Reachable firing origins at the current rival tile |
| --- | ---: | ---: | ---: |
| Map 23 Seat One vs Reactive | 30 → 33 | 3 → 3 | 0 → 0 |
| Map 41 Seat Two vs Hard70 | 42 → 45 | 1 → 1 | 0 → 0 |
| Map 41 Seat Two vs Reactive | 17 → 26 | 3 → 2 | 0 → 0 |

Clearing the lane enlarges the reachable floor in each case. The only
reduction in soft blocks on the path to the rival occurs in the Map 41
case that loses its prior win. The geometry therefore gives no basis to
prefer the Map 23 omission while preserving both Map 41 controls.

## Completed rollout comparison

The paid diagnostic searched the public floor graph from each modeled rival
endpoint for an unobstructed standard-bomb firing line. It compared the
distance to a firing tile from the plant and movement endpoints in the
corresponding non-winning branches. In all three bases, both programs were
disconnected from every such tile in both non-winning branches. The other
two branches were already wins in both programs.

| Matchup | Added work | Total work after comparison |
| --- | ---: | ---: |
| Map 23 Seat One vs Reactive | 4,152 | 53,356 |
| Map 41 Seat Two vs Hard70 | 4,044 | 51,006 |
| Map 41 Seat Two vs Reactive | 4,084 | 52,207 |
| Map 23 Seat One vs Reactive, fourth omission | 4,112 | 47,192 |

Each modeled plant consumed one bomb for 180 updates and left at least
one spare slot. All comparisons fit within the 65,536-unit cap.
The diagnostic uses the current visible terrain for both rollouts.
A policy would need to pair branch hypotheses at a common decision
boundary and account for each branch's actual bomb occupancy, exit
grace and terrain. Both non-winning branches at the fourth Map 23
decision still have unreachable firing positions under the diagnostic.

## Native replay of the omitted bombs

The native Map 23 replay applied the existing lane preference to successive
prefixes of its qualifying decisions. The selection limit was an evaluator
control. Each omission still submitted the original movement through ordinary
admission.

| Qualifying omissions kept | Added execution tick and origin | Outcome | First within two tiles of Reactive |
| ---: | --- | --- | ---: |
| 0 | — | Timeout | 10330 |
| 1 | 2962, `(5,1)` | Timeout | 10333 |
| 2 | 2965, `(5,1)` | Timeout | 10336 |
| 3 | 2968, `(5,1)` | Timeout | — |
| 4 | 4729, `(1,1)` | Search win | 8933 |

The fourth omission matches the full treatment's physical fingerprint
`33d41935d8cc5cb5`. The three- and four-omission arms had identical
physical steps through drain tick 4728. Both submit South there. The
three-omission arm also submits Bomb, with Search at `(1,1)`, the lane
at `(1,3)` and the rival at `(13,10)`.

Search closes to one tile at tick 8953. Reactive
plants in `(10,9)` at 8959 and Search plants in `(9,8)` at 8980.
Reactive later dies in `(9,9)` at 9139 with its own bomb as the sole
same-tick detonation aligned with the death tile. Search's bomb is still
live and scheduled for 9160. What influence that bomb had as an obstacle
or threat remains untested.

## Reproduction

Materialize the archived [frontier-lane native outcomes](cpu-frontier-lane-outcomes-2026-12-13.md#verification-and-reproduction)
source. Apply each fixture separately to a fresh copy using
`git apply --unidiff-zero`. Build the server library tests with Rust 1.99.1
and `cpu-experiments` in release mode. The checks use the ordinary accepted
inputs, exact shadow and Replay43.

| Fixture | Ignored test selector |
| --- | --- |
| [Firing positions](fixtures/retained-search-map23-attack-position.patch) | `selected_frontier_lane_native_outcomes` |
| [Omission prefixes](fixtures/retained-search-map23-omission-prefix.patch) | `selected_map23_frontier_lane_prefix_` |

The firing-position test covers the three initial decisions and the later
Map 23 decision. The prefix tests pin outcomes and fingerprints for one
through four omissions, report first contact and compare the common input
and physical history through the fourth divergence.
