# Resource evidence assessment — 2026-12-05

## Reporting contract

v1.3.68 assesses the accepted elapsed-distribution and isolated-RSS artifacts without creating
another profiling workload. See [ADR 0051](../decisions/0051-resource-evidence-assessment.md) and
the [assessment guide](../game/cpu-resource-assessment.md). The committed
[evidence manifest](cpu-resource68-evidence.json) pins artifact digests, byte sizes, source commits,
executables and scopes. Each source/binary/machine identity remains separate.

The report distinguishes measured partial coverage, existing approved limit clauses and numerical
acceptance. It does not sum elapsed phases into CPU time, convert RSS into controller heap or
per-seat memory, or present episode averages/invocation maxima as individual decision proof.
Existing logical-work/structural clauses are preserved exactly. Elapsed/RSS/heap thresholds remain
undefined; acceptance criteria remain unapproved. No arbitrary approval/threshold flags or pass
path are introduced. Valid pending reports exit 2, invalid inputs exit 1 without publication,
and help exits 0. Publication is atomic and refuses to replace earlier evidence; inputs are unchanged.

Controller retained payload, reserved capacity, allocator usage, allocation traffic and process
RSS retain distinct meanings. Shared/native/laboratory owners and test-only layout are disclosed.
Unmeasured categories are coverage gaps, not automatically mandatory profiling projects. Existing
held-out selection/promotion gates remain; bounded development diagnosis may continue.

## Accepted offline result

Assessed source: `17c9d36b39024aa511f35e15621afaa019eb6fad`; final changes are documentation only.
Canonical output `target/cpu-resource68-assessment.json`: 3,453 bytes, SHA-256
`92a54e6dd4643cf1e643a9418febbacff01f270258d5f178e6e36cd6632c82b1`.
The invocation returns the expected exit 2 and preserves both input files byte-for-byte.
Source/tool/manifest/input bindings are retained in
`target/cpu-resource68/canonical-assessment-proof.json`.

| Evidence or requirement | Reported conclusion |
| --- | --- |
| v1.3.66 elapsed distributions | 60 episodes, 792 series; measured partial scopes, not complete CPU time |
| v1.3.67 process RSS | 60 episodes, ten case summaries; whole-process envelope, not controller heap |
| Complete controller CPU | Unmeasured |
| Selected retained controller payload | Unmeasured |
| Controller heap | Unmeasured; no per-seat/per-phase attribution |
| Retained allocations | Unmeasured |
| Allocation volume | Unmeasured |
| Individual decision-limit proof | Not established by episode aggregates; original clauses still apply |

Three pending reasons remain: acceptance criteria are not approved, numerical thresholds are not
approved, and qualifying candidate-subject resource evidence is not established. The report retains
`resourceAcceptance: pending`, `promotionEligible: false` and
`additionalProfilingMandatedByAssessment: false`. Policy names and non-timing parity do not make
these different binaries one measured subject or substitute for retained best Search evidence.

Independent design/source review accepts the contract and implementation. An additional RED
regression demonstrated Python dictionary equality accepting `65536.0` as the integer clause;
leaf-level exact-type validation fixes it without weakening limits. Nine Python test methods with
mutation subtests pass on macOS and Linux, covering digests/identities/scopes, duplicate/nonfinite
JSON, float/bool substitutions, fabricated criteria/thresholds, missing/unknown arguments, optimized
Python, deterministic output, input preservation and publication without replacement.
Independent assessment of the real accepted artifacts matches the canonical report byte-for-byte.
No new profiling capture, development league, training or held-out evaluation is performed.

## Build and deployment verification

Strict default/feature workspace Clippy, rustfmt and repository/source-size gates pass. Affected
host debug/release suites both pass: challenger 186/twelve intentional ignored, cost 82/two ignored.
These checks ran in parallel with disjoint Python work; 1,663 Rust/manifest/toolchain input hashes
are unchanged when bound to the committed source. Linux passes the same affected release groups
and nine assessment test methods. The real accepted-artifact assessment above runs on macOS;
Linux adds fixture-based CLI/parser/publication coverage rather than another game measurement.

Production image
`sha256:f1a8eb734804dd8ef95c84466d16d30b94376b0d1fbf6a84839b4562373c3561`
passes build and preview as non-root user `65532:65532`. Config-byte SHA-256:
`7a4f42103e756b22c8fe41901d9eb550b50055fe26f6d2d171c8628454147bd9`;
server SHA-256: `c30efc1783dd02d42efaca2ceb73cff9524d9632122d944a63e1a9850fbb93c0`.
The pinned image gate passes zero fixable HIGH/CRITICAL findings; the separate full scan retains
sixteen HIGH and one CRITICAL unfixed findings and zero secrets. Config/image/rootfs identities
match inspection and both scans. Actual Compose image/binary, health/readiness JSON and all eleven
served hashes match; frontend hashes also match v1.3.67. Diagnostics remain enabled on localhost:8085.
The pin is `.local-checkpoints/runtime/compose-v1.3.68.yaml`, with deployed proof in
`target/cpu-resource68-deployed.json`. Raw runtime/Linux/security evidence is under
`target/cpu-resource68-runtime/`. Owned preview, test tag and saved tar are removed; accepted image,
v1.3.67 rollback, frozen measurements and shared caches are retained.

Only local workspace package versions change in the lockfile. Unchanged default/native CPU suites
and dependency audits reuse v1.3.67's referenced evidence; frontend/tooling and browser/Kubernetes
evidence reuse v1.3.58 and v1.3.56 respectively. No gates, thresholds, floors or advisory exceptions
change. Live Hard70 and retained best Search v1.3.55 remain unchanged. Current priorities belong
only in the [backlog](../../BACKLOG.md#single-player).
