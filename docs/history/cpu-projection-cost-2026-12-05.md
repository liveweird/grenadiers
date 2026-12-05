# Authentic projection costs — 2026-12-05

## Scope

Source `fcc429ec0a1c33d475441a874578db735d88a462` extends the existing fixed-storage opt-in
ledger with native per-controller protocol projection costs. One helper wraps all v14–v21 calls,
from before projection to the Result return; `.ok()`, vector collection and downstream observation/
service stay outside. Success/failure counts use actual physical seats. The submission sidecar's
serialized shape and interval remain unchanged. See [ADR 0043](../decisions/0043-authentic-projection-cost.md).

Paired league projections are evaluation/scheduling work, not authentic controller consumption,
and remain excluded. Search/Reactive consumed projections remain unmeasured. Disabled execution
reads no extra clock or sample allocation; production omits the ledger. Timing never enters
observations, jobs or policy. Live Hard70 and retained best Search v1.3.55 are unchanged.

## Frozen compact measurement

The frozen release executable SHA-256 is
`38edb6b126cb6f9873bc9ff13075a4c401ac27e949a26769401ae85169c64713`.
Artifact `target/cpu-projection60-measurement.json`: 286,754 bytes, SHA-256
`24af6b1baa20d55f8ed912e9602fe5e7b0a954e1fb26bb348e974a18a7d4b29b`.
It retains all 24 episode records, 1,608 Rust-file hashes, nine build inputs, capture/raw-log hashes,
and source/binary/machine/toolchain identity. Host: Apple M5 Max, 18 logical CPUs, arm64 macOS;
Rust 1.99.1 and Apple Python 3.9.6. Source, binary and capture bytes were frozen through the run.

The declared four development cases use Hard70 against Standard62, one warmup and five alternating
measured passes with fresh controllers. The isolated executable ran with one test thread; complete
probe wall time was 2.068 seconds, including engine, shadow/replay and reporting. Every episode
reaches the 1,200-update cap without a terminal result. No full 192-case or held-out run was needed.

| Arena / simulation / focal seat | Median running projection total | Median running submission total |
| --- | ---: | ---: |
| 11 / 101 / one | 1.875 ms | 0.152 ms |
| 17 / 211 / two | 1.793 ms | 0.132 ms |
| 29 / 211 / one | 1.625 ms | 0.139 ms |
| 31 / 101 / two | 1.851 ms | 0.099 ms |

Totals sum both physical controllers per episode; raw repetitions and ranges remain in the artifact.
These are elapsed phase totals, not CPU time, per-update percentiles or complete controller cost.
Projection includes allocation, scheduling delays and instrumentation overhead. Synchronous
observation/renewal/service, full worker execution, lab-policy projections and memory remain outside
these two phases. Complete compute is false, memory unmeasured and acceptance pending-threshold;
no resource parity or AI promotion follows from these numbers.

## Coverage and verification

Each seat records one successful setup projection and 400 successful running projections per
case; failures are zero. The validator checks the native publication relation
`(runningUpdates - int(terminal)) // 3`. Terminal publication occurs after lifecycle leaves Running
and skips projection; a nonterminal partial batch below three updates is not yet published.
CPU input admissions do not add publications. This rejects missed native instrumentation and
accidental inclusion of paired lab views. Mutation self-tests cover zero/extra/failed projections,
terminal types, partial/terminal batch counts, phase balance, schedule and schema mismatches.

All 24 episodes have exact shadow and accepted-input replay. On/off native tests preserve inputs,
state, RNG and work; four league scenarios preserve all existing non-timing report fields.
The focused cost group passes 16 tests in debug/release, with one intentional opt-in ignore;
challenger passes 105/ten ignored in both profiles. Seven refuge regressions, default/feature
compilation, strict Clippy, rustfmt and the complete repository gate pass. Independent static
review corrected the private probe schema and terminal-aware coverage expectation before capture.
Raw checks are retained under `target/cpu-projection60/`.

Independent data review verifies all source/input/capture/raw-log/executable hashes against Git
and frozen bytes and recomputes both phase totals and distributions exactly. All 24 corresponding
rows match v1.3.59's physical fingerprints and untimed submission counters. This is not a claim
that the compact artifacts contain byte-identical input tapes.

## Accepted runtime artifact

Linux Rust 1.99.1 passes challenger 105/ten ignored, cost 16/one ignored and finite-wait witness
seven. Accepted image from the same source:
`sha256:b4d7bcfb537ec51a1dbd0a3f2d20dabff3de0b32098f3183befc72970133a812`.
Config digest: `sha256:ad7921af6d90958efec533cad9d21d6f6226271d9ee3efeb7bb9afe434f48937`.
Server SHA-256: `d7fe366978cd16c48656431dc6d29c19e6976cf79ddb010abf7b16937f9cb32d`.
Independent saved-config byte hashes and actual RootFS/scan-layer identities match. The preview
passes both API JSON health/readiness endpoints and all eleven asset hashes match v1.3.58.
Pinned Trivy passes the configured zero-fixable-HIGH/CRITICAL gate; the full extra scan retains
17 unfixed findings and zero secrets. Preview and owned image export are removed.

Reuse v1.3.59 Cargo/npm audits: the lockfile differs only in the two local package versions and
both npm locks are byte-identical. Three moderate API-lint findings remain tracked. Reuse unchanged
v1.3.58 web/E2E tooling and v1.3.56 browser/Kubernetes evidence; those are not fresh v1.3.60 runs.
Proofs: `target/cpu-projection60-runtime/acceptance.json` and `independent-config-proof.json`.
Accepted/rollback images, frozen measurements and shared caches remain.

Current priorities belong only in the [backlog](../../BACKLOG.md#single-player).
