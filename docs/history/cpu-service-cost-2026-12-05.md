# Authentic command-service costs — 2026-12-05

## Implementation and review

Controller [PR 399](https://github.com/liveweird/grenadiers/pull/399) uses
`792705060fc92f2793dd2dc6ba417647a02009ba`; Driver
[PR 400](https://github.com/liveweird/grenadiers/pull/400) uses
`fb791baa63c62b2509036a7713dc0cfa79a4af76`. The report companion is measured at
`dd1b1e9a696d57ab7b9508125d92227730d3fb3a`. These focused packages form v1.3.63.
See [ADR 0046](../decisions/0046-authentic-service-cost.md).

Each executed controller service body has a fixed opt-in elapsed ledger, finalized before error
propagation. It separates disjoint diagnostics and complete native output/fence/manual-ID calls.
Controller validation, retained-observation replay, RNG/work and commitment remain compute. Outer
dispatch/shared cleanup is outside; fatal errors leave later seats unsampled. Default-disabled
measurement adds no clocks or sample allocation; production omits the instruments. The generalized
controller probe preserves every v1.3.62 observation boundary and field.

Independent review finds and corrects a missing test cfg gate and a continuation fixture's absent
post-loop reachability assertion. Actual continuation, teleporter rejection/fencing and fatal-path
tests pass. An injected error tests plumbing rather than natural overflow. Returning before closing
the fatal seat's span makes its regression fail: zero calls versus one expected; restored source
passes. Test-only fixture/import gates satisfy default Clippy without allowances or dummy reads.

## Frozen compact measurement

Local artifact `target/cpu-service63-measurement.json`: 571,836 bytes, SHA-256
`df6e0eb27b9bfdacfd779772fbe56335e6789a6e4ab0ccf0607fe6335612d0f8`.
Frozen executable SHA-256:
`0eec2a9a20deeb7e535536e28c6d1af734b07ea208e75f603f6d6529f7219967`.
Source/capture/raw/binary identities, three capture scripts, 1,632 Rust files and nine build inputs
are retained. Apple M5 Max, 18 logical CPUs, arm64 macOS; Rust 1.99.1 and Apple Python 3.9.6.

The unchanged four development cases run one warmup and five alternating measured passes with
fresh controllers and one isolated release-test thread. All 24 episodes reach the nonterminal
1,200-update cap. Whole-probe wall time is 2.935 seconds including simulation, shadow/replay and
reporting; it is not controller CPU time.

| Arena / simulation / focal seat | Median running service exclusive total |
| --- | ---: |
| 11 / 101 / one | 0.656 ms |
| 17 / 211 / two | 0.645 ms |
| 29 / 211 / one | 0.678 ms |
| 31 / 101 / two | 0.659 ms |

Totals sum both physical controllers: 2,400 service calls per episode; setup has zero. All raw
repetitions, exclusions and ranges remain in the artifact; these are not per-update percentiles.
Output calls range from 767–1,102 and manual-ID calls from six–eight per episode. Both occur in all
24 rows. Input fences do not occur in this schedule and have integration-test coverage only.
Specific continuation/teleporter/refuge/fatal attribution is likewise test-backed, not established
by aggregate counts. Diagnostic/native completeness is not inferred solely from repeat stability.

Independent recomputation verifies every provenance hash, schema, type, count, arithmetic equation,
queue reconciliation and derived series/median/range. All 24 physical fingerprints and untimed
submission/projection/observation/worker/queue fields match v1.3.62, including observation exclusions.
Shadow/replay are exact. No tape equality, memory, full compute, numerical acceptance or held-out claim.

## Verification and accepted image

Debug/release both pass: CPU default 112/feature 128, challenger 117/ten opt-in ignored, cost 53/one
opt-in ignored, continuation 15, teleporter 12, refuge 23 and diagnostics 35/five opt-in ignored.
Strict default/feature workspace Clippy, rustfmt and repository gates pass. Standalone controller/
Driver archives match every tracked Git blob and pass strict feature Clippy plus 43/48 cost tests.
An initial Driver-package command used the primary directory and is not package evidence. Preserved
archive mtimes then exposed a stale 43-test executable; refreshing crate roots forces the correct
48-test build. The contributor guide records that safeguard. Frozen primary-checkout data is
unaffected. A broad sandboxed library attempt is interrupted and is not counted as a passing suite.

Linux passes challenger 117, cost 53, CPU feature 128, witness seven and CPU default 112. Fresh
Cargo deny and both npm HIGH/CRITICAL audits pass; three moderate API-lint tooling findings remain.
Accepted image: `sha256:750cd5f2fda5b989ff20542ea7a228a781d1536ef42f894e2c1173890fa7056a`.
Saved-config SHA: `sha256:d415acc81b7cebc0626a4c590e0ce22534ffae80e121e7ea1217ec9291e42251`.
Server SHA: `8d6259031a6b99aa11ad16d7fa6162473de9b0e64600968241896e17aaa70117`.
Independent saved-byte/config/layer checks match the daemon-scanned image. Preview health/readiness
return HTTP 200 JSON; all eleven served hashes match v1.3.62. Pinned Trivy passes zero fixable
HIGH/CRITICAL findings; the separate full scan retains 16 HIGH/one CRITICAL and zero secrets.
No weakened gate or new exception. Runtime records are in `target/cpu-service63-runtime/`.
The exact accepted image is promoted to Compose on localhost:8085 with diagnostics enabled;
its actual image/binary, both JSON endpoints and all eleven asset hashes match. The local pin is
`.local-checkpoints/runtime/compose-v1.3.63.yaml`; deployed proof is
`target/cpu-service63-deployed.json`.

Reuse unchanged v1.3.58 frontend/tooling and v1.3.56 browser/Kubernetes evidence explicitly; these are
not new runs. Live Hard70 and retained best experimental Search v1.3.55 stay unchanged. Current
priorities belong only in the [backlog](../../BACKLOG.md#single-player).
