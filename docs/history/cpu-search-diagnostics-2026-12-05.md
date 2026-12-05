# Search diagnostics acceptance — 2026-12-05

## Scope and correctness

Source `bd909146523c182684be851e2051518ad99c0c04` adds immutable selected-program, bomb,
command-phase and renewal DTOs. Capture the returned candidate, not the last attempted candidate;
preserve renewal results if another program replaces the continuation. No-plan clears selection.
Unbound plain plants retain known owner, planned birth and requested fuse while cell, range and
expected detonation remain unknown. Bound/observed/retained provenance uses only established facts.

Independent review caught an arbitrary first-branch geometry assumption; nullable geometry and
a divergent-branch regression corrected it without adding scans, work or policy guards. Typed
formatting and counters run after sidecar timing capture; core DTO construction remains timed.
Detailed records are opt-in and bounded to 80. Schema 3 validates exact counter partitions,
publication denominators and omission from other policies, including explicit null rejection.

## Frozen parity

`target/cpu-league-search53-development.json` is 610,819,907 bytes, SHA-256
`db6811ead191ad50115111bf599eb18ecec7aaf12a0f70cd9764808c45ef60e9`.
Binary SHA-256 is `88d2f5d65695eada2607c5a15064e4004e8204d3f39feb276506f33348a3eb63`;
wrapper SHA-256 is `f09c9ee48de4186f647be21535e24cbfcaa50d9125a10561db8065c8d0bce8ee`.
All 1,568 Rust files and eight build inputs match immutable Git. Reactive-v2 policy hashes are
unchanged. The run took 133.510 seconds with heavy builds deferred until completion.

All 192 reports are projected-equivalent to frozen v1.3.52. Remove only the new validated
`searchProgramDiagnostics` from the actual Search focal side, then normalize only
`controllerTimeNanos` and `timeNanos`. Every remaining key, order and value matches, including
logical work, RNG, action counts, schedules, outcomes and physical fingerprints. This does not
claim cross-version input-tape byte equality. Each run separately passes exact shadow/Replay43,
privacy, paired cadence and queue accounting. Outcomes remain Search 10/82/4 versus Hard70 30/56/10.
Held-out maps 160–191 were not run.

## Observed diagnostic coverage

The 96 Search reports cover 333,334 core-bearing decisions:

| Diagnostic | Count |
| --- | ---: |
| Projected move selected | 152,710 |
| Fresh plant selected | 1,632 |
| Observed recovery selected | 31,272 |
| Retained escape selected | 117,874 |
| No selection | 29,846 |
| Renewal attempted / refused | 138,610 / 20,076 |
| Command root / turn / stop-tail | 246,124 / 7,804 / 49,560 |
| Bound early-detonation predictions | 28,838 |

No-selection is 8.954% of decisions; renewal refusal is 14.484% of attempts. Unknown phase
equals no-selection, so every selected program has a phase in this dataset. Prediction counts
are repeated decision snapshots, not unique bombs, observed chains or causes. Command phases
do not establish physical assisted-turn completion. The ordinary development run captures zero
opt-in detailed rows; cumulative counters cannot establish per-case causes or universal stalls.

Evidence: `target/cpu-search53-parity.json` and `target/cpu-search53-diagnostics-summary.json`.
These are engineering observations, not playing-strength improvement or promotion evidence.

## Runtime acceptance

Native core experimental debug/release 132 each and server 64/7 each pass; Linux repeats those
distinct platform checks. Strict workspace feature Clippy, rustfmt, repository/source-size,
diff and Python regressions pass. Independent core, server, contract and corrective review is
clear. Unchanged default policy, physics, frontend, API/assets and external dependencies reuse
applicable v1.3.52 evidence.

Accepted Linux/arm64 image:
`sha256:e5c1352675cb21b48356a26171ac42b33aa0fe29673892d5d80765091a64f72b`;
server SHA-256 `aef7fa347ef5d22f18059e33daaddc4fd3e2e43c266398f3fd7db5814414fb3d`.
Native multiplayer 2/2, health/readiness 200, isolated Kubernetes Ready 1/1 / restarts 0, eleven
unchanged assets and pinned Trivy 0.74.0 with zero HIGH/CRITICAL findings pass. Actual image
RootFS and exported config match the scan. Temporary resources/export were removed; accepted 53
and rollback 52 images remain. Proofs: `target/cpu-search53-acceptance.json` and
`target/cpu-search53-identity.json`.

Live Hard70 is unchanged. Wait/stall coverage, bounded death witnesses, complete resource
measurement and cold held-out promotion remain distinct; no resource parity or human acceptance
is claimed.
