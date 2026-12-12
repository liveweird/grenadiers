# Inactive Program12 pilot runner — 2026-12-12

The runner implements the [bounded pilot design](../game/cpu-program12-pilot.md) around the
[verified native factory and scheduler](cpu-native-integration-2026-12-12.md). It evaluates
each map-11 prelude directly with a fresh engine. The training collector shares the same
primitive budget and alternates map-80 tasks through the maintained vector environment.
Training finalization precedes post-evaluation. A saturated or censored baseline stops
before optimization.

The maintained collector test completes two batches with a fake optimizer. The early stop
retains all 128 buffer additions and the 16 first-rollout optimizer steps. The failed-autoreset
fixture retains 31 reservations, 30 successful exchanges and 90 native updates with zero
delivered transitions. The parent checks episode IDs, terminal observation hashes, phase
counters and the staged checkpoint and sidecar hashes before accepting a candidate. The
deadline starts before preparation and uses both clocks, with a two-second worker cleanup
reserve within the 120-second limit.

## Verification

- Tested source `07c3bd83409498eccf8311246cb6c3c04e07e04e`. All 198 optional Python
  tests pass on Python 3.12.14. The repository and diff gates pass. Independent review
  covered phase wiring, native accounting, optimizer boundaries, deadline and provenance.
- Tests use fake engines and optimizer calls, including when driving the pinned
  Stable-Baselines3 2.9.2 rollout collector. The native training pilot awaits its own
  execution decision and acknowledgment of the [historical budget evidence](cpu-learning-budget-2026-12-06.md).
- Frozen inputs are in `target/cpu-program12-pilot82/pilot-manifest.json` with SHA-256
  `6d8aae0770abfe2dda7271b6ba56c1bf2d41063c11c15c9122ae765dce77bf62`.
  The freeze validates prerequisites and records source, runtime and bridge identity.

## Linux runtime verification

The Linux arm64 production build and hardened Compose preview passed. Image
`sha256:07391ebe4d0af1253638c6df66b0e80efd30d6774e151746ecb5ab36a10e0d3e`
ran server SHA-256 `360be49330ffeca7c599cf4e134fff18d191ea914b28265275c1d70dfff8facf`.
Health and readiness passed. All 11 web assets matched the previously verified bytes,
and two Chromium contexts completed independent WebSocket round trips. Pinned Trivy with the
current local advisory database found zero fixable HIGH or CRITICAL vulnerabilities.

The product-side diff changes local Cargo package versions. The previous Linux unit and
doctest results and game, dependency and Kubernetes verification cover the unchanged inputs.
Build, preview, scan and check logs are in `target/cpu-program12-pilot82-runtime/`.
