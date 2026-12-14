# Timing the changed frontier plants

The [retreat-filter screen](cpu-plant-first-urgent-fuse-2026-12-14.md)
adds one Reactive win and gives up two Standard62 wins. Three
paired native matches reproduce those changes under development
seed 101. Their first different admitted movement drains one
update before the corresponding plant executes. This is the
normal input-to-physics boundary in all three pairs.

| Case | Input drain | Trial plant | Cell dwell | Flame expiry age | Heading to trial move | Change |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| Map 17, Two vs Standard62 | 4569 | 4570 | 285 | 5 | North to East | Win to draw |
| Map 37, One vs Standard62 | 1455 | 1456 | 316 | 5 | North to West | Win to draw |
| Map 37, Two vs Reactive | 1956 | 1957 | 160 | 2 | East to East | Draw to win |

All three bases saw a detonation within 35 updates and no nearby
block removal within 461 updates. The lost wins had longer dwell,
but their recent movement patterns differed. Map 17 had seven
opposite-direction input flips and Map 37 Seat One had zero.
The gained win had four. A dwell or flip threshold alone would
fit only part of this sample. The trial's retained direction in
the gained win suggests checking how long that heading was
already supported by real movement before trying another screen.

## Reproduction

Apply the [timing fixture](fixtures/retained-search-frontier-opportunity-timing.patch)
after the [retreat-filter fixture](cpu-plant-first-urgent-fuse-2026-12-14.md#reproduction).
Build the server library tests with Rust 1.99.1 and `cpu-experiments`.
Run `selected_frontier_opportunity_timing_native_audit --ignored --nocapture`
and `relative_timing_projection_preserves_before_same_and_after_root`.
All six native replays and the timing projection test pass. The
fixture changes or adds three files and preserves 2,924. Local
evidence is under `target/cpu-frontier-opportunity-timing/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-frontier-opportunity-projected` | `5ca9f7b067c032bf86f813d08e31130b97e34c3e689b17dbb514a7c5f5f67910` |
| `source-proof.json` | `5843c6c1c746592180fd57b107bf94d648724d514103e8f79a1feb5dc90e2663` |
| `build-projected.jsonl` | `118b69ad37290225eb0bd9b73f79a37e64fa86ec6f1af1f67cbaf1d87e074022` |
| `native-projected.log` | `81b034bbf2926c51691fa18210c5d1c0ad1b9f506e83276a4a37a9831061038f` |
| `timing-unit.log` | `1a1dc2b5a3c928de587c5238d95ab403b7ff2bde626cd886e25af6346cc82305` |
