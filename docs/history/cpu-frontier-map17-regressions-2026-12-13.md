# Native trace of the map-17 frontier regressions

The [development screen](cpu-frontier-plant-development-2026-12-13.md)
found two score regressions and two stationary regressions on map 17.
This trace reproduces those four physical trajectories with simulation
seed 101, plus the successful map-23 Standard62 comparison. Every control
and variant uses the original seed 47 for Search and 31 for its opponent.

## First changed command

| Case | Execution tick | Admitted frontier plant | Control → variant |
| --- | ---: | --- | --- |
| Map 17, seat One vs Hard70 | 472 | `(1, 3)`, north then east | Timeout → loss |
| Map 17, seat Two vs Hard70 | 472 | `(13, 9)`, south then west | Win → timeout |
| Map 17, seat One vs Reactive | 448 | `(1, 3)`, north then east | Timeout → timeout |
| Map 17, seat Two vs Reactive | 448 | `(13, 9)`, south then west | Timeout → timeout |
| Map 23, seat One vs Standard62 | 805 | `(1, 3)`, north then east | Timeout → timeout |

Each pair shares the physical and accepted-input prefix before the
changed command. Both maps show movement back and forth inside the
frontier tile and a failed recovery renewal before the intervention.
Each experimental plant is physically placed and Search survives its
initial blast. The map-17 terminal regressions develop later in the
changed matches. The two Reactive runs place 97 and 81 Search bombs
respectively, from one per control, and spend longer in witnessed waits.

## The later seat-One elimination

At physical tick 7234 Search plants bomb 46 at `(1, 7)` and moves south.
The selected straight plant has no bound continuation. At the next
publication, Search installs observed recovery with a southward leg
ending at tick 7445. At tick 7261 Hard70 plants bomb 47 at `(3, 11)`.
Its flame retirement at 7471 extends beyond the recovery's retained
horizon. At observation 7263 Search falls back to fresh planning, refuses
with `UnsupportedScene`, and its movement lease admits Stop.

Search remains at `(1536, 9331)` in column 1, row 9 through death.
Six unsupported-scene refusals at ticks 7263–7278 are followed by 45
strategic refusals at ticks 7281–7413. Bomb 46 detonates at tick 7414,
its flame covers that cell, and Search is eliminated. The original
straight plant rollout includes 60 updates south followed by a Stop.
At the first lease Stop, 30 of those movement updates have elapsed.
This gives a checkpoint for testing the remaining movement against
native bomb timing.

## Reproduction

Materialize the archived source from the
[development comparison](cpu-frontier-plant-development-2026-12-13.md#reproduction)
and apply the [map-17 native observer delta](fixtures/retained-search-frontier-map17-observer.patch).
It reproduces two changed or added files and leaves 2,820 unchanged.
Build the release server test executable with Rust 1.99.1 and
`cpu-experiments` under the
[offline build convention](cpu-earlier-movement-2026-12-06.md#reproduction).
Run both tests under
`game::rooms::roster_owner::cpu_challenger::league::frontier_map17_native_tests::`
with `--exact --ignored --nocapture --test-threads=1`.

- `selected_frontier_map17_native_hard70_comparisons`
- `selected_frontier_map17_native_reactive_and_positive_control`

All ten runs reproduce the saved development reports outside the bounded
diagnostic tail and elapsed-time fields. Exact shadow and Replay43 pass,
with normal admitted input and drained queues. Local evidence is in
`target/cpu-frontier-map17/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `b6effbe1753bf84329eeaae2426855a6ace2298aa1deb54621e661dc60159bd5` |
| Source proof | `71a5b43b9d029c2d0566acb7083088652539165d922915f59f0f5f4a09712b83` |
| Hard70 native traces | `86a171db912a5181b3f74c9f9105a883e9c117fa5e04becd40afca74d797b2a6` |
| Reactive and map-23 traces | `77e388dd4026f04868c843d59d233cbf9564a04ca9b2aa414e8b29f3fccd7965` |
| Native comparison | `6c8281ecab5f039eec9990fa01037a648d0e36bc1b3b16ba9e6c4206a7b222e6` |

## Fixed movement replay from the lease Stop

At checkpoint 7263 both bombs are already present. The replay verifies
full runtime inspection of the original captured suffix and keeps the
recorded rival operations through the original death. After that tape
ends, it admits the standard rival Stop at tick 7416. The validation
endpoint is tick 7471, when the final recorded hazard's flames expire.

| Focal input | Verified result |
| --- | --- |
| Stop at the checkpoint | Stays at `(1536, 9331)` and dies at tick 7414 |
| South for 30 updates, then Stop | Reaches `(1536, 10867)` with 30 moved updates and survives through tick 7471 |

The second tape reaches column 1, row 10, between the original own blast
and the rival's later horizontal blast. This verifies the refuge under
recorded input. An adaptive opponent and the controller's normal
renewal still need their own closed-loop evidence.

For this test apply the [fixed capture support](fixtures/retained-search-earlier-window.patch)
followed by the [refuge tape delta](fixtures/retained-search-map17-refuge-tapes.patch)
after the map-17 observer. The latter reproduces six changed or added
files and leaves 2,819 unchanged. Use the same offline release build and
run `game::rooms::roster_owner::cpu_challenger::league::map17_refuge_tests::selected_map_17_south_refuge_fixed_tapes`
with `--exact --ignored --nocapture --test-threads=1`. The fixed report
matches the saved native match outside elapsed-time fields. All 25
intervention regression tests pass. Local evidence is in `target/cpu-map17-refuge/`.

| Evidence | SHA-256 |
| --- | --- |
| Frozen scope | `249cfd425429252003da408640452c40f65e17fba4b868fc86ac2eb490cab8fb` |
| Server executable | `8ecee024f1bf9547aba4f937a6264068a8fd2efce0fa3e138202047c450539af` |
| Source proof | `afdad5c4fc83b7cad921006dd17b93549d76c10ba8b233fa8753b11a38c17679` |
| Fixed movement replay | `51bd98768fb6b57862d13e8d9ed15b2fc9b74aa3a7a706100d77088f87f6304b` |
| Fixed movement assessment | `947f7bfeaed651b304cd3dc9009a14c986431f7e15994f409c93418dc4f73ac1` |
