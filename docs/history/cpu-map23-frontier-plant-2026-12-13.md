# Map-23 frontier plant replay

The [map-23 diagnosis](cpu-map23-stalls-2026-12-13.md) traced a repeated
cycle inside a frontier tile to a retained escape anchored to a distant
rival bomb. This replay tests one productive plant at the same frontier
with the real rival bomb still in the forecast.

## Decision and native result

The experiment runs at execution tick 805 after a successful directional
renewal. Both cases start the decision at position `(1536, 3750)`, with an
open corridor north and destructible blocks east and south. Search spends
29,895 additional units evaluating a northbound plant with an east turn
at the junction two tiles away. All six occupied-board branches complete, bind
the same continuation and credit at least two marginal block removals.
Total decision work is 39,756, within the existing 65,536-unit allowance.

Both games submit and physically place bomb 7 at column 1, row 3 on tick
805. Search turns east at tick 841, reaches column 3, row 1 and begins a
witnessed Stop at tick 901. Both adjacent soft blocks remain at tick 984
and disappear when bomb 7 detonates at tick 985. Search remains alive
through flame retirement at tick 1015. In both original runs, Search
never leaves column 1, row 3 during the same window and places no bomb.

| Opponent | Directional stationary updates in full round | Original fingerprint | Probe fingerprint |
| --- | ---: | --- | --- |
| Standard62 | 912 → 851 | `e4c1d16a93b46fb9` | `2b3e4669f87ef4f4` |
| Hard70 | 859 → 816 | `f4d06c3492751e1b` | `fb3067491c6df39e` |

Each original and treated match ends in a timeout draw. Through tick 804,
physical steps and wait classes match. Publication through the decision,
prior proposals and admitted inputs also match. During the 211-update
window, directional stationary updates fall from 30 to 21, while the
new valid Stop accounts for 115 witnessed stationary updates. The
observed progress is clearing both blocks and leaving the tile. The
result establishes one fixed decision and two opponent trajectories.

## Reproduction

Materialize the archived source from the
[map-23 observer](cpu-map23-stalls-2026-12-13.md#reproduction) and apply
the [frontier plant delta](fixtures/retained-search-map23-frontier-plant-probe.patch).
It reproduces nine changed or added files and leaves 2,808 unchanged.
Build release Core and server tests with Rust 1.99.1 and `cpu-experiments`
under the [offline build convention](cpu-earlier-movement-2026-12-06.md#reproduction).
Run this test with `--exact --ignored --nocapture --test-threads=1`.

```text
game::rooms::roster_owner::cpu_challenger::league::map23_probe_tests::selected_map_23_frontier_plant_probe
```

The native test pins the six branches, observed route, actual block
removal, survival and fingerprints. Both replays pass exact shadow and
Replay43 and use ordinary admitted inputs with drained queues. All 177
Core experimental tests pass, and the original map-23 replay reproduces
both stored trajectories with the probe disabled.

Local evidence is in `target/cpu-map23-recovery/`.

| Evidence | SHA-256 |
| --- | --- |
| Frozen scope | `9832fbed2afdec729b9af08517249a21ad1880c8006ea38a44973d3efbf1e5cc` |
| Server executable | `58e0037d831abeae750adb1ba37e7b6a94f78a3cd7f091db923fea8fd87c7f63` |
| Source proof | `8b1adedc39be829a044658468679c90e8e8199b403674a1690be3a0aaec26d25` |
| Native log | `d40ca9f3e2cd9f159c299f080343c99f58e527c9637438c7496e8ae69bd4e69d` |
| Native assessment | `048b1313287d265e061bfe50579a275c7a67739a906461b9984389eb5edb3db9` |

## The same route through ordinary ranking

The structural and sideways development controls still reproduce the
[24-update cycle](cpu-map23-stalls-2026-12-13.md#repeated-movement-inside-the-frontier-tile)
against Standard62 and Hard70. At execution 805, the normal planner
accepts the older observed-bomb renewal. The ordinary North plant and
the bend at the first adjacent cell fail. The exact test replaces that
root's long straight fallback with one generated North-to-East bend.
It uses the ordinary evaluator and compares the completed candidate
through the rest of the root ranking.

Candidate generation starts at 15,530 charged units and finishes at
15,616. The six branches finish at 42,796. Ordinary ranking selects the
plant and the complete decision uses 65,526 of the 65,536-unit allowance.
The intervention changes the accepted command after observation 804.
Earlier admitted inputs and physical steps through 804 match in both runs.
Both soft blocks disappear at tick 985 and Search is alive at tick 1015.

| Opponent | Directional stationary updates | Refusals | Control → treatment fingerprint |
| --- | ---: | ---: | --- |
| Standard62 | 912 → 851 | 464 → 423 | `e4c1d16a93b46fb9` → `2b3e4669f87ef4f4` |
| Hard70 | 859 → 816 | 433 → 392 | `f4d06c3492751e1b` → `fb3067491c6df39e` |

All four matches run to 10,800 and draw. The treated fingerprints match
the earlier exact forced-route replay. This checks candidate generation
and ordinary selection at the known checkpoint. The broader frontier
rule previously regressed map 17, so a reusable replacement still needs
separate development evidence.

Materialize the archive through the [sideways development screen](cpu-map17-structural-stalls-2026-12-13.md#the-sideways-preference-across-the-development-league)
and apply the [ordinary-root delta](fixtures/retained-search-map23-normal-root.patch).
Seven files change or are added and 2,838 remain intact. Build the release
server library tests with Rust 1.99.1 and `cpu-experiments`. Run
`map23_normal_root_tests::selected_map_23_normal_root_experiment` using
its full selector from `--list` and `--exact --ignored --nocapture --test-threads=1`.
Exact shadow, Replay43 and normal queue drainage pass. The original forced
probe passes, and all 96 sideways development control reports match outside
four elapsed fields. Local evidence is in `target/cpu-map23-normal-root/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `576d7b4d9d778df0d35905696ea05aed3afa77cce35f7e5c1fa3fe0c01bc3546` |
| Source proof | `d7ab2ddbef68c1d720fae247748be705015c72dbba518a82fd1ca91a510b21e7` |
| Native release log | `dce9cba10d91531ef9e6f1cfbfd2a04e33d51c000ac0d60264f375253be8fbdc` |
| Sideways control regression | `76447721a7241026018f8d0cce11e77d14ed3a22e31d2a62d34b1d3f6e2432fe` |
| Native assessment | `14ccbd758c6956c1700e19f68ea79f347f1e30c2ade29200db4ad93e8962af87` |
