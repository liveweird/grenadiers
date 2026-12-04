# Fair stepped learning bridge — 2026-12-04

Candidate `f5b12d6c9919e4a7efc992a9efbaff43cd9384e6` isolates the Rust learning bridge from
unfinished search and Python tooling. It is compiled only for tests with `cpu-experiments`;
the production CPU, protocol, replay and dependency inputs remain unchanged.

## Boundary and verification

A persistent local JSONL engine accepts ordinary movement/Bomb actions and returns 1,576 fair
recipient features. Exact caps of one, two or four remaining updates retain their actual final
observations. Malformed commands preserve physics; requests are bounded before allocation.
Real queued Hard70, retained shadow and accepted-input Replay43 remain authoritative.

Independent review closed bridge clock, malformed-request, bounded-input and final-observation
issues. Focused debug and release each pass 22 tests with one intentionally ignored interactive
entry point. Strict feature Clippy, formatting and repository gates pass. Distinct Linux release
feature tests also pass 22 with the same intentional ignore. The real local Python pilot and
checkpoint reloads exercised this bridge source before isolation; their results are a separate
experimental record, not a stronger live CPU.

An accidentally broader release invocation passed all 2,101 core tests and 880 server tests,
with 40 listener cases denied by the filesystem/network sandbox. All 40 exact failed cases pass
when rerun with local-listener permission; the original failure log is retained. The accidental
full run was unnecessary under local-first verification and was not repeated.

## Accepted runtime

- Image: `sha256:05c25fa5268c1a6ed5de5c40f47b974f07b65c433a08726d773b61507b2f4a08`.
- Server SHA-256: `de6902c192d711b29cb500dffef1f1a389756270764bb938ea9d9c3f875f1eeb`.
- Exact-image native multiplayer: 2/2; health and readiness pass.
- Isolated Kubernetes rollout/readiness, image and server-binary identity pass; namespace removed.
- Pinned Trivy 0.74.0 reports zero fixable HIGH/CRITICAL vulnerabilities.
- All ten served web assets equal v1.3.40. Reuse v1.3.39 frontend/browser acceptance and the
  unchanged default-policy coverage/dependency evidence referenced by v1.3.40.

Artifacts are retained locally under `target/cpu-bridge41-*`. Runtime promotion follows the
existing single-replica restart/rollback rules; source tags do not claim a hosted deployment.
