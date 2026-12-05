# Isolated process peak RSS — 2026-12-05

## Scope and implementation

v1.3.67 measures the whole child-process lifetime for one fixed development episode per fresh
release-test process. See [ADR 0050](../decisions/0050-isolated-process-memory.md) and the
[runner guide](../game/cpu-process-memory.md). Ordinary `league::run` disables explicit phase/update
cost collection. Existing policy behavior, reports and timing probes remain unchanged.

The scope includes startup/libtest, fixture, both controllers, engine, evaluation trace, recording
shadow/Replay43, report serialization and teardown. A fresh small interpreter helper excludes the large outer runner's baseline/report heap. Linux may
still charge the clean helper's pre-exec address-space high-water floor; retain it without subtraction.
OS high-water RSS includes allocator caching, stacks and mapped/shared pages; it neither attributes
controller heap nor distinguishes retained allocations from transient allocation volume. No startup
subtraction, seat/phase division, leak inference, cross-OS performance comparison or tail claim.

Inside each freshly executed helper, `posix_spawn` and exact-Rust-child `wait4` avoid cumulative
child accounting. The outer launcher's rusage is discarded. Raw Darwin bytes
and Linux KiB are retained with checked byte conversion. Timeouts, signals, nonzero exits, invalid
RSS and changed provenance fail the capture. Losing child ownership never signals a reused PID;
closed standard descriptors retain correct raw log redirection. A discriminating parent-pressure
regression verifies tiny-child measurements before/during/after retained then released outer heap
pressure on both supported systems; ordinary large-child/small-child history checks remain separate. Output publication is atomic and
never replaces prior evidence. Independent source review accepts the boundaries and error paths.

## Frozen capture

Measured source: `3501b065a02af7ae650401bd4b9119bce4969699`. Artifact
`target/cpu-process-memory67-measurement.json`: 23,175,958 bytes, SHA-256
`621b0762fcb303f60bb5e3ce3318f4bc1e26b3edf427208e87d6917425701d5c`.
Executable SHA-256: `36091e43e830f001d0bc608ad6f2872c5c5528821502c2465a227f115217419c`.
Provenance retains 1,658 Rust sources, nine build inputs, eleven capture/validation
scripts, the raw build log, sixty Rust logs and sixty launcher logs. Apple M5 Max, 18 logical CPUs,
arm64 macOS 27.2.1/kernel 27.2.0, 16,384-byte pages; Rust 1.99.1 and Apple Python 3.9.6. Source,
scripts, binary, baseline and all logs remain unchanged. Optimized Python and replacing prior
output are rejected. The exact child command, minimal environment and distinct launcher/Rust PIDs
are retained for every row; only the Rust child's `wait4` result supplies RSS.

The fixed ten-case schedule retains the four native and six laboratory development cases, seeds
and physical orientations from v1.3.66. One host-cache warmup pass and five alternating measured
passes launch sixty fresh children, each capped at 1,200 updates. Warmup does not warm a child's
allocator/controller state. Every child emits exactly one versioned envelope and one passing test.

All sixty episodes reach the nonterminal 1,200-update cap. These peaks do not bound longer rounds
or larger/mob/four-player scenes. The table summarizes only the five measured fresh children of
each case; all warmup and measured raw bytes are retained. There is no pooling or tail-percentile
claim, and controller pairs have different behavior/reporting workloads.

| Selector | Arena / simulation | Focal / reference | Focal seat | Median | Min–max |
| --- | --- | --- | --- | ---: | ---: |
| `native-0` | 11 / 101 | Hard70 / Standard62 | one | 15.922 MiB | 15.844–15.969 MiB |
| `native-1` | 17 / 211 | Hard70 / Standard62 | two | 16.016 MiB | 15.969–16.109 MiB |
| `native-2` | 29 / 211 | Hard70 / Standard62 | one | 16.406 MiB | 16.375–16.453 MiB |
| `native-3` | 31 / 101 | Hard70 / Standard62 | two | 15.906 MiB | 15.875–15.984 MiB |
| `laboratory-0` | 11 / 101 | Search / Hard70 | one | 15.422 MiB | 15.375–15.469 MiB |
| `laboratory-1` | 17 / 211 | Search / Hard70 | two | 14.594 MiB | 14.547–14.766 MiB |
| `laboratory-2` | 29 / 101 | Search / Reactive | one | 13.359 MiB | 13.344–13.359 MiB |
| `laboratory-3` | 31 / 211 | Search / Reactive | two | 13.312 MiB | 13.297–13.344 MiB |
| `laboratory-4` | 11 / 211 | Hard70 / Reactive | one | 15.359 MiB | 15.312–15.391 MiB |
| `laboratory-5` | 17 / 101 | Hard70 / Reactive | two | 15.297 MiB | 15.250–15.312 MiB |

Before capture, an additional diagnostic proved the Linux hazard: after the outer Python process
retained and then released 128 MiB, direct-spawn tiny-child RSS rose from about 12 MiB to about
140 MiB and stayed elevated. Darwin stayed near 12 MiB. The corrected fresh-exec helper passes a
separate retained/released 64 MiB outer-parent regression on both systems. These diagnostics are
not the game measurements; raw results remain in `target/cpu-process-memory67/`.

All explicit cost sidecars remain absent. Full untimed laboratory reports and all available native
baseline fields match the pinned v1.3.66 capture; shadow/replay, queue draining, physical
fingerprints and ordinary controller evidence remain exact. Native full-report cost-on/off parity
also has bounded Rust regression coverage. Independent data review recomputes provenance, raw
payloads, schedules, units, all sixty rows and the separate five-repetition median/min/max tables.

## Verification and release

Affected host debug/release suites both pass: challenger 186/twelve intentional ignored, cost
82/two intentional ignored. Focused Rust tests pass four/one ignored in each profile, and the full
native-0 child validates against the unmocked report contract. Strict default/feature workspace
Clippy, rustfmt, repository/source-size and diff gates pass. Linux passes the affected 186/82 release
groups. The final direct collector, isolation and contract/runner suites pass 21/7/14 on Darwin and
Linux; existing league-parser regressions pass. Independent source review accepts lifecycle,
ownership, exact-child accounting, JSON type-aware parity and scope limits.

Host/Rust/Linux and production image checks initially ran at
`2bbc24d686601a95ef0f5ca1e5222e770a9d3fe7`. The final isolation fix changes only Python tools and
documentation: exact Git-object equality proves every Rust compile input and production Docker
input unchanged. Those passing checks and image are reused; supplemental final-source Linux Python
checks exercise the changed tools and parent-pressure regression. Proof and logs are retained in
`target/cpu-process-memory67-runtime/`; no duplicate Rust/production rebuild is required.

Accepted image
`sha256:469df91b0b550d046ca4ed675407e24a29d87dde91df13a5a299ee42e6aff6cd`
passes build and preview as non-root user `65532:65532`. Config-byte SHA-256:
`54f1ec948c1b38b201c605e1e570aa08f6adde19b231a9c7bb76677e3ddddc94`;
server SHA-256: `ff789759c83d8f692850bc13ec6f19210fe15eafb5ada654606c80a9761eed0e`.
The pinned Trivy gate passes zero fixable HIGH/CRITICAL findings; the separate full scan retains
sixteen HIGH and one CRITICAL unfixed findings and zero secrets. Image/config/rootfs identities
match inspection and both scans. Actual Compose image/binary, health/readiness JSON and all eleven
served hashes match; frontend hashes also match v1.3.66. Diagnostics remain enabled on localhost:8085.
The immutable pin is `.local-checkpoints/runtime/compose-v1.3.67.yaml`; deployed proof is
`target/cpu-process-memory67-deployed.json`. Owned previews, test tag and saved tar are removed;
v1.3.66 rollback, accepted image, frozen evidence and shared caches are retained.

Unchanged default/native CPU suites and dependency audits reuse v1.3.66's referenced evidence.
Only local workspace package versions change in the lockfile. Frontend/tooling and browser/Kubernetes
evidence reuse v1.3.58 and v1.3.56 respectively; no gates, floors or advisory exceptions change.

This completes a process-memory envelope only. Controller heap, per-seat/per-phase allocation,
retained heap, allocation traffic, complete compute and numerical resource acceptance remain open.
Live Hard70, retained best Search v1.3.55 and current experimental policy behavior are unchanged.
No full-league, training, held-out evaluation or live AI promotion is performed. Current priorities
belong only in the [backlog](../../BACKLOG.md#single-player).
