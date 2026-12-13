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

## The reusable fallback fails the stall gate

The next variant tries at most one generated later turn in the ordinary
plant search after an accepted older rival-bomb renewal. It requires a
reached frontier, one visible supported rival bomb, two adjacent soft
blocks, a wall and one corridor to a later junction. Straight and
immediate-bend plants keep priority. The alternative needs six complete
branches with useful demolition and a bound continuation. Ordinary
ranking selects among completed roots within the same allowance.

The seven-case screen passes. Map 23 seat One clears the cycle against
both authentic opponents. Stationary updates fall from 912 to 159
against Standard62 and from 859 to 146 against Hard70. Both still draw.
The four map-17 Hard70/Reactive comparisons preserve their fingerprints,
and the map-17 seat-Two Standard62 win stays at `16872d1df559b8bd`.

Across all 96 development cases the rule selects eight times. The summary
records 24 eligible attempts and 16 work-exhaustion events that prevented
later roots from being explored.
Six case reports change physical fingerprint. Map 23 seat Two against Standard62
remains a timeout draw, but stationary updates increase from 110 to 178
(61.8%) under both seed labels. This exceeds the frozen 20% material
regression limit. Keep this variant in the history of rejected experiments.

With the variant disabled, all 12 map-23 control reports match the saved
partition outside four elapsed-time fields. In the regressing match the
candidate counters report zero eligible roots and zero attempts. The geometry scan can still
consume the shared allowance before those counters increment. Total focal
logical work changes from 48,847,602 to 61,173,417 across the full match.
The first recorded downstream reference-route change is at physical tick 4554,
from a plant-scene invalidation to a wait. The episode totals include work
after the trajectories diverge.

### Reproduction

Apply the [reusable fallback delta](fixtures/retained-search-ordinary-root-development.patch)
after the ordinary-root checkpoint fixture. It changes or adds eight
files and leaves 2,839 intact. Build the release server library tests with
Rust 1.99.1 and `cpu-experiments`. Resolve full names with `--list` and run
the following ignored tests with `--exact --ignored --nocapture`.

- `ordinary_root_development_tests::selected_ordinary_root_development_seven_cases`
- `lateral_recovery_development_tests::selected_ordinary_root_assessment_map_<map>`

The full screen covers maps 11, 17, 23, 29, 31, 37, 41 and 43. Use the existing
`selected_lateral_recovery_development_map_23` test for the inactive control.
Exact shadow, Replay43, ordinary input and queue drainage pass. Release and
debug seven-case markers agree. Local evidence is in `target/cpu-ordinary-root-development/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `276f97cbacff60f9588581d4daeb02b0c30e44b8ece849e6d6f6480faa0a6587` |
| Source proof | `89f9c198b6611e01c2c6e57e94f17c5eacc7402ca67cad96513a41f38adf6e3e` |
| Release seven-case log | `6a190f6e4d88cdc186a8da5119af5ee0eb49a6c4fc21d6b5db99b248fb7a6597` |
| Development assessment | `b5e38c731c67ff24aa1dc30719c7bcf85037c562f9bc62da66686d11fe460fe5` |
| Map-23 divergence audit | `2211d1f7633846eb2e60822e5af4ddf11819f2b128d4476be3af6702642db97a` |

## A geometry charge suppresses an ordinary plant

The paired audit follows map 23, seat Two against Standard62, using
simulation seed 101 and controller seeds 47 and 31. It compares the
sideways development control and the rejected reusable fallback with
identical focal recipient observations, accepted history and admitted
focal input through the first different decision.

At observed tick 4551, the control chooses the ordinary East plant.
The variant enters the geometry check on the North root. With a cold
per-decision cache, it spends 56 units, moving the shared counter from
16,126 to 16,182 and leaving 49,354. The check returns `notGeometry`
and evaluates no new candidate. The existing retained North decision
wins instead and the variant supplies no bomb input.

The first different admitted movement is East versus North. At
execution 4552, the control reaches `(9770,7680)` and places bomb 36
at column 9, row 7. The variant reaches `(9728,7620)` with no bomb.
At the next observation, tick 4554, the actors, bombs and accepted
history already differ. The later reference-route change follows
that divergence. The geometry charge succeeds. The audit establishes
an ordinary decision change within one planning allowance.

Across the match, 33 cache misses charge 2,355 units. The other 56
checks reuse a cached negative result. No geometry charge fails and
no candidate branch runs. The first charge, 86 units at execution
880, leaves the admitted inputs unchanged there. Both native reports
match the previously saved control and variant outside four elapsed
fields and the added decision diagnostics. Both have exact shadow
and Replay43.

Materialize the [reusable fallback fixture](#reproduction-1) and apply
the [geometry audit delta](fixtures/retained-search-ordinary-root-cost-audit.patch).
It changes or adds seven files and preserves 2,842 byte for byte.
Build the release server library tests with Rust 1.99.1 and
`cpu-experiments`. Resolve `selected_ordinary_root_cost_audit_map_23_two_standard_62`
with `--list`, then run it with `--exact --ignored --nocapture`.
Evidence is recorded in `target/cpu-ordinary-root-cost-audit/`.

| Evidence | SHA-256 |
| --- | --- |
| Release server executable | `e2817bf9d900eaa85c1af3454e1a5eab7c394b168a5a7a02a736b7e37eb2bdd4` |
| Source proof | `eb1ca144825e63c6a31c7a1e963d70e9ced45ef97b95d3d44b8ef2a04f168430` |
| Cargo build | `89dd74ca61969b6c06623ec37c8f8844d63bf028a8f31d8d0b2995beba772e1a` |
| Native audit log | `71a2959a1a2c8d90f04aaefcc5b9ecbbeca398188b682b432615ed5e8028eddf` |
| First divergence summary | `7c3b29f894b3a0749668bad3c915fde5ad528ddf3a50ec08a4ff008301585137` |
| Saved report comparison | `e423dedb16916e4cc549a4e5582940a5410b3c4149d330911c0b11b7672d24a9` |

## Evaluate ordinary plants before optional work

Complete the four ordinary plant roots with their original straight,
immediate-bend and long-straight paths. The optional scan runs only in the
accepted foreign-bomb renewal scope, after all four ordinary plants
finish without a completion or an exhaustion. It may add one structurally
eligible bent plant using the same allowance and existing ranking. It
charges the geometry check and the candidate's branch work. The remaining
movement roots use the work left in that allowance. The surrounding
renewal path requires a selected bomb command to supersede the retained
movement.

In the focused seat-Two Standard62 pair, the East plant at execution
4552 and the full physical fingerprint `f939210d11f8cf0d` match the control.
All 6,744 admitted `HumanAction` records from the two seats match in order
and at the same ticks. Focal observations, accepted history, selected
commands and physical steps also match, with 110 stationary updates.
The seven-case screen preserves all five protected map-17 trajectories.
On map 23, Search in seat One chooses the North-to-East plant at execution
805 against both authentic opponents. It turns after 36 updates and ends
after 96. All six modeled branches complete and clear at least two blocks.

The wider release screen still scores the same against the saved sideways
control. Only two distinct physical trajectories change, each repeated by
the second seed label. Both matches remain timeout draws.

| Map-23 seat-One opponent | Control stationary updates | Plant-first stationary updates |
| --- | ---: | ---: |
| Hard70 | 859 | 146 |
| Standard62 | 912 | 159 |

The other 92 trajectories match. Of these, 48 match in every compared
report field outside the four elapsed fields and 44 differ only in
charged logical work. The 96 cases record 24 attempts, eight selections
and 16 exhaustion events that prevent later ordinary roots from running.
No case loses a prior win, adds a loss or increases focal stationary
updates by over 20%. The stationary measure comes from the finite-wait
witnesses. Full non-exempt stall and loop coverage, broader mechanics and
resource acceptance remain separate requirements for candidate selection.
With the experiment disabled, all 96 reports reproduce outside the four
elapsed fields on the same release executable. Shadow and Replay43 pass
throughout.

Apply the [plant-first delta](fixtures/retained-search-ordinary-root-plant-first.patch)
after the [geometry audit delta](fixtures/retained-search-ordinary-root-cost-audit.patch).
It changes or adds six files and preserves 2,844 byte for byte. The
release build uses Rust 1.99.1 and `cpu-experiments`. Resolve these test
names with `--list` and use `--ignored --nocapture`.

- `selected_ordinary_root_cost_audit_map_23_two_standard_62`
- `selected_ordinary_root_development_seven_cases`
- `selected_ordinary_root_assessment_map_` for the eight enabled map partitions
- `selected_lateral_recovery_development_map_` for the eight inactive partitions

Local evidence is in `target/cpu-ordinary-root-plant-first/`.

| Evidence | SHA-256 |
| --- | --- |
| Release server executable | `5a4661a801f46e145144a80fd8e9bdceb8aac82a62524a798bfa34b34f087538` |
| Source proof | `55611bd13b60924300aabba5cbc27e2806a27d6442c59cabc4cdf86ede113511` |
| Cargo build | `5f0d03a0355ab71dd8c1b7dee751350cab7ad4e57d6cdd849718d225d4b2cd5a` |
| Focused and development release log | `675b3a508b19e5148a6b3e03c9d68fd586572c66e5c31fb3aa12dcac877b67af` |
| Development analysis | `2da7e3caee4b832994879d8c8b0a3021432db706f784ed05091e2cf19a9bfbea` |
| Inactive development log | `418ac91c2bfe2d5f4417a91e0436cc616e427305eb1e0276f9eae65ba5798546` |
