# Bounded learning commands — 2026-12-06

## Scope and verification

v1.3.71 adds an inactive, immutable command-program compiler. One to three segments compile to
two to four existing bridge actions, with at most one initial Bomb and an explicit final Stop.
It changes neither the ten-action learning environment nor live Hard70. Compilation is not a
safety certificate, placement claim or automatic executor.

Verified source: `402bf31131093332566cf51907a2d88553e83e78`. The shared ten-case JSON corpus binds
Python compilation to ordinary native session inputs. Tests distinguish Bomb requests from
active physical bombs, verify Stop position, cap endings at updates 1/2/4/7 and natural fuse
termination before the next declared chunk. Every session finishes with exact shadow/Replay43
verification and no outstanding queue.

- Python 3.12.14: eight new tests and all 53 isolated learning-tool tests pass.
- Native server session suite: nine tests pass in both debug and release.
- Strict workspace/all-feature/all-target Clippy, rustfmt, repository gates and diff checks pass.
- Linux: the same eight compiler tests pass on Python 3.11.2; nine native release tests pass.
  This does not claim Linux acceptance of the full optional learning dependency environment.
- Independent Python/contract and native-test reviews find no remaining actionable defects.

The initial featureless native command selected zero tests; it is retained as a discovery
failure and excluded from verification. Final formatting was followed by an exact-source
release test build before preserving the bridge executable for future tooling checks.

## Runtime acceptance

Accepted image:
`sha256:482cb7b13319d54c69c27384a689449573381dcc2480badc8860e92146176000`.
Server SHA-256: `c274f9bf276ea8dbba4aace99c0fff83a0eaf2d4ca3329613e8c3737618e261f`.
The Linux arm64 image runs as `65532:65532`. Preview verification checks a read-only filesystem,
dropped capabilities, no-new-privileges, PID limit 128 and 256 MiB memory, plus health/readiness.
All eleven served assets match both the exported image and v1.3.70 byte-for-byte.
Compose on localhost:8085 uses this exact image with CPU diagnostics enabled. Deployed image,
binary, health/readiness JSON and all eleven asset hashes match accepted artifacts; the previous
image remains available for rollback. The owned preview container and Linux test tag are removed.

Pinned Trivy's required gate passes with zero fixable HIGH/CRITICAL findings. The separate
unfiltered scan records sixteen HIGH and one CRITICAL unfixed vulnerabilities and zero secrets;
its zero command exit does not mean zero vulnerabilities.

Third-party dependency graphs, production Rust behavior, frontend, API, Kubernetes manifests and
deployment configuration are unchanged apart from local product versions. Reuse v1.3.70's
unchanged default/server, dependency, frontend/browser and Kubernetes evidence; this release
adds affected native/Linux tests and fresh image/runtime/security checks. No training, league,
held-out evaluation or live experimental-policy promotion is included.

Logs and acceptance artifacts are under `target/cpu-action-program71/` and
`target/cpu-action-program71-runtime/`. The command contract lives in the
[bridge guide](../game/cpu-learning-bridge.md#bounded-command-programs); work status belongs only
in [BACKLOG.md](../../BACKLOG.md#single-player).
