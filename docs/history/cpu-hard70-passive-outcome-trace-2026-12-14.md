# Hard70 outcomes after earlier passive pickups

The [development screen](cpu-hard70-passive-refuge-development-2026-12-14.md)
changed both survival and offense. These paired authentic native replays
trace three changed trajectories under development seed 101. The same cases
have identical physical results under the other seed label in the full screen.

| Case | First changed input drain | Trial pickup | Ordinary result | Trial result |
| --- | --- | --- | --- | --- |
| Map 43, One vs Reactive | 4917, Stop to West | Blast Range `(8, 7)` at 4919 | Win | Draw |
| Map 37, Two vs Hard70 | 5463, Stop to North | Bomb Capacity `(11, 7)` at 5476 | Loss | Draw |
| Map 11, Two vs Reactive | 3354, Stop to West | Bomb Capacity `(10, 1)` at 3368 | Win | Win |

The paired public bases agree immediately before the changed input. Each
showed the passive pickup and a rival timed bomb. The trial collected the
pickup before that bomb detonated. The refuge-search pickup counter stayed
zero in all three cases, while the short pulse selector opted into relaxed
pickup checks. The counters and accepted inputs distinguish these paths
from the earlier [Map 11 refuge search](cpu-map11-passive-refuge-2026-12-14.md).

In Map 43, Reactive's later own bomb in `(7, 8)` eliminated it at 5365
in the control. In the trial both actors reached the timeout. In Map 37,
the control died to Hard70's later `(7, 5)` bomb at 9742 and both trial
actors survived. In Map 11, the same focal blast path from `(10, 1)` to
`(8, 1)` won 996 updates earlier. All three courses changed before the
terminal events. Compare pickup traversal during urgent retreat separately
from traversal in quiet tactical movement.

## Reproduction

Apply the [paired outcome fixture](fixtures/retained-search-hard70-passive-outcome-trace.patch)
after the [development fixture](cpu-hard70-passive-refuge-development-2026-12-14.md#reproduction).
Build the server library tests with Rust 1.99.1 and `cpu-experiments`.
Run `selected_hard70_passive_outcome_native_trace --ignored --nocapture`.
All six native replays match their prior fingerprints and pass replay and
shadow validation. The fixture changes or adds five files and preserves
2,923. Local evidence is under `target/cpu-hard70-passive-outcome-trace/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-hard70-passive-outcome-fixed` | `28f45ec94cd4e24671633cb64639c2ea659abfdcd8d0636ac4a4e1a0fc2e15a7` |
| `source-proof.json` | `ffe6dc4388e2e31f7824b8a964bbe61b6131d1bb9c71deecd83e25dce1d9adfb` |
| `build-fixed.jsonl` | `19cfe757f501522ae6f6d72cc80ee2d1b5de65542de6238767cfae9f43174f46` |
| `native-fixed.log` | `17e01685b41b1662072483aa4d8b50325fd7d430dcdad79b6419d6c32d360bb1` |
