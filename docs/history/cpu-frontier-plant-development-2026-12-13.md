# Frontier planting across the development league

The [map-23 replay](cpu-map23-frontier-plant-2026-12-13.md) cleared two
blocks with one alternative plant. This trial enables the same evaluated
plant family at any eligible frontier in the existing 96 Search matches.
It requires an accepted directional renewal anchored to one visible rival
bomb, two neighboring soft blocks, one wall and one open corridor whose
first turn is two or three cells away. It tries at most four bends in the
original work allowance and requires useful demolition and survival in
all six occupied-board branches.

## Results

| Metric | Displacement and rival-stop guards | With frontier planting |
| --- | ---: | ---: |
| Score out of 96 | 55 | 53 |
| Wins / draws / losses | 16 / 78 / 2 | 14 / 78 / 4 |
| Directional stationary updates | 23,682 / 991,920 (2.39%) | 18,522 / 987,630 (1.88%) |
| Physical bombs | 1,668 | 2,794 |
| Pickups | 172 | 222 |

Against both authentic opponents on map 23, Search in seat One still
draws. Directional stationary updates fall from 912 to 159 against
Standard62 and from 859 to 146 against Hard70. Both simulation seed
labels reproduce each change. The protected map-29 Reactive win and its
physical fingerprint also reproduce exactly.

The score and survival regressions occur on map 17 against Hard70.
Seat One changes from a timeout to a loss, while seat Two changes from a
win to a timeout. Both seed labels repeat these two trajectories. Against
Reactive, map-17 stationary counts rise from 20 to 117 in seat One and
from 66 to 131 in seat Two, over 10,800 updates each. Overall, 24 labels
change fingerprint, representing 12 distinct before-and-after pairs.
The broader rule fails the frozen acceptance checks. Its gain over the
retained v1.3.55 score is 1.04 percentage points, with an exploratory
map-clustered interval of −5.21 to +7.29 points.

The extension selects 28 modeled plants over 96 episodes and charges
6,912,754 units, of which 1,733,724 units are guard work. Whole-match
Search work falls as the trajectories change. These counters describe
logical work and decisions. They do not measure resource parity, and the
reported exhaustion counters omit some unsuccessful eligibility exits.

## Reproduction

Materialize the archived source from the
[one-decision replay](cpu-map23-frontier-plant-2026-12-13.md#reproduction)
and apply the [development delta](fixtures/retained-search-frontier-plant-development.patch).
It reproduces ten changed or added files and leaves 2,811 unchanged.
Use Rust 1.99.1 and build release Core and server tests with
`cpu-experiments` under the
[offline build convention](cpu-earlier-movement-2026-12-06.md#reproduction).
Run the eight ignored tests ending in
`frontier_plant_development_tests::selected_frontier_plant_development_map_<map>`
for maps 11, 17, 23, 29, 31, 37, 41 and 43, with
`--exact --ignored --nocapture --test-threads=1` and the full names from `--list`.

Each partition returns 12 paired cases and a separate numeric extension
summary. All 96 reach a natural result with exact shadow and Replay43,
ordinary action admission and drained queues. The frozen manifest, 180
Core experimental tests and both fixed map-23 replays pass.

Local evidence is in `target/cpu-frontier-plant-development/`.

| Evidence | SHA-256 |
| --- | --- |
| Frozen scope | `1cb34be7d3dda7ca432acbe186a884d4170bfaa54b340f75d2167251ef75e41b` |
| Server executable | `8cbadd0293b6aa0127ba3922addb71efb006fb44372219028ee88f4a3aeb2768` |
| Source proof | `66f336eeb550235c98def0e342854de6510b9712015c19d47a977df824c1f7f2` |
| Fixed map-23 replay | `97b8c34ee561b8bfa05d4f3bddd2325b5cebf50e1241818c05eb26eefb80ca11` |
| Development assessment | `0ebfcb68a148a0e8214021615be2b5ee954327295d7e89744373d35b28d103a1` |
