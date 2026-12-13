# Quiet pickup movement in the Search development league

The [pressure audit](cpu-reactive-pressure-audit-2026-12-13.md)
finds quiet Pickup decisions where a zero-utility plant wins a same-direction
comparison on its scripted final approach. This opt-in arm retains the four
ordinary Move results and considers them after the full ordinary pass and
existing structural extensions.

The preference applies to a fresh, visible-bomb-free and flame-free Pickup
decision with work remaining. The winner must be a straight plant with
zero wins, demolition and upgrades in every modeled branch. A completed
Move in the same direction must tie the first five score fields, including
positive progress over the three-update admission. The rule discounts the
remaining difference between the two scripted approaches. It reuses the
completed Move and adds only bounded comparisons to the existing search.

## Focused results

| Match | Control | Move preference | Bombs | Closest actor separation |
| --- | --- | --- | ---: | ---: |
| Map 11, Seat Two vs Reactive | Timeout draw | Search wins | 94 → 58 | 12 → 4 |
| Map 31, Seat One vs Reactive | Timeout draw | Mutual elimination | 91 → 30 | 10 → 1 |

Search collects seven pickups on map 11 versus four in its control.
On map 31 it collects six versus two. The focused cases use the same
normal admissions and exact replay as the development screen.

## Development screen

The preference selects 126 times and changes 18 of 96 seed-labelled cases,
covering nine distinct physical trajectories. Two physical outcomes change under
both simulation labels. The Reactive draw becomes a Search win on map 11,
Seat Two, and the Standard62 win on that same map and seat becomes a timeout
draw. The move preference and plant-first control both end with 22 wins,
74 draws and 59 points. Authentic Hard70 has 58 points. The paired gain
against Hard70 remains 1.04 percentage points, with the 95% map-clustered
interval from −5.86 to +7.95 points.

Across the screen, non-exempt stationary updates rise from 8,920 over
957,262 controllable updates to 9,064 over 952,416. Two physical cases exceed
the material stall criterion under both seed labels.

| Reactive matchup | Control stationary / controllable | Preference stationary / controllable |
| --- | ---: | ---: |
| Map 11, Seat Two | 40 / 10,800 | 72 / 8,593 |
| Map 23, Seat Two | 67 / 10,800 | 124 / 10,800 |

All 192 control and treatment episodes verify shadow and Replay43. The
96 inactive records match the saved plant-first cases outside four elapsed
fields. The development result leaves the plant-first policy as the control.

## Reproduction

Materialize the [pressure ranking fixture](cpu-reactive-pressure-audit-2026-12-13.md#reproduction)
and apply the [pickup move delta](fixtures/retained-search-pickup-move.patch).
It changes or adds eight files and preserves 2,847 byte for byte. Build with
Rust 1.99.1 and `cpu-experiments`.

- `selected_pickup_move_map --ignored --nocapture`
- `selected_pickup_move_development_map_ --ignored --nocapture --test-threads=8`
- `selected_ordinary_root_assessment_map_ --ignored --nocapture --test-threads=8`

Local evidence is in `target/cpu-pickup-move-development/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-pickup-move-matrix` | `f5163c5a203648f70c21486299a16f1bc0063390e5479995329b47e831e5e2f8` |
| `source-proof.json` | `3c1f287158e2458533c464397d4753670d5b0e1b0d7837ce6b49ede8694db505` |
| `pickup-move-matrix-build.jsonl` | `a33a7b452f5bb2ecffbabef88f527e5ecf6085655906033a007c4cac088a7ef3` |
| `pickup-move-focused-final.log` | `fdb243879bc22f9d5d3a34d0dfce6e25a1d88c5a70ede4792701de728ab2badc` |
| `pickup-move-matrix.log` | `c5ffc1cead2a66b2b26d7f60fa8a9b58df38aea55c098147f4eb0b530aa504d1` |
| `pickup-move-inactive96.log` | `db7d7ffa7e8eb63e91198bf5c3e7eb2f939d307df0de2c1a728ccca8345c8890` |
| `pickup-move-matrix-summary.json` | `54fa25855516cd92ed3d25c260bbff7aa6279d8417004b8d55abfe89b7f02081` |
| `analyze.py` | `28673d3d31216bd05971b917ee31c5afede9ca14c4bcc2110795f677751daf03` |
