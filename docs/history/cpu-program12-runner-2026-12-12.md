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
  Stable-Baselines3 2.9.2 rollout collector. The native training pilot required
  separate approval and acknowledgment of the [historical budget evidence](cpu-learning-budget-2026-12-06.md).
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

## First launch and interpreter path correction

The approved launch stopped during worker identity verification after 2.522 seconds.
The freeze recorded the virtual environment path with `..` segments. The spawned Python
reported the same interpreter with those segments removed. Verification rejected the
different path spelling before creating an engine or starting baseline evaluation.
The launch consumed zero primitive reservations and zero optimizer steps.

The spent attempt remains in `target/cpu-program12-pilot82/`. Its result SHA-256 is
`080ee2330ceea733cf4786f439cb57ee0b977fe465269079c2de0ec3fdc7e610`.
The original manifest and worker log are retained with it.

The shared runtime identity canonicalizes the interpreter's parent directory while
retaining its virtual environment executable. The regression reproduces the mismatch and
verifies that both path spellings produce the same identity. All 199 Python tests and the
repository gate passed. A supervised read-only child independently verified the corrected
manifest. Before the approved launch, `target/cpu-program12-pilot82-pathfix/` contained
only the manifest with SHA-256 `8186f3139c0506ebbe605bc3195e8b7316a8bbe7c893ab3beb6abf9d96eefe8b`.

## Corrected one-seed trial

The corrected attempt completed on source `f762c639217cb8a32e8115b6523eb8cfdd530279`
in 4.236 seconds total. With policy seed 1001, both deterministic map-11 baseline cases
ended in native losses. After collection on map 80, only the south-bomb case succeeded.

| Map-11 prelude | Baseline | Post-evaluation |
| --- | --- | --- |
| East bomb | Loss at 217 updates | Loss at 217 updates |
| South bomb | Loss at 217 updates | Success at 252 updates |

Both post-evaluation cases requested the same east-then-south turn on every policy
decision. The south case's improvement establishes a single fixture outcome. The
trial required success on both preludes for a positive result, so the parent recorded
`noSignal` and accepted no checkpoint.

Neither prelude supplied positive exposure in stochastic collection. The planned stop
kept both 64-transition buffers and stopped before the second optimizer call. The first
call completed all 16 optimizer steps it attempted. The two evaluation phases and
collection consumed 986 of 8,192 primitive reservations, each with a successful exchange,
for 2,938 native updates. The factory verified clean finalization of all 12 children
across the three phases. The supervisor accepted the run within the 120-second limit.

Independent verification recomputed the phase counts and the manifest, worker and
progress hashes. The local worker report SHA-256 is
`5b73cb47f236f715cce13a78e45e74b7893c64ac2ab5ae99a1e5442a8c27de9b`.
The result SHA-256 is `5d9af5e337e21324c71f5a0adbc34e819b568d34bd54427c5c284d128cf9837d`.
