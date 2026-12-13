# A retained Search turn against a visible soft block

The [same-direction renewal experiment](cpu-map37-frontier-renewal-2026-12-13.md)
increased `nonExemptStationaryUpdates` from 70 to 127. This metric counts only
updates where an admitted directional command leaves the actor at the same
position. Stops are classified separately as witnessed or unknown waits.

This diagnostic reconstructed those directional spans from the existing
accepted receipts and native positions, then captured fair pose, neighboring
terrain and already-evaluated decision facts around one target: the earliest
among the longest treatment-only spans. The capture reads existing
observations, results and admitted actions.

## The regression is distributed

The inactive trace contains 24 directional-stationary spans and the treatment
contains 45. Their length distributions are:

| Updates | Inactive spans | Treatment spans |
| ---: | ---: | ---: |
| 1 | 19 | 35 |
| 2 | 2 | 3 |
| 5 | 0 | 2 |
| 11 | 1 | 1 |
| 12 | 1 | 2 |
| 17 | 0 | 1 |
| 24 | 1 | 1 |

The physical traces diverge after the renewal experiment acts. The table
describes their full-match distributions. The longest span is 24 updates
in both arms. The earliest of the longest treatment-only spans contains
17 updates. The focused trace leaves 40 additional updates unattributed.

## Seventeen updates are measured soft-block contact

From update 2237 through 2253, six accepted West commands leave the focal
actor at `(10560,9728)` for 17 consecutive updates. The fair observations
for executions 2239 through 2251 show the actor facing West with empty equipment.
The West neighbor `(9,9)` is a visible soft block with no actor or bomb on it;
North and South are walls. The active retained escape, bound to the focal
player's bomb planted at 2194, continues returning its West turn. No ordinary
roots are evaluated during these accepted renewals. At 2254 the continuation
enters its stop-tail phase. The metric counts the subsequent stationary
updates as witnessed Stops.

The actor stays against a known obstacle while the renewed escape remains
active. Evaluating a different command would require a separately validated
route and a new native comparison.

## Reproduction

Starting from Git commit `606cae9c2edea940b260d541197559b386d262a5`,
apply the retained Search fixture chain through
`retained-search-map37-retained-tail.patch`, then apply the
[directional-stall patch](fixtures/retained-search-map37-directional-stall.patch)
with zero fuzz. The freeze proof reconstructs 3 changed or added source files
and 2,859 unchanged files exactly.

Build the server library tests in release mode with Rust 1.99.1 and
`cpu-experiments`, then run the ignored exact selector ending in
`directional_stall::selected_map37_directional_stall_diagnosis`. The paired
reports preserve fingerprints `339a128376c058e0` and `90a1b183166d1285`,
exact shadow and Replay43, and the expected 70/127 metric totals.

| Evidence | SHA-256 |
| --- | --- |
| Archive patch | `d640768a04cfa49f27b1a91dece39b27bb58f4b4e44db3d8cac14f78cb3123f5` |
| Freeze proof | `b689c4bcb97076decae55975bee5bb0e2169a5998ba4b2a2e149da08befc16c2` |
| Source manifest | `b14178082eda72c5ad357f569d7b0c12cc5a40b8bf99aa81ad294ec6d9944f04` |
| Release build record | `599d48ba387f840ee23b4d13f1d86ca35621ff930b68263686f8db8b3b52073e` |
| Immutable server executable | `058ea9908979e8fc85c490156cd5af62009e09d826af9b87725e21c00f0114cc` |
| Focused release log | `0b1a8c1fd525451eb029f301430994dd26e40c3d192e2fc16919f1909923fcb6` |
| Compact evidence | `cfd1ae9b452baadd91b479e07d632c903005314f13160480b855918c8ead59f3` |
| Span distribution | `cefc3937520146ac5947f60151f046a85a9702faefcafcb10461cfa7ccc8430d` |
