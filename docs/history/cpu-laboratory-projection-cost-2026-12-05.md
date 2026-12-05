# Laboratory recipient-projection cost — 2026-12-05

## Implementation and review

v1.3.64 measures candidate `51618c587e41cbae111619733b0e36afa6ee7863`.
See [ADR 0047](../decisions/0047-laboratory-projection-cost.md).
The optional direct report DTO reuses `PhaseProjectionCost`; it adds no second lifecycle ledger.
Only raw v21 calls destined for actually constructed Search/Reactive sides are timed. Lookup,
error formatting, evaluation-only companion views, decisions and native projections stay outside.
Both eager projections retain their order, including failure before the second eligible recipient.
Setup is zero; update-zero projections belong to running. Protocol success does not claim delivery.

Independent source review accepts the boundaries, eligibility, disabled path, serialization and
parity. Tests cover exact success/error closure, backwards clocks, accumulated-time saturation,
real wrong-round protocol failures with both or only the second seat eligible, zero work, cadence
and physical identities. Search/Hard70, Search/Standard62, Search/Reactive and Hard70/Reactive have
both orientations covered. Existing parity normalization is reused; no byte-level tape capture
is claimed. Production excludes the enclosing test-only experimental league.

## Frozen measurements

Artifact `target/cpu-lab-projection64-measurement.json`: 12,524,804 bytes, SHA-256
`67c2ac0d42982f3a6bac678fe0f096c211b464cb18aae184e20a2007f239b951`.
Executable SHA-256: `28eafda9a99b00364bd9e403a47e81265e3a98f13c27588455b46f00489db338`.
Provenance retains 1,634 Rust sources, nine build inputs, eight capture/validation scripts and both
raw logs. Apple M5 Max, 18 logical CPUs, arm64 macOS; Rust 1.99.1 and Apple Python 3.9.6.
The first sandbox capture could not read the CPU model; it remains under `pre-hardware/`.
The accepted isolated recapture includes that hardware identity. Optimized Python is explicitly
rejected before validation; twenty mutation cases exercise the capture checks.

Six declared development cases use one warmup and five alternating measured passes, fresh
controllers, cap 1,200 and one release-test thread. All 36 episodes reach the nonterminal cap.
Each eligible physical seat has zero setup work and 400 successful running projections, matching
its decisions and schedule entries. Whole-probe wall time is 3.566 seconds, including simulation,
shadow/replay and reporting; it is not controller CPU time.

| Pair / focal seat | Arena / simulation | Search median | Reactive median |
| --- | --- | ---: | ---: |
| Search / Hard70, one | 11 / 101 | 1.189 ms | — |
| Search / Hard70, two | 17 / 211 | 1.107 ms | — |
| Search / Reactive, one | 29 / 101 | 1.048 ms | 0.976 ms |
| Search / Reactive, two | 31 / 211 | 1.152 ms | 1.189 ms |
| Hard70 / Reactive, one | 11 / 211 | — | 1.135 ms |
| Hard70 / Reactive, two | 17 / 101 | — | 1.145 ms |

These are per-seat episode totals over 400 projections; all five samples and ranges are retained,
not per-update percentiles. Failure and unused-recipient accounting have test coverage, rather
than failed samples in this successful compact schedule. Complete untimed reports repeat exactly.
The unchanged authentic v5 probe additionally runs 24 episodes from the same frozen executable;
all previous untimed fields and physical fingerprints match the pinned v1.3.63 artifact.
Independent data review verifies every source/script/binary/raw hash, schema, counter and physical
identity, and rebuilds all raw series and statistics for both probes with exact equality.

## Verification and limits

Affected debug/release suites both pass: challenger 127/eleven intentional ignored, cost 63/two
intentional ignored. Both compact probes are executed separately. Strict default/feature workspace
Clippy, rustfmt and repository gates pass. Unchanged default CPU/native-controller suites and
dependency audits reuse v1.3.63 evidence; lock changes only update the two local package versions.
Three moderate API-lint tooling advisories remain. Frontend/tooling and browser/Kubernetes evidence
reuse the unchanged v1.3.58 and v1.3.56 records respectively; these are not new runs.

Linux passes challenger 127/eleven intentional ignored and cost 63/two intentional ignored.
Production image `sha256:8b18eafb309da1f90b6704279a2e2d85c29fa3110d64403f546ec337b4de40d2`
passes build and preview checks as non-root user `65532:65532`. Config-byte SHA-256:
`ba29eb0004f3f836d0fb144b344469fdd0681061f1f47b063480c4ae61827438`;
server SHA-256: `876247605132b1dd6d383211d8b6e2f6321be7e99757cee383468fd32dd5a89d`.
Saved configuration, RootFS layers and both pinned Trivy reports match that image. The existing
gate passes with zero fixable HIGH/CRITICAL findings; the separate full scan retains 16 HIGH,
one CRITICAL and zero secrets. No gate or advisory exception changes.

The exact accepted image is promoted to Compose on localhost:8085 with diagnostics enabled;
actual image/binary, health/readiness JSON and all eleven asset hashes match. The local pin is
`.local-checkpoints/runtime/compose-v1.3.64.yaml`; proof is
`target/cpu-lab-projection64-deployed.json`. Raw runtime/security records remain under
`target/cpu-lab-projection64-runtime/`. Owned preview, test tag and saved tar are removed;
accepted image, v1.3.63 rollback, frozen evidence and shared caches are retained.

This measures the current experimental Search source, not the separately retained v1.3.55
executable. Live Hard70, the best measured Search and policy behavior remain unchanged. No full
compute, CPU time, memory, resource parity, numerical acceptance or promotion claim; no full league
or held-out evaluation. Current priorities belong only in the [backlog](../../BACKLOG.md#single-player).
