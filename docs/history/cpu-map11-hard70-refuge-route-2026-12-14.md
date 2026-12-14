# Testing full-fuse refuge routes on Map 11

The [Hard70 planning trace](cpu-map11-hard70-incoming-basis-2026-12-14.md)
found the same short East lease before two losses. This study
checks possible retreats against both visible fuses on each
captured planning basis. The forecast covers 206 updates after
observation, including the later fuse and flame expiry.

| Route attempt | Result on both bases | Work per basis |
| --- | --- | ---: |
| Certified search, with or without a West seed | No route | 2 |
| Conditional search | Work exhausted | 65,472 |
| Conditional search with a three-update West seed | Work exhausted | 65,428 |
| Three certified 12-update West legs | No route | 2 |
| Eight conditional three-update West legs | No route | 276 |
| Three reactive 12-update West legs | Preflight refused | 1 |

The forecast itself spends 7,368 units for the Hard70 opponent
and 7,366 for Standard62. Each route attempt has a separate
65,536-unit diagnostic allowance. Both native controls retain
their archived loss fingerprints. Explore a short West pulse
that the worker can certify and recheck from each new observation.

## Reproduction

Apply the [refuge route fixture](fixtures/retained-search-map11-refuge-route.patch)
after the [incoming basis fixture](cpu-map11-hard70-incoming-basis-2026-12-14.md#reproduction).
Build the server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_map11_west_refuge_route_proof --ignored --nocapture`.
Both native replay checks pass. The fixture changes or adds six
files and preserves 2,914. Local evidence is under
`target/cpu-map11-refuge-route/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-map11-refuge-route-fixed` | `4f7712346d3c156977819e5465240b6980932008dd9cfa3255f57fa2790a1f0d` |
| `source-proof.json` | `80abf9cc72ad025fcb0e940b0dec481c5f58c4f09cae99449b3a3922797babd1` |
| `build-fixed.jsonl` | `005272a1c302410177ae0091ac4bbb40c27641d37e80e8181085f38fe97f4e73` |
| `native-fixed.log` | `34d9c5c53c7e0e9231dd0caf9d508b25aeb9b1543521fd5011a0e62a999e2d1c` |
