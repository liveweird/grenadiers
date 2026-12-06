# Native CPU intent fixtures — 2026-12-06

## Correction and regression

The experimental `apply_three` helper sent keyboard Press events without releasing prior
directions. Re-pressing an already-held direction does not refresh its priority. An East →
South → East fixture therefore kept moving South, unlike ordinary CPU movement replacement.

Press the new direction, then release the other directions before the same native update.
Under the mailbox's single-direction invariant this matches its Press(new)/Release(old) order;
absent releases are no-ops. Keep Clear for Stop, since Clear also resets fractional movement,
pending turns and earlier manual actions in that Core input batch. Append a requested bomb
after movement inputs, preserving the existing manual ordering.

The new regression fails against the old helper on its third direction: actual `(5632, 5786)`
instead of `(5784, 5632)`. With the correction, East advances 153 units, the assisted South turn
spends those 153 centering units and advances one unit vertically, and revisited East returns
152 units along its axis. A subsequent Stop resets motion, so fresh East advances 153 units.
The test preserves one State throughout, exercises fifteen updates and checks both actors alive.

The new focused test passes, and all 167 experimental Core tests pass in debug and release,
including the six caller families: foreign escape, approach-turn admission/closed-loop, pickup
acceptance/follow-through and supported recovery. Required mutations remain outside assertions.
Strict feature/workspace/all-target Clippy, rustfmt, repository/source-size and diff checks pass.
Independent review finds no actionable defect. Linux release passes the same 167 tests.

This changes contributor verification, not the live game or AI policy. Frozen historical
artifacts retain their original source/evidence; this correction does not retroactively strengthen
old authored fixtures. Ordinary queued-driver/replay workloads use the real mailbox separately.

## v1.3.70 runtime acceptance

Verified source: `5b8728014f5a6932da9b3f1d30260c8d617a1aa1`. Final follow-up changes are documentation
only. Cargo/lock changes update only local package versions; third-party dependency and frontend
inputs are unchanged. Existing default/native server coverage and dependency evidence reuse
v1.3.69; frontend/tooling, browser and Kubernetes evidence reuse the references recorded there.
The fresh web lock audit still has three moderate API-lint findings and zero HIGH/CRITICAL;
the [upstream assessment](api-lint-advisory-2026-12-06.md) records the exact blocker.

Accepted image:
`sha256:07f318e8117e4de3ccf5ccfdbceac6b2c290b7d20713dc46d5aeba44aa0fbc6a`.
Actual exported OCI config-byte SHA-256:
`992cfbb94cc812da118f7e6a8ae808d830c4a86c5b75bed77e7b0032b4fd17d8`;
server SHA-256: `b72fa4770468206fdb889eb0a6dc265224d7053bb5a722a4b6ff6ca97967b6b2`.
The saved image index selects the inspected platform manifest and exact raw config digest.
Config fields and RootFS DiffIDs agree with inspection and both pinned Trivy scans.

The first exported config file was only the Docker-inspect Config projection; root verification
rejected that as raw-config evidence. A subsequent actual image export establishes the byte/digest
chain above. The original projection remains separately named, without claiming its hash is an
OCI config digest. No rebuild or repeated scan was needed: the scanned image remained identical.

The normative gate passes zero fixable HIGH/CRITICAL. The separate full scan exits zero and
records sixteen HIGH plus one CRITICAL unfixed findings and zero secrets; its exit status is
not a claim of no vulnerabilities. Non-root user `65532:65532`, read-only filesystem, dropped
capabilities, no-new-privileges, PID limit 128 and 256 MiB are verified in preview.

Actual Compose image/binary, diagnostics-enabled setting, health/readiness JSON and all eleven
served asset hashes match the accepted image. Assets match v1.3.69 exactly. Deployment uses
`.local-checkpoints/runtime/compose-v1.3.70.yaml`; evidence is under `target/cpu-intent70-runtime/`
and `target/cpu-intent70-deployed.json`. Accepted/rollback images and shared caches are retained.
No live experimental policy promotion, full league, training or held-out evaluation is included
in this release. Current work remains only in [BACKLOG.md](../../BACKLOG.md#single-player).
