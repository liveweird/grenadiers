# Cumulative Search history work — 2026-12-06

## Scope and result

The existing diagnostic maximum records one history-budget invocation, while a top-level decision
can ingest and then re-anchor after failure. Verify cumulative before/after history spending rather
than using that maximum or dividing an episode total by its decision count. No policy or limit
change is justified by the current bounded input types.

Checked Observation construction caps actors at four and bombs/flames/pickups at 195 each.
Accepted history/snapshots and history records are bounded by 32, with two continuation slots.
A retained rival-grace basis contains exactly two actors and at most four bombs. Larger prior
observations cannot become that basis. These checked-API bounds include model-unsupported inputs;
this is not a claim about arbitrary fabricated private state.

| Charged history component | Conservative maximum |
| --- | ---: |
| Accepted-snapshot comparison | 1,056 |
| Observation scan | 590 |
| History records | 32 |
| Two continuation scans | 844 |
| Rival-grace scan | 2,943 |
| Final actor/bomb scan | 199 |
| Complete ingestion | 5,664 |
| Additional reset anchor | 32 |
| Top-level decision | 5,696 |

These maxima need not be simultaneously reachable. Failed charges add nothing; early returns
reduce spending. Initialization/world/stale branches anchor without ingestion. The bound is below
the unchanged 8,192-unit history allowance. It covers the existing charged-unit counters, not a
proof that every operation is adequately charged, complete CPU time, memory or numerical resource
acceptance. The original maximum-invocation diagnostic remains unchanged.

## Executed regressions

Four test methods cover five reset/recovery/boundary paths and their normal-ingestion setup.
Each helper snapshots cumulative history work before/after an actual top-level `decide`, uses
checked subtraction and asserts the delta is within the unchanged `HISTORY_WORK_LIMIT`.

| Decision path | Observed charged history delta |
| --- | ---: |
| Bootstrap with 32 retained Stop admissions | 32 |
| New physical world with retained admissions | 32 |
| Normal clear-observation ingestion | 1,063 |
| Repeated/stale observation reset | 32 |
| Missing-overlap chronology recovery plus re-anchor | 1,088 |
| Maximum validated collection fixture | 3,225 |

Recovery replaces retained admissions 1–32 with 33–64. Ingestion spends 1,056 and the recovery
anchor spends 32; cumulative history/combined work after bootstrap and recovery is 1,120, while
the existing maximum-invocation field is 1,056. Planning work/decisions and work exhaustion are
zero, the expected reset/failure counters each increment once, and the proposal is Stop.

The dense fixture passes checked v10 construction with four actors and `ARENA_CELL_COUNT`
bombs/flames/pickups. Geometry/counts use the public arena constants; the exact 3,225 expectation
is frozen so a changed cap forces review. History ingestion succeeds. A mutation expecting 3,224
fails the actual decision test, then the restored suite passes four/four in debug and release.
The initial wrong filter selected zero tests; only corrected nonzero four-test runs are acceptance
evidence. The universal 5,696 bound is independently source-derived; these executed examples do
not establish simultaneous reachability of all maximum components.

The recovery fixture is deliberately authored to exercise missing accepted-history overlap;
it is not evidence that the ordinary publication cadence produces this gap. The dense fixture
is validation-adversarial and uses public checked construction; it is not a physically reproduced
arena state. Preserve those distinctions when reusing the tests.

## Verification and release

Verified source: `23d70a8c09a7ae9eb0ea1425e9df555654b49233`; final changes are documentation only,
including the release-date correction after local midnight. Independent review accepts the charge
proof, checked fixtures, cumulative/invocation distinction, mutation proof and test-only registration.
Strict default/feature workspace Clippy, rustfmt and repository/source-size gates pass. Affected
host debug/release suites both pass: challenger 190/twelve intentional ignored, cost 82/two ignored.
Linux passes the same affected release groups. Source changes are the test module, registration
and local workspace version metadata; no limits, counters or policy functions change.

Accepted production image
`sha256:a49994a21c21710049cbe7935daef611fd1e17ca7d6e01970c41e728f1541463`
passes build and preview as non-root user `65532:65532`. Config-byte SHA-256:
`2a53c9cac4aa5365c200674a9ef815ae9e3ae331878b8b6d1707a04a073c22bc`;
server SHA-256: `5112f0c88f481c9c76f2510ad64a529f72e8a7034cd8959a312cb1bf8f5f6ca2`.
The required pinned scan passes zero fixable HIGH/CRITICAL findings; the full scan retains sixteen
HIGH and one CRITICAL unfixed findings and zero secrets. Config/image/rootfs identities match
inspection and both scans. Actual Compose image/binary, health/readiness JSON and all eleven asset
hashes match the accepted image; frontend hashes also match v1.3.68. Diagnostics are enabled on
localhost:8085. The pin is `.local-checkpoints/runtime/compose-v1.3.69.yaml`, and deployed proof is
`target/cpu-history69-deployed.json`. Raw host evidence is in `target/cpu-history69/`; Linux/runtime/
security evidence is in `target/cpu-history69-runtime/`. Owned preview, test tag and saved tar are
removed; v1.3.68 rollback, accepted image, frozen measurements and shared caches are retained.

Unchanged Python/resource-assessment tests and accepted captures reuse v1.3.68 evidence. Default/
native CPU suites and dependency audits reuse its referenced evidence; frontend/tooling and browser/
Kubernetes evidence reuse v1.3.58 and v1.3.56 respectively. No gates, thresholds, floors or advisory
exceptions change. Numerical resource acceptance remains pending.

Only test code, its registration and local release metadata change; policy behavior and existing
resource captures remain unchanged. Live Hard70 and retained best Search v1.3.55 are preserved.
No new profiling capture, development league, training or held-out evaluation is performed.
Current priorities belong only in the [backlog](../../BACKLOG.md#single-player).
