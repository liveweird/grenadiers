# Per-update resource distributions — 2026-12-05

## Implementation and review

v1.3.66 derives opt-in, physical-seat/policy resource series from the existing cumulative ledgers.
See [ADR 0049](../decisions/0049-per-update-resource-distributions.md).
Fixed-copy driver/worker snapshots preserve the existing timers, reset behavior and eligibility.
Worker reads are supported only at the zero-worker harness's quiescent, sole-thread pump boundaries;
a mutex alone does not establish quiescence. Default runs add no clocks or sample allocation, and
production excludes the experimental league.

Applicable phases retain one raw elapsed/event-count sample per completed running update, including
zero-work and death-ending updates. Setup and terminal worker drain remain separate; setup-queued
work executed in the first running pump belongs to update zero. Unknown origins retain their own
worker bucket. Checked arithmetic validates complete counters, stable applicability, zero baselines,
raw lengths, final legacy laboratory decisions, running sidecars and worker lifecycle/queue totals.
Failures reject final distributions rather than publishing partial or fabricated samples.

Nearest-rank p50/p95/p99/max include zeros, with null quantiles/max for empty series. Active updates
count positive events independently of elapsed time. Preallocation is capped at 10,800 updates with
one reused quantile scratch vector. Initialization, sampling and aggregation have separate outer
overhead spans; serialization remains outside. Existing instrumentation overhead is included.
Native legacy planning is nested in worker execution and receives no duplicate series. There is no
cross-phase CPU total, episode pooling, complete-compute claim or exact overhead subtraction.

Independent review found and resolved incomplete unknown-series length checks, self-referential
laboratory decision reconciliation and acceptance of nonzero reset baselines. Regressions include
malformed absolute/delta counters, zero-event residue, overflow, exact vector/cadence/reconciliation,
unknown origins, censored runs and an actual terminal development round. Required operations execute
outside assertions in both debug and release.

## Frozen measurements

Measured source: `ac036f933b76ad52b0a031585b4bb25dedf054a5`. Artifact
`target/cpu-update-distributions66-measurement.json`: 60,633,030 bytes, SHA-256
`15705a52a95dfeea3ed900f3a9fcd7b57dc12f24224dea458fd1a151252e9a61`.
Executable SHA-256: `b1c9ac2740ec44e46686a95547e5e579798aaf2ad0152c55d3ee0d5386a11674`.
Provenance retains 1,656 Rust sources, nine build inputs, ten capture/validation
scripts, both raw logs and the absolute shared Cargo target. Apple M5 Max, 18 logical CPUs,
arm64 macOS 27.2.1; Rust 1.99.1 and Apple Python 3.9.6. Optimized Python and unavailable hardware
identity are rejected. The initial passing capture used the existing default target; it is retained
under `pre-target-correction/`. The accepted repeat explicitly uses the canonical shared target and
the same executable as the affected release tests.

The unchanged six-case laboratory schedule runs one warmup plus five measured passes. A separate
four-case native schedule runs the same pass structure, now with additive per-update data and a
private summary scope version of `authentic-partial-cost-v6`. Compatibility copies remove only the
new field and normalize that private scope to v5 for prior validation.

All 60 episodes reach their nonterminal 1,200-update cap. The report retains 696 seat/phase series
and 96 unattributed-worker series, each with 1,200 elapsed/count pairs. Unknown-worker samples are
all zero in this schedule. Every raw vector, nearest-rank summary, phase sum, cadence and applicable
identity reconciles. All previous untimed laboratory/native fields match the pinned v1.3.65 artifact.
Independent data review recomputes provenance, payloads, derived results and nineteen rejected
mutations. The genuine death-ending round is covered separately by a development regression
(map 11/simulation 101, Search seat two versus Standard62, terminal below a 7,000-update cap).

For one declared case (Search seat one versus Hard70, map 11/simulation 101), these are the minimum
and maximum of the **five separate episode p95s**. They are neither pooled percentiles nor full
controller CPU costs; the phase scopes differ. Phases scheduled every third update have a zero p50.

| Physical seat / phase | Five episode p95 range |
| --- | ---: |
| one / `laboratoryProjection` | 2.459–2.500 µs |
| one / `laboratoryDecisionLegacy` | 119.917–122.458 µs |
| one / `laboratoryApply` | 0.084–0.084 µs |
| one / `laboratoryLease` | 0.042–0.042 µs |
| two / `authenticProjection` | 2.458–2.500 µs |
| two / `authenticOrdinarySubmission` | 0.292–0.375 µs |
| two / `authenticRefugeSubmission` | 0.209–0.250 µs |
| two / `authenticObservation` | 1.500–1.501 µs |
| two / `authenticService` | 1.125–1.166 µs |
| two / `authenticWorkerDequeue` | 0.167–0.208 µs |
| two / `authenticWorkerExecution` | 79.958–85.125 µs |

The compact capture exercises output/manual-ID, action, witness and successful delivery paths.
Input-fence, native-admission, publication, error, cancellation, failure, drop and unattributed events
are zero here; those paths rely on focused source/unit/integration coverage, not measured events.

Whole laboratory/native probe wall times are 3.038/1.831 seconds,
including simulation, shadow/replay and reporting. They are not controller CPU time. Initialization,
sampling and aggregation overhead remain separately recorded for each episode, with no subtraction.

## Verification and limits

Affected host debug/release suites both pass: challenger 182/eleven intentional ignored, cost
80/two intentional ignored. Focused per-update tests pass 56/56 in each profile. Strict default and
feature workspace Clippy, rustfmt, repository/source-size and diff gates pass. Exact Git-blob archives
of the DTO extraction and checked-delta checkpoints separately pass formatting, repository gates,
strict feature Clippy and debug/release tests (14 series and 12 delta tests). Their first module-order
formatting failure is retained, followed by corrected passing checks. The module-order merge resolves
to the same tested tree. Linux passes the affected 182/80 release groups.

Production image
`sha256:9cf51d28031bc7bdd2008fc6fda35bbfe1203235f1f581a800a3c35353ca382d`
passes build and preview checks as non-root user `65532:65532`. Config-byte SHA-256:
`b28bcc81c07924353d4b2ed206ed631e082aca3b441680d4cbf50fc83ba35831`;
server SHA-256: `b7aba393b54dd235a0258e32415c7114c8634a63f8d017b068fa7e59890be21b`.
The pinned Trivy gate passes zero fixable HIGH/CRITICAL findings; the separate full scan retains
sixteen HIGH and one CRITICAL unfixed findings and zero secrets. Config bytes, six config fields,
image IDs and rootfs layers match inspection and both scans. Runtime/security/Linux evidence is
under `target/cpu-update-distributions66-runtime/`.

The exact accepted image is promoted to Compose on localhost:8085 with diagnostics enabled.
Its actual image/binary, health/readiness JSON and all eleven served hashes match; frontend hashes
also match v1.3.65. The pin is `.local-checkpoints/runtime/compose-v1.3.66.yaml`, and deployed proof
is `target/cpu-update-distributions66-deployed.json`. Owned preview, test tag, saved tar and source
archive are removed; accepted image, v1.3.65 rollback, frozen evidence and shared caches are retained.

Unchanged default/native CPU suites and dependency audits reuse v1.3.65's referenced evidence.
Only local workspace package versions change in the lockfile. Frontend/tooling and browser/Kubernetes
evidence reuse v1.3.58 and v1.3.56 respectively. No gates, coverage floors or advisory exceptions change.

Live Hard70, retained best Search v1.3.55 and current experimental policy behavior are unchanged.
These are instrumented elapsed phase distributions, not complete controller compute or CPU time.
Memory, numerical resource acceptance, resource parity and promotion remain unclaimed. Current priorities
belong only in the [backlog](../../BACKLOG.md#single-player).
