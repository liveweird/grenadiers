# Authentic submission costs — 2026-12-05

## Scope and isolation

Source `57ae958620ee777310aff86721d022cfc2a06abf` adds opt-in fixed-storage timing around
both actual driver submission passes: before observation cloning through the boolean enqueue
return. It attributes ordinary/refuge attempts by physical seat and separates setup from running.
Absent candidates produce no samples; declined calls remain measured without inventing their
rejection cause. Ordinary submissions retain priority. See [ADR 0042](../decisions/0042-authentic-submission-cost.md).

The ledger is compiled only for tests with `cpu-experiments`, disabled by default, and uses no
additional clock reads or sample allocation while disabled. Actual distinct Hard70/Standard62
profiles control eligibility. No controller observation, job, RNG choice, policy or production
runtime changes. Missing/inconsistent lifecycle coverage omits the sidecar.

## Frozen compact measurement

The release executable has SHA-256
`a942257ba8248a6d93dbac8ae08539933d6c9bdb9cb0fb6deb2241acd07dd8d3` and is retained under
`target/cpu-resource-binaries/`. Artifact `target/cpu-submission59-measurement.json` is 258,147 bytes,
SHA-256 `043bb88ad526ec03f610db6687c9ec5bfd9f8c16ba16781b754012bc104acfb4`.
It retains all 24 episode records, 1,608 Rust-file hashes, nine build inputs, capture-script/raw-log
hashes and toolchain/machine identity. Measurement used Rust 1.99.1, Apple Python 3.9.6 and an
18-logical-CPU arm64 macOS host; CPU model lookup was unavailable and remains null.

Four declared development cases use Hard70 against Standard62, a cap of 1,200 updates, one
warmup pass and five measured passes in predetermined alternating order. Every episode creates
fresh controllers. The frozen executable ran alone with one test thread; the complete probe took
1.821 seconds, including simulation, shadow/replay and reporting. That wall time is not controller
CPU time. No full 192-case comparison or held-out evaluation was run.

| Arena / simulation / focal seat | Median running submission total | Min–max across five episodes |
| --- | ---: | ---: |
| 11 / 101 / one | 146,823 ns | 145,219–148,911 ns |
| 17 / 211 / two | 132,682 ns | 130,426–135,383 ns |
| 29 / 211 / one | 134,117 ns | 130,598–143,753 ns |
| 31 / 101 / two | 102,739 ns | 97,246–108,621 ns |

These are per-episode sums across both physical controllers and both submission kinds, not
per-update percentiles. All setup counters are zero for this schedule. Every attempt balances
with enqueued plus declined; counts and physical-subset fingerprints match across repetitions.
All 24 episodes have exact shadow and accepted-input replay. Fingerprint/counter agreement alone
is not byte-for-byte tape equality.

Submission timing includes validation, payload/channel allocation, locks, enqueue attempts,
scheduling delays and measurement overhead. It excludes projection, synchronous observation/
renewal/service, worker execution, input admission, evaluator traces and memory. Complete-compute
coverage is false; memory is unmeasured and acceptance pending-threshold. These measurements
cannot establish resource parity, total AI cost or promotion readiness. Live Hard70 and retained
best Search v1.3.55 remain unchanged.

## Verification

Thirteen focused tests pass in debug and release; one opt-in probe is intentionally ignored by
the ordinary suite. The server challenger suite passes 105 tests in both profiles, with ten
intentional opt-in ignores. Tests cover real ordinary/refuge calls, queue outcomes/priority,
physical seats, supported-profile gating, disabled clock behavior, lifecycle reporting, and
on/off native inputs, state, RNG and work. Four on/off league scenarios preserve all existing
non-timing fields. Strict default/feature Clippy, rustfmt and repository checks pass.

Independent review found a private capture-script provenance gap: its own ignored file was
hashed only after execution. The corrected capture hashes before building, verifies unchanged
after the probe, and retains that original digest. The final isolated measurement was rerun.
Checks and raw outputs are retained under `target/cpu-submission59/`.

## Accepted runtime artifact

Linux Rust 1.99.1 passes challenger 105/ten ignored, submission-cost 13/one ignored and finite-wait
witness seven. The production image built from the same source is
`sha256:f5cb0fef7945337446c04067fbc50c0fad24c0cc3f50859ff8f1bf323373eaef`;
config digest `sha256:416c13bc14315b44438070d52cbeaeeedcb2bbfef0f252105ef53f83d5f39028`;
server SHA-256 `949f92ef8708bdf480d683c36ea108147926428babc1c72221d881615c6958c4`.
Independent saved-config byte hashes and RootFS/scan-layer identities match. The preview returns
HTTP 200 and JSON status ok for both API health/readiness endpoints. All eleven assets match
v1.3.58. Pinned Trivy passes the configured zero-fixable-HIGH/CRITICAL gate; the additional full
scan retains 17 unfixed findings and zero secrets. Fresh Cargo deny and both npm HIGH/CRITICAL
audits pass; three moderate web API-lint findings remain tracked.

Reuse v1.3.58's complete web gate (7,473 tests, all coverage floors) and E2E tooling checks, plus
v1.3.56 browser/Kubernetes evidence, because client/default policy/transport/deployment behavior
is unchanged. These are not new v1.3.59 frontend/browser/Kubernetes runs. Core experimental
behavior is unchanged. The initial private Linux check accidentally created a new 632.5 MB cache
and repeated core tests; the corrected run uses the prescribed shared cache and server filters.
Only that precisely identified accidental cache was removed. Preview containers and the owned
image export were removed; accepted and rollback images and shared caches remain.
Runtime evidence is in `target/cpu-submission59-runtime/acceptance.json` and
`independent-config-proof.json`; dependency/check logs are under `target/cpu-submission59/`.

Current priorities belong only in the [backlog](../../BACKLOG.md#single-player).
