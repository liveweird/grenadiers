# Map 31 native frontier-approach probe

The [multiblock observation](cpu-search-frontier-breach-2026-12-13.md) found a
static route that differed from the ordinary frontier target on map 31. This
separate archive-only probe re-runs the existing ordinary root evaluator once,
under the first divergent approach as an explicit read-only objective. It never
applies the alternate proposal, remembers it, or changes the live input stream.

## First divergence

At execution tick 184, seat One is at `(1, 1)` and the Reactive rival is at
`(13, 11)`. The ordinary control target is `(2, 1)` and selects East. The static
route names first barrier `(1, 4)` through open approach `(1, 3)`, with 10 soft
blocks and 22 full steps.

The control had spent 31,758 of 65,536 abstract work units, leaving 33,778. Static
route diagnosis spent 1,322. Native ordinary-root evaluation then spent 30,399
and completed four candidates without an exhaustion or unsupported branch. It
selected South, distinct from control East, and that step reduces geometric
distance to the named approach. Its score is `[0, 2, 0, 0, 153, -1434]`.

This is a checked one-step approach, not a demolition plan. Both the selected
candidate and control have a null hypothetical bomb field, the modeled demolition
component is zero, and the retained `Completed`/`Score` does not identify a
destroyed block. Certifying the named barrier therefore needs additional rollout
provenance or a bounded multistep sequence model.

## Scope and limits

The 65,536 cap is not extended: only 2,057 units remain after static and native
audit work. The native re-evaluation composes with the existing per-program
test observers, so those observers can see hypothetical audit programs; their
records are discarded and no provider, admission, history, action or game state
is changed. Work counts are deterministic abstract accounting, not CPU instruction
counts or wall-clock timing.

The diagnostic and control keep fingerprint `4d24da5592552420`, exact shadow and
Replay43. The preceding map 11/map 31 breach selector was rerun from the same
binary; both compact JSON records match the frozen focused evidence exactly.

## Verification and reproduction

Apply the [zero-context delta](fixtures/retained-search-frontier-breach-native-probe.patch)
after the frontier-breach stage, build Rust 1.99.1 with `cpu-experiments`, and run
ignored selector `selected_map31_first_frontier_breach_native_feasibility`.
Immutable local evidence is under `target/cpu-frontier-breach-native-probe/`.

| Evidence | SHA-256 |
| --- | --- |
| Release server libtest | `f07d0fb17208958ea5f9ac4f5f890ae0d92800629eb166ac62f828f013c453d3` |
| Native probe stdout | `41cb656963f324e82a3c030a3002f011d6341a10f401e329c96803aae3d9fa7b` |
| Focused breach regression stdout | `a9ff1667bc13f85a4ce4df23a52096f4f78e91cdd13a0c1f054bab194be123dc` |
| Cargo JSON | `eeb3bc72b7440ae4cb508a1efaad22f683eff2eba84f54703f817b2098a199a4` |
| Source proof | `de0cb8c5e2ab4328ed494811a017143745f83d5da9a3c687b9a6bd58cd40c6f8` |
| Frozen delta | `cd545f204e4b499bd861e63835f3f851dc6deac292ee5fce501dd58ee723546f` |
