# Native Map 37 recovery through the later fuse

The [read-only proof](cpu-map37-future-fuse-2026-12-14.md)
found a recovery through the incoming Hard70 fuse. This
opt-in replay spends the same planning allowance and submits
the replacement through ordinary controller admission.

At update 4828 the retained North command fails the longer
forecast. The replacement confirms the earlier own bomb at
`(12, 7)` as ID 31, then selects South with a West turn at
4852. Work rises from 6,966 to 41,661 of the 65,536-unit
allowance. Search takes South at 4828 and West at 4852.
Subsequent decisions continue through ordinary replanning.

Both arms encounter the same Hard70 bomb at `(11, 9)`,
placed at 4825 and detonated at 5005. The control dies in
`(11, 6)`. The trial is alive in `(8, 7)` at the detonation
and stays alive through flame retirement at 5035. Both
seed labels change the loss `800d781351c9fa53` at 4,825
running updates to the timeout draw `9c9da97689a0c0e2`
at 10,800. The stationary counts are 71 and 89 over those
different durations. The longest non-exempt stationary span
is 24 updates in each arm.

This replay isolates one earlier recovery. A board-derived
admission rule still needs a paired development screen.

## Reproduction

Apply the [native replay fixture](fixtures/retained-search-map37-future-fuse-native.patch)
after the [read-only probe](cpu-map37-future-fuse-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_map37_seat_one_future_fuse_native_trial --ignored --nocapture`.
All four native replays and 211 core CPU experiment tests pass.
The fixture changes or adds six files and preserves 2,915.
Local evidence is under `target/cpu-map37-future-fuse-native/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-core-map37-future-fuse-native-verified` | `19a53488aedf5c84b9f3888d80268283ad00c9a4f64556a13194d7e461a8ba92` |
| `grenadiers-server-map37-future-fuse-native-verified` | `e2495ce3a10ddb8fa9031c6c6f0faa294a796b43114627098075d207edce0658` |
| `source-proof.json` | `7747477a9d2be757140fa69aa07862487b77ba343d09ba78e4f1fd5dd531b595` |
| `build-verified.jsonl` | `a64b4e80c8bd54917b5491749f20360a8dcf854045d446899a63034970962c90` |
| `native-verified.log` | `4e2e66d5931c54eddd00465751f99400dbc4dee17e9e9a15b3260bb7b95398e4` |
| `core-verified.log` | `46a36f6d919b631330631485f14faf152f26c297758896a831c0eafa639cb48d` |
