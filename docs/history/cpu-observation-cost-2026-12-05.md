# Authentic observation costs — 2026-12-05

## Implementation and review

Native [PR 397](https://github.com/liveweird/grenadiers/pull/397), head
`ae77545f60b1eab89dc8785f6f24c2b9dee548aa`, merges as
`bcf370dd692ee0f605609cdfc215dea1b5cf401b`. Its companion reports use measured source
`a68e75fda80a34913676c2d49ad71ea47ebb6a3a`. Together they form v1.3.62.
See [ADR 0045](../decisions/0045-authentic-observation-cost.md).

The opt-in test ledger measures each physical controller's observation body, including early
returns and publication-time continuation renewal. It subtracts disjoint diagnostic preparation/
recording and complete native escape-output admission. Projection and submission remain separate.
Fixed scratch state adds no clocks or sample allocations when disabled; production omits the
instruments. Service-time preparation, command service and complete controller compute remain outside.

Independent review verifies unchanged control flow, exclusions and default behavior. Exact fake-clock
tests cover route/pulse diagnostics, native admission success/rejection and eligible continuation
renewals. Removing the renewal timing hook fails the authored regression: 208 exclusions versus
316 expected. Restored source passes. The current-protocol fixture executes 108 renewals per seat;
the initial older-protocol trial is rejected evidence, not coverage. Valid active zero-call phases
remain available; missing snapshots, empty/mismatched active maps and inactive-seat costs do not.

## Frozen compact measurement

Local artifact `target/cpu-observation62-measurement.json`: 507,917 bytes, SHA-256
`702567b3cb89eaa1149a49e1644e9475d0e8325d1f040ef84b2acb781d414c3e`.
Frozen executable SHA-256:
`2e7ea93984166ec4477856a5e54dedeccf561a0d655dcfa0635043226d53dfc8`.
Source/capture/raw/binary identities, 1,624 Rust files and nine build inputs are retained.
Apple M5 Max, 18 logical CPUs, arm64 macOS; Rust 1.99.1 and explicit Apple Python 3.9.6.

The unchanged four development cases run one warmup and five alternating measured passes with
fresh controllers and one isolated release-test thread. All 24 episodes reach the nonterminal
1,200-update cap. Whole-probe wall time is 1.984 seconds, including simulation, shadow/replay and
reporting; it is not controller CPU time.

| Arena / simulation / focal seat | Median running observation exclusive total |
| --- | ---: |
| 11 / 101 / one | 0.864 ms |
| 17 / 211 / two | 0.866 ms |
| 29 / 211 / one | 0.807 ms |
| 31 / 101 / two | 0.937 ms |

Each total sums both physical controllers: 800 running observation calls per episode. Setup has
one call per seat. All raw repetitions, exclusions, prior phases and dispersion remain in the
artifact; these are not per-update percentiles. Independent recomputation verifies every hash,
schema, count, arithmetic equation, queue reconciliation and derived series/median/range. All 24
fingerprints and untimed submission/projection/worker/queue fields match v1.3.61. Shadow/replay are
exact; fingerprints alone do not prove tape equality. Native-admission events are absent from this
schedule and have unit-test coverage only. Diagnostic event completeness is test-backed; the probe
checks arithmetic and repeat stability. No memory, numerical acceptance, held-out or promotion claim.

## Verification and accepted image

Debug and release both pass: CPU default 112/feature 127, challenger 112/ten opt-in ignored, cost
43/one opt-in ignored, continuation 14 and diagnostics 31/five opt-in ignored. Strict default/feature
workspace Clippy, rustfmt and repository gates pass. Standalone native contents match all 2,832 Git
blobs and pass feature Clippy plus 39 cost tests. Patched Linux runs challenger 112, cost 43, CPU
feature 127, witness seven and CPU default 112. Socket checks pass with required local-network access.

Fresh Cargo deny finds the locked pin-project-lite 0.2.17 yanked. A minimal lock-only upgrade to
0.2.19 restores the unchanged gate; the [upstream changelog](https://github.com/taiki-e/pin-project-lite/blob/main/CHANGELOG.md)
documents the corrected parsing checks. All affected Rust checks and the isolated probe are repeated
after the patch; pre-patch artifacts remain separately labeled. Both npm HIGH/CRITICAL audits pass;
three moderate API-lint tooling findings remain.

Accepted image: `sha256:bb75696e8dd5179bd17546aa7999c59619c1ff321321e7bd678de9ff3d59edfb`.
Saved-config SHA: `sha256:517bb22987d1070e6b1727afda147c0e8c5740ea84f6672fe2f274034522d2b8`.
Server SHA: `cdc6a9e824b1191d5cbab923965aabcd65acb9ed86a65832e082bce5179f5a2c`.
Independent saved-byte/config/layer checks match the exact daemon-scanned image. Preview health and
readiness return HTTP 200 JSON; all eleven served assets match v1.3.61. Pinned Trivy passes zero
fixable HIGH/CRITICAL findings; the separate full scan retains 16 HIGH/one CRITICAL and zero secrets.
No gate or exception changes. Runtime evidence is in `target/cpu-observation62-runtime/`.
The exact accepted image is promoted to Compose on localhost:8085 with CPU diagnostics enabled;
its actual image/binary, both JSON endpoints and all eleven served hashes match. The local pin is
`.local-checkpoints/runtime/compose-v1.3.62.yaml`; deployed proof is
`target/cpu-observation62-deployed.json`.
Owned source copies, archive/image exports, previews and the duplicate scan cache are removed;
frozen measurements, shared caches and accepted/rollback images are retained. The contributor
guide now names the shared scan-cache path to prevent another per-release copy.

Reuse unchanged v1.3.58 frontend/tooling and v1.3.56 browser/Kubernetes evidence explicitly; these are
not new runs. Live Hard70 and retained best experimental Search v1.3.55 stay unchanged. Current
priorities belong only in the [backlog](../../BACKLOG.md#single-player).
