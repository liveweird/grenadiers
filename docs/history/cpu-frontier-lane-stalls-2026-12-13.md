# Retained escapes in the Frontier lane stall regressions

The [development screen](cpu-frontier-lane-development-2026-12-13.md) exceeded
the paired stationary limit in three distinct Hard70 matchups. This native
capture reconstructs non-exempt stationary spans from admitted directional
inputs and unchanged focal poses. All six runs time out at 10,800 updates.
The reconstruction agrees exactly with the report counts.

| Map and seat | Control / treatment stationary updates | Earliest longest treatment-only span | Direction and contacted tile | Retained phase |
| --- | ---: | --- | --- | --- |
| 17 One | 54 / 82 | 1843–1854, 12 updates | East into `(7,1)` | Root |
| 17 Two | 84 / 106 | 4096–4116, 21 updates | North into `(5,9)` | Turn |
| 41 One | 5 / 28 | 4120–4128, 9 updates | South into `(11,3)` | Turn |

Each tracked tile remains a soft block throughout the span, with no bomb
or rival occupying it. Each sampled cadence accepts the existing retained
command and evaluates no fresh roots. The corresponding escape phase ends
at 1855, 4117 and 4129. The original preference first selects much earlier,
at 1498, 1582 and 1594 respectively. These spans occur on the later altered
trajectories and provide specific retained escapes to revalidate.

The full comparison has 18 versus 27 spans on map 17 Seat One, 16 versus
24 on map 17 Seat Two and 2 versus 9 on map 41 Seat One. The three windows
identify one obstruction per case. Other directional spans and any safe
alternative motion remain untested.

## Verification and reproduction

Apply the [stall capture delta](fixtures/retained-search-frontier-lane-stalls.patch)
after the [Frontier lane screen](cpu-frontier-lane-development-2026-12-13.md#verification-and-reproduction).
It changes two files and preserves 2,854 files. Build with Rust 1.99.1
and `cpu-experiments`. Run
`selected_frontier_lane_directional_stall_comparison --ignored --nocapture`.
All six native matches preserve their league fingerprints, ordinary admission,
exact shadow and Replay43. The reports match the earlier league outside four
elapsed fields, the case label and added decision capture. The two inactive
Pickup selectors also pass.

Local evidence is in `target/cpu-frontier-lane-stalls/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-frontier-lane-stalls-final` | `e22b1906d4c184143a356168743e62ca0a9f19d8e30f91f8b182cdaa34de298d` |
| `source-proof.json` | `4f9627357b84fcdd49f7f0e4a9043a49cdcaa40b6448da7f3f2971a7b63a3b3f` |
| `build-final.jsonl` | `a81f617b69c72dbb809bac3851bba70a8f191d38ea2df4f99324bb64eb9a6d62` |
| `final.stdout` | `03589d298ddf37059fd39f1ec4b45d4948d413af22a881bb0e056a4c9d37f6a5` |
| `inactive-pickup.stdout` | `0376db107c04dcab4542636de3505136c75324649f666e3159c7521575ccce2f` |
