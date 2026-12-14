# Modeling a longer West move through the Map 29 firing lane

The [attack-lane trace](cpu-map29-attack-lane-2026-12-14.md)
found a West approach toward `(7, 7)` at execution 9406.
The ordinary 12-update forecast ends with Search still
overlapping the column threatened by the modeled Counter
bomb. This read-only trial extends the route to the next open
tile beyond the blast column, `(6, 7)`.

The board-derived West move runs for 42 modeled updates before
stopping. All four branches complete, move West during the
first real command window, and end with the full footprint
inside `(6, 7)`. The ordinary 12-update West move again fails
the Counter branch. The longer move keeps both terminal score
and modeled win count at zero, matches the ordinary plant's
demolition and upgrade scores, and gains 153 units of committed
progress compared with 79 for the plant.

The longer forecast uses 7,609 isolated work units after
candidate generation and the short comparison. Both replays
keep the same physical draw at 10,800 updates, fingerprint
`4598dfb3041b234b`, and the ordinary controller work.
The forecast establishes a route through the firing lane.
It has no native placement or hit evidence at that location.

## Reproduction

Apply the [aligned West fixture](fixtures/retained-search-map29-aligned-west.patch)
after the [attack-lane fixture](cpu-map29-attack-lane-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_map29_aligned_west_native_probe --ignored --nocapture`.
The native selector pins both routes, charge and unchanged
control replays. All 222 core CPU experiment tests passed.
The fixture changes or adds eight files and preserves 2,909.
Local evidence is under `target/cpu-map29-aligned-west/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-core-map29-aligned-west-pinned` | `3065e6da22109aef95b922e2ef6ca90cc75643da268d9f7ae48a37ec6eb24521` |
| `grenadiers-server-map29-aligned-west-pinned` | `792ab947cc6a7988992037089425d8294e8505243e3d86ac8883f9af00cc9d3e` |
| `source-proof.json` | `d49789e9cb21a343df501e189c51725f54eb6196c74e47f6701c17502b2e96e9` |
| `build-pinned.jsonl` | `25807ca370b2089e0efead46105f5fec3da043ee8dc0b8c861c12ce4b0d9a63e` |
| `pinned.stdout` | `71281cfe30ac3176eec181d2d76293fd852e467163dc4f137e8d71583c5f241c` |
| `core-pinned.stdout` | `b094b9d3be5a8d0b788429f0aa037e9fb963f64e1a4efb826748182afe899cee` |
