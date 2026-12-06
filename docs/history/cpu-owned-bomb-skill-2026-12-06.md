# Public owned-bomb-survival task — 2026-12-06

## Scope

The inactive `owned-bomb-survival-v1` task separates a public bomb-lifecycle witness from a
native match win. It introduces no optimizer run, trained checkpoint, trainer wiring or live
Hard70 change. The [bridge contract](../game/cpu-learning-bridge.md#inactive-owned-bomb-survival-skill)
owns its behavior; [BACKLOG.md](../../BACKLOG.md#single-player) owns work status.

A pure constant-sized observer arms on a fresh positive own-bomb count, then requires thirty
actual zero-count updates and a completed macro boundary with a living actor. A Bomb request
cancels the window; ending flags prohibit stale terminal credit. Invalid generation/clock
histories poison the witness until reset. This identifies no individual bomb and certifies
neither placement causality nor general safety.

The Gym wrapper executes six ordinary, charged programs before returning an actual observation.
It requires the native 10800-update cap, seventy-two prelude updates, a verified return pose and
the expected adjacent visible owned bomb. It retains native clock 72 separately from policy
elapsed 0. Success may finish the task while its native match remains unfinished; reset/close
must still finalize accepted-input replay. Reward offsets and macro history reuse the shared
transition helpers extracted separately in PR #423.

The fixed native check uses the preserved v1.3.71 bridge, development map 11,
simulation 101/opponent 31, and exactly four mirrored positive/negative controls. It permits no
geometry tuning, seed substitution, retries, model policy or training. A failed prelude or
positive witness stops collection and retains incomplete evidence.

## Independent observer review

The observer's twelve focused tests pass. Independent static review finds no actionable
defects in decoder domain checks, immutable facts/progress, exact generation/clock validation,
request cancellation/rearming, terminal handling or completed-boundary timing. Wrapper/native
integration is covered separately below; the observer review alone establishes none.

## Source and regression verification

Verified source: `60b8b021b2d213798f1c73abfd5f4a46ff1f5a94`.
All 117 optional Python tests pass on Python 3.12.14 in 1.633 seconds; repository, line-limit
and diff checks pass. The focused skill suite has 25 tests. Independent source review is clear.
Review corrected early/partial cap acceptance, lost failed-reset diagnostics, missing adjacent
bomb evidence, discarded actual task outputs and inexact native-loss reward validation.
Meaningful RED/GREEN logs and the full suite are retained under `target/cpu-owned-bomb74/`.

The seven new Python files remain below 400 lines each. Three focused commits separate the
observer, task wrapper, and checker/documentation. Existing trainers and checkpoint loaders
retain their original contracts. The full regression suite includes its existing scalar SGD
guard unit test; no policy optimizer step or `.learn()` call is introduced or executed.

## Native result: first positive fails; collection stopped

The single invocation uses the preserved native source
`402bf31131093332566cf51907a2d88553e83e78`, binary SHA-256
`e4be65bd709faa81056e868b1368e5979c2a3c5c7ebf3bf5febef970dfb0d4fa`.
The first intended positive control, `east-bomb-positive`, loses at native update 217 after
73 primitive exchanges/reservations. Its 72-update prelude passes: actual return pose is
approximately `(1372,1536)`, own count is 1, and adjacent cell `(2,1)` has bomb-plane value
`0.8075000047683716`. Two South programs enter target cell `(1,2)` at update 90 and finish at
96 with pose approximately `(1536,2292)`. Idle follows; count never reaches zero.

The observer grants no lifecycle success. The final natural loss produces raw reward `-1`
and discounted reward `-1` at primitive offset zero. Terminal alive/count fields remain stale;
native ending flags correctly prevent credit. Native close verifies exact shadow/Replay43
and an empty queue, with process return code 0. The parent records incomplete exit 125 in
0.14625820799847133 seconds, without timeout or a remaining process-group kill.

Only **one of four** planned cases has evidence. The two negative controls and South positive
did not run. No retry, geometry/seed sweep, map-80 preflight, training, checkpoint or held-out
evaluation follows. This is a correctly stopped negative research result, **not accepted native
task conformance**, a positive reward witness or a training/strength signal. The progress key
`accepted` denotes a structurally accepted evidence row, including its failed outcome.

Independent review verifies source/native hashes, parent/worker/progress agreement, all 73
contiguous exchanges and 13 actual policy steps. A separate stdlib-only audit reconstructs
observer state and exact rewards from public records, using the same interpreter. Retained
artifacts are under `target/cpu-owned-bomb74/measurement/`:

- Final report SHA-256: `ac2db0ccc0cd432455cd503be8238e993da31e40a67bc785abc9b80229575d38`.
- Worker result and progress hashes are recorded alongside the independent audit.

## Offline geometric diagnosis

Frozen native rules define a 320-unit half-footprint and positive-area cell overlap. At
`(1536,2292)`, the actor extends upward to 1972, overlapping row 1's bottom edge at 2048 by
approximately **76 units**. Clearing cell `(1,1)` requires `y >= 2368`; center entry into row 2
is insufficient. Turn alignment consumes the same movement budget: two nine-moving-update
programs supply 920 units, but correcting x from 1372 to 1536 consumes 164, leaving 756 South
movement. Both the first endpoint 1832 and final endpoint 2292 match the recorded public trace.

The adjacent bomb's encoded remaining fuse is approximately 145 updates; `72 + 145 = 217`
matches the loss clock. Standard blast propagation and full-footprint flame damage are consistent
with this explanation. The trace lacks flame/damage-event vectors, so it does not establish the
actual killing source or exclude another cause. No new episode is needed to calculate this
clearance limitation. Preserve the failed identity before any separately decided control design.

## Runtime acceptance

Accepted Linux arm64 image:
`sha256:4d52acdaca3977da2dcd695674ccb8e2c4503511ccfc396a05d12652ad8fe067`.
Server SHA-256: `f6d8c35efcb918bd68acf1853c6bf9eca6f8439d0cf17a30d8f6b64fb3682ceb`.
The fresh production build and hardened non-root preview pass health/readiness and all eleven
asset comparisons against v1.3.73. Pinned normative Trivy reports zero fixable HIGH/CRITICAL;
the separate full scan retains sixteen HIGH and one CRITICAL unfixed vulnerabilities and zero
secrets. Full-scan exit 0 does not mean zero vulnerabilities.

Compose on localhost:8085 uses that exact image with diagnostics enabled. Deployed image,
server bytes, health/readiness and all eleven served assets match acceptance; v1.3.73 remains
available for rollback. The owned preview, source archive and extraction containers are removed.
Logs/exported assets remain under `target/cpu-owned-bomb74-runtime/`; deployed proof is
`target/cpu-owned-bomb74-deployed.json`.

Rust behavior, APIs, frontend and third-party dependency graphs remain unchanged apart from
local product versions. Reuse v1.3.73's scoped Rust/Linux, dependency, frontend/browser and
Kubernetes evidence. New optional Python tooling is verified in its supported macOS environment;
no Linux Gymnasium/PyTorch validation is claimed. Runtime acceptance does not turn the failed
native control into accepted task conformance or authorize training.
