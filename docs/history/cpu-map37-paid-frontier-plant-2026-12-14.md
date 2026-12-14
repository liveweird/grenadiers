# Finishing the Map 37 frontier plant in native play

The [read-only proof](cpu-map37-frontier-plant-2026-12-14.md)
found a viable 81-update East escape from the repeated frontier
decision. This opt-in trial evaluates that route at execution
2260. The ordinary decision uses 31,212 work units. Evaluating
the new plant adds 9,381, including all four ordinary forecast
branches. The plant wins ordinary ranking with positive
demolition and a bound continuation.

Search submits East and Bomb after observation 2259. It puts a
range-three bomb on `(8, 11)`, reaches `(12, 11)` and
stops there under the retained plan. The bomb detonates at
physical update 2440 and clears `(7, 11)`. Search stays alive
through flame expiry. The untreated bot never leaves `(8, 11)`
during that window.

| Arm | Running updates | Result | Non-exempt stationary updates | Controller work | Fingerprint |
| --- | ---: | --- | ---: | ---: | --- |
| Combined escape control | 10,800 | Draw | 70 | 104,697,295 | `339a128376c058e0` |
| Paid East escape | 7,126 | Search win | 79 | 30,394,282 | `323b065b1c9b1002` |

Both seed labels reproduce one distinct winning trajectory.
Later, ordinary Search's own range-five bomb at `(7, 1)`
eliminates Reactive at `(2, 1)` on physical update 7306.
The map checkpoint adds a genuine win. The full match does
more non-exempt standing in fewer updates, so test both score
and progress before adopting a broader rule.

## Reproduction

Apply the [paid frontier fixture](fixtures/retained-search-map37-paid-frontier-plant.patch)
after the [read-only plant fixture](cpu-map37-frontier-plant-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_map37_seat_two_reactive_paid_frontier_plant_native --ignored --nocapture`.
The selector pins both native phases, the charged work, actual
placement and demolition, survival and the terminal detonation.
All 211 core CPU experiment tests passed. The fixture changes or
adds six files and preserves 2,906. Local evidence is under
`target/cpu-map37-paid-frontier-plant/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-core-map37-paid-frontier-final` | `3067ccc806c80c225284f9c14ba6adb13f82fc789fe7993929f306440a422f70` |
| `grenadiers-server-map37-paid-frontier-final` | `755a237b8979bcdd6fa0f922a04d72217c0b1651ff5f14a2ba04b794f6e5fabe` |
| `source-proof.json` | `edadfcded9ae6baf3d3193f0468dacb7ac7af79a686d3fd7a887ae94193aa07b` |
| `build-final.jsonl` | `fc427f32b500df51c6136e8b53fbe9b7f85a7c01b5fff56b6dad8c7c33f7e304` |
| `final.stdout` | `3c3ffbd5a2d8cc236fb1ed03810d2bb4ae5ca83c83388dfe18bbbb517e312419` |
| `core-final.stdout` | `8e29c98b5bf486d88536fde34269fafea8172d6c7c4893514ef495ea764a77ae` |
