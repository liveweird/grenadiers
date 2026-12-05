# Laboratory control-boundary cost — 2026-12-05

## Implementation and review

v1.3.65 measures candidate `5f71a78da8747a9f3656310da5dd8f66b58b6fb9`.
See [ADR 0048](../decisions/0048-laboratory-control-cost.md).
The new optional sidecar accounts for complete decision application and each executed lease check.
It includes local ID generation/overflow, validation, accepted-history records, lease state and
ordinary counters. Complete runtime actions/publications are native exclusions; movement-receipt
registration is a disjoint diagnostic exclusion. Helpers inherit their caller's invocation scope.
Result errors close the current sample before propagating, preserving existing partial side effects.

Legacy decision timers already include controller history ingestion, planning, commitment and
their existing internal diagnostics. They remain unchanged, without another timer or copied total.
Outer program/refusal/witness-annotation/evaluator work remains outside the new spans. Report rows
use actual physical seats and policies; setup is zero and update zero belongs to running. Default
runs add no clocks or sample allocation; production excludes the experimental league entirely.

Independent source review accepts the boundaries, routing, ordering and limits. Debug/release tests
cover exact arithmetic, exclusions, saturation, actual movement/manual acceptance and rejection,
fallback/expiry Stops, idle/no-clock calls, tick/hold/manual-ID errors and existing partial progress.
Eight-case report coverage includes both orientations with Hard70, Standard62 and Reactive,
zero work, cadence, omission, 400/1,200 call totals and non-timing report/state/RNG/work/queue parity.
This is not a separate byte-level input capture. Death-ending inclusion follows the preserved loop
ordering; it is not observed in the nonterminal compact schedule.

## Frozen measurements

Artifact `target/cpu-lab-control65-measurement.json`: 12,669,600 bytes, SHA-256
`9bd58c6d65cce9a026d430f2df2980fb65a4153317d258f444d8308bcf6e706c`.
Executable SHA-256: `67ff33985d7e4973537b5f61dc242a1134c716edba6067b70fc72892ccf6cba0`.
Provenance retains 1,639 Rust sources, nine build inputs, nine capture/validation scripts and both
raw logs. Apple M5 Max, 18 logical CPUs, arm64 macOS; Rust 1.99.1 and Apple Python 3.9.6.
Optimized Python and unavailable hardware identity are rejected; nineteen invalid mutations are rejected.

The unchanged six development cases run one warmup plus five alternating measured passes with
fresh controllers, cap 1,200 and one release-test thread. All 36 episodes reach the nonterminal cap.
Each laboratory side records 400 applies and 1,200 lease checks, zero setup and zero outer errors.
Whole-probe wall time is 5.327 seconds including simulation/shadow/replay/reporting, not controller
CPU time. Native/publication/diagnostic exclusion arithmetic reconciles in every phase.

| Pair / focal seat | Arena / simulation | Policy / physical seat | Apply median | Lease median |
| --- | --- | --- | ---: | ---: |
| Search / Hard70, one | 11 / 101 | Search / one | 47.960 µs | 36.023 µs |
| Search / Hard70, two | 17 / 211 | Search / two | 42.953 µs | 41.208 µs |
| Search / Reactive, one | 29 / 101 | Search / one | 44.935 µs | 37.578 µs |
| Search / Reactive, one | 29 / 101 | Reactive / two | 46.686 µs | 33.476 µs |
| Search / Reactive, two | 31 / 211 | Reactive / one | 39.670 µs | 34.279 µs |
| Search / Reactive, two | 31 / 211 | Search / two | 43.889 µs | 40.173 µs |
| Hard70 / Reactive, one | 11 / 211 | Reactive / two | 46.119 µs | 33.449 µs |
| Hard70 / Reactive, two | 17 / 101 | Reactive / one | 46.819 µs | 33.779 µs |

These are exclusive per-seat episode totals, including instrumentation overhead, not per-call or
per-update percentiles. All five raw samples, exclusions, counters and ranges are retained. Apply
action/witness events occur; lease action/witness counts range from zero to fifty per episode.
Publication counts are zero: current boundary actions return `Ok(None)`, so the publication wrapper
has synthetic arithmetic/return coverage and static call-site review only. Other hook completeness
is source/test-backed, not independently established by repeat stability or balanced arithmetic.

All 36 prior untimed laboratory reports match the pinned v1.3.64 artifact exactly. The unchanged
native v5 probe additionally runs 24 episodes from the same frozen executable; all previous untimed
fields and physical fingerprints match v1.3.64. No policy implementation or held-out input changes.
Independent data review verifies all provenance/raw hashes, payload equality, schedules, schemas,
counter/identity laws and prior-field parity, and rebuilds every projection/control/native series
and median/min/max with exact equality. All nineteen mutations and the optimized-Python rejection
are checked independently.

## Verification and limits

Affected debug/release suites both pass: challenger 142/eleven intentional ignored, cost 73/two
intentional ignored. Both compact probes run separately. Strict default/feature workspace Clippy,
rustfmt and repository gates pass. Linux passes the same affected groups. The unchanged default
CPU/native-controller suites and dependency audits reuse v1.3.64's referenced evidence; lock changes
only update local package versions. Three moderate API-lint tooling advisories remain. Unchanged
frontend/tooling and browser/Kubernetes evidence reuse v1.3.58 and v1.3.56 respectively.

Production image `sha256:8d6fc7b00b0fb9bfaa67d8abe6454e191823ea28c4819394edfeadb1d833c3a3`
passes build and preview checks as non-root user `65532:65532`. Config-byte SHA-256:
`8f130b6eda255efee1bdd507a653964bd99bbaec13fe6dbb02eabfb337f2e59a`;
server SHA-256: `cb53f722aa2fae833b8ac58cc12be6aed4c918f25b08b1f49e85dc48074170fb`.
The pinned image gate passes zero fixable HIGH/CRITICAL findings; the separate full scan retains
seventeen unfixed HIGH/CRITICAL findings and zero secrets. Raw Linux/runtime/security evidence is
under `target/cpu-lab-control65-runtime/`. No gate or advisory exception changes.

The exact accepted image is promoted to Compose on localhost:8085 with diagnostics enabled;
its actual image/binary, health/readiness JSON and all eleven served hashes match. The local pin
is `.local-checkpoints/runtime/compose-v1.3.65.yaml`, with deployed proof in
`target/cpu-lab-control65-deployed.json`. Owned preview, test tag and saved tar are removed;
accepted image, v1.3.64 rollback, frozen evidence and shared caches are retained.

Live Hard70, the best measured Search v1.3.55 and current experimental policy behavior are unchanged.
Full compute/CPU time, per-update distributions, memory, resource parity and promotion remain
unclaimed. Current priorities belong only in the [backlog](../../BACKLOG.md#single-player).
