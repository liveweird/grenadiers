# Rechecking the Map 29 westward approach in native play

The [longer West probe](cpu-map29-aligned-west-2026-12-14.md)
completed a route through `(7, 7)` and past the north–south
blast column. This trial rechecks movement every three updates
with fresh observations and the ordinary planning allowance.

Search chooses West at execution 9406 against the early East
plant. It then admits six further checked West commands, ending
at 9424. The seven proofs charge 40,896 work units. Search is
at `[7745, 7680]` in `(7, 7)` when the ordinary controller
admits Stop at 9427 without reaching candidate evaluation.
The 32-record history has just evicted the first directional
admission after the Stop confirmed at 9375. The ordinary
planner needs that admission to reconstruct movement exactly.
Hard70 places a real bomb in `(7, 6)` on the same update.
The ordinary observed recovery then takes Search South. The
West approach never fully clears the blast column in the
captured approach window.

Both seeds retain the timeout draw. The control fingerprint
is `4598dfb3041b234b` and the trial is `c40b3c4ebe52be1f`.
Both count 134 non-exempt stationary updates. Full-match
controller work falls from 86,920,950 to 81,497,665 as the
later trajectories diverge. The lower work and partial lane
entry do not establish an offensive gain.

## Reproduction

Apply the [native replay fixture](fixtures/retained-search-map29-aligned-west-native.patch)
after the [longer West probe fixture](cpu-map29-aligned-west-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_map29_aligned_west_native_trial --ignored --nocapture`.
All four native replays and 226 core CPU experiment tests pass.
The recorded input check verifies West at drain updates 9405,
9408, 9411, 9414, 9417, 9420 and 9423 in both trials.
The fixture changes or adds ten files and preserves 2,912.
Local evidence is under `target/cpu-map29-aligned-west-native/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-core-map29-aligned-west-native-verified` | `d935003c93536e69e3d9373d89f7b9556a829b9d1922f73edc3b986aea181b1b` |
| `grenadiers-server-map29-aligned-west-native-verified` | `cb7bd56ea6a5fc02b45a5f185eba99f5b3cd14b98f299eed374d06e08313b4f4` |
| `source-proof.json` | `60b9ef9befb9d2c622f4925e21966a4234607a54b9389942efd08459286fb56f` |
| `build-verified.jsonl` | `0bd579542d15de1da529eae7c6bcb58dbb43e554ad09ee8545aa290b9c56e49d` |
| `native-verified.log` | `2c050b28184bcc0100981846635abd2dcf2d9319fca79b766fab7fe4d13289cf` |
| `core-verified.log` | `b941d2e937e40082c95fb5b6b02033b8aaf426385063053b9037cf81f270326c` |
| `input-verified.log` | `8f3e99f63daab5385fca8829c2ab55409fcd8b34e92463316ddd9a0262124f3d` |
