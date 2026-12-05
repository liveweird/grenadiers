# Authentic worker costs — 2026-12-05

## Implementation and review

The native worker package is [PR 395](https://github.com/liveweird/grenadiers/pull/395), reviewed
at `0015c63b4eb57b8168e7f20fac1350c173fb3aeb` and merged as
`e0775b2e05db695b1e74766a911270bd14f64c33`. Its companion source
`69638f81424390e67db75ff59673ce3a02ca8f1a` adds league lifecycle reports and the frozen probe.
Both packages form one v1.3.61 release. See [ADR 0044](../decisions/0044-authentic-worker-cost.md).

An opt-in fixed ledger in the shared zero-worker planner records actual controller seat/profile,
successful dequeue and full by-value execution through owned cleanup. It separates six terminal
outcomes and subtracts disjoint diagnostic RNG preparation and witness-callback spans. Unknown or
mismatched origins remain explicitly unattributed. Setup, running and terminal drain are separate.
Existing queue ordering/counters and legacy timer placement remain unchanged; that successful-path
timer includes an optional witness callback, although the ordinary league supplies none.
Production threads/blocking receive, basis inspection, empty polls and report aggregation are
outside these measured intervals. Disabled measurement adds no clock reads or sample allocations.

Review found missing independent recipient/profile mismatch coverage. Two targeted guard-bypass
mutations now fail the exact regression test; restored source passes. Controller ordinary/refuge
origin regressions and an early-end timer mutation also fail their intended assertions. The cleanup
guard observes execution-owned Arc/channel release at the ending clock, not after the pump returns.
Strict-lint fixes use the intended DTO reexports and existing typed clock steps, without allowances.
Logs and the mutation results are retained under `target/cpu-worker61/`; temporary RED sources are
not claimed as frozen historical executables.

## Frozen compact measurement

Artifact `target/cpu-worker61-measurement.json`: 452,568 bytes, SHA-256
`587ee46af70c874bc3137bd1811c1a532e87afa610ce8f1c4de0154a06547834`.
Frozen release executable SHA-256:
`133e4c43ea5402b0f1242cf8905c7be64dd912682615e50b80db423ad45f90ee`.
The artifact retains source/capture/raw-log/binary identity, 1,617 Rust-file hashes, nine build
inputs and machine/toolchain metadata. Apple M5 Max, 18 logical CPUs, arm64 macOS; Rust 1.99.1
and explicit Apple Python 3.9.6. Source, executable and capture bytes were frozen through the run.

The declared four development cases retain one warmup and five alternating measured passes,
fresh controllers and one isolated release test thread. All 24 rows reach the nonterminal
1,200-update cap. The entire probe takes 2.035 seconds including simulation, shadow/replay and
reporting; that wall time is not controller CPU time. No full 192-case or held-out run was needed.

| Arena / simulation / focal seat | Median running worker exclusive total | Median successful dequeue total |
| --- | ---: | ---: |
| 11 / 101 / one | 21.431 ms | 0.055 ms |
| 17 / 211 / two | 27.341 ms | 0.048 ms |
| 29 / 211 / one | 42.155 ms | 0.052 ms |
| 31 / 101 / two | 13.413 ms | 0.044 ms |

Totals sum both physical controllers per episode. All raw repetitions, ranges and previous
submission/projection phases remain in the artifact; these are not per-update percentiles.
Independent review verifies every source/input/capture/raw/binary hash, recomputes all phase
arrays/medians/ranges, and validates all lifecycle/status/arithmetic/identity invariants. All jobs
reconcile to the unchanged queue totals, every origin is attributed, and pending queue/controller
counts are zero. Shadow and accepted-input replay are exact. Every corresponding physical
fingerprint and untimed submission/projection counter matches v1.3.60; fingerprints alone do not
establish byte-identical input tapes.

Across all 24 rows there are 6,774 jobs, all running-stage deliveries. Setup/drain have no jobs;
cancellation, failure, channel-drop and witness-callback timing have no samples in this compact
schedule. Those branches have separate unit coverage, not measured performance evidence here.
Elapsed phases include scheduling/instrumentation overhead. Complete controller compute stays
false, memory unmeasured and acceptance pending-threshold. No resource parity or AI promotion.
Live Hard70 and retained best experimental Search v1.3.55 remain unchanged.

## Verification and accepted runtime

Native CPU namespace: feature 124 and default 112 pass in both debug/release. Companion challenger
108/ten opt-in ignored and cost 31/one opt-in ignored pass in both profiles. Strict default/feature
Clippy, rustfmt, complete repository gate and independent code/data review pass. CPU source files
are identical across the two packages, allowing reuse of native checks. Linux Rust 1.99.1 passes
integrated challenger 108, cost 31, witness seven and default CPU 112. The first native Linux run
is retained separately; all builds reuse the existing cache IDs.

Accepted image from the measured source:
`sha256:a34c7eebc0c8d7ce51857490483b9d076c398023247b47492a10f68348ee4c6b`.
Config digest: `sha256:0b330d22847a9cc263e360d31b1a74924a7e78b10dbe0d1fffea69fa2dfc59ec`.
Server SHA-256: `331a23c99fd6bdf6e0498f8f6debadb7f61612dc7ee3e01684eee647b71eb37a`.
Independent saved-config byte hashes and actual RootFS/scan-layer identities match. The preview
passes both JSON API health/readiness endpoints and all eleven asset hashes match v1.3.58.
Pinned Trivy passes the configured zero-fixable-HIGH/CRITICAL gate; the extra full scan retains
17 unfixed findings and zero secrets. Fresh Cargo deny and both npm HIGH/CRITICAL audits pass;
three moderate API-lint findings remain tracked.

Reuse unchanged v1.3.58 web/E2E tooling and v1.3.56 browser/Kubernetes evidence; these are not new
v1.3.61 runs. Preview containers and the owned image export are removed. Runtime evidence is in
`target/cpu-worker61-runtime/acceptance.json` and `independent-config-proof.json`.

Current priorities belong only in the [backlog](../../BACKLOG.md#single-player).
