# Mob escape and kill rewards — 2026-12-03

The reported navigation5 regression came from conflicting stages: the timed planner approved a
route across future blast cells, then the off-center movement guard rejected that same hazard
footprint and reversed. Physical mobs oscillated until detonation. Any moving, Remote or Contact
bomb also disabled precise timing globally, leaving the old adjacent-safe-cell fallback unable
to traverse a multi-cell danger corridor.

## Implementation and compatibility

- Navigation6 keeps sight-only pursuit/patrol and introduces private per-leg escape commitments.
  New hard obstructions or earlier destination blast deadlines invalidate them; unchanged escape
  corridors remain traversable. Unknown timing uses bounded current-geometry best effort.
- The existing 8,192 allowance reserves up to 1,958 movement-search units before hazard projection.
  Reservation/reclamation never creates extra work. Navigation1–5 retain their original paths.
- Every actual mob removal creates one seeded, weighted capacity/range/speed reward. The base
  weights are 40×capacity-multiplier : 40 : 20. The bounded sampler falls back to capacity on
  rejection exhaustion, and placement retries never draw again. Disabled rewards consume no RNG.
- Drops are placed once at tick end, after collection and newborn processing: Pending under
  active flame, Exposed otherwise. Legal death cells win; existing pickups, bombs, Oil and pits
  cause deterministic nearby placement. Full boards retain a FIFO obligation instead of dropping
  or overwriting it. The two-lair/minimum-delay/fixed-round bounds allow at most 72 ordinary births
  and reward obligations per round.
- Private Replay42 binds navigation6/rewards1 with gameplay21/rules10, generator7/pit-layout2,
  ContactV2 and unchanged Easy68/Standard62/Hard70. All earlier replays retain disabled rewards;
  Replay41 remains navigation5. Production recording/export remains disabled.
- Snapshot and personal-admission binding receive the expected reward policy from the runtime,
  rather than trusting captured facts. Historical APIs stay default-disabled; explicit v21 APIs
  admit the new policy. No wire fields, controls, sprites or CPU observation privileges changed.

## Verification

Implementation candidate: `78563e2941d53d3bd3d3e7f345d8ec631703d8af`. Candidate
`b0047825118bf18f950e38e9e2be0875ec8ec56a` additionally corrects measurement identity metadata;
its new clean-source measurement and container acceptance are recorded below.
Independent core and runtime reviewers approved the scoped fixes after their findings were resolved.

- Physical RED/GREEN cases cover timed corridors, Remote/Contact/mixed threats, exhausted hazard
  projection, new hard obstacles and advanced mid-leg blast deadlines. A two-deadline fixture
  proves retreat on tick 2 and survival through tick 50; raw deadline ordering was insufficient.
- Actual fire/explosion, raised-pit and natural newborn/death cases validate reward creation,
  flame protection, exposure, collection, deferred placement, duplicate death, weights,
  deterministic draws and complete-tick rollback. Changed exposed pickups invalidate CPU forecasts.
- The existing conservative mob-contact envelope contains two real navigation6 traces through
  bomb escape/patrol over 120 ticks. No hidden target, commitment or reward queue enters observation.
- Binding-policy RED/GREEN rejects mismatched captured/runtime policies. A running
  `prepare_resume` → prepared personal `encode` case fails with the missing policy handoff and
  passes with it. Replay42 checks preserve profiles through settings, later rounds and rematch.
- Strict all-target workspace Clippy, debug, release and instrumented ordinary tests pass:
  **2,095 core + 888 server cases per profile**, plus integration/doc checks. Coverage is
  **86,488/92,825 lines, 93.17%**, above the unchanged 90% floor.
- The unchanged four-million-mask case is rules5 without lairs; the five native timing fixtures
  select archived navigation/disabled rewards. Their prior acceptance is reused instead of three
  redundant cohorts. They remain enabled; no mask range, exclusion, lint rule, floor or budget
  was weakened. Existing ignored cases retain their original status.

This change does not promise survival against arbitrary remote triggering or guarantee that a
capped upgrade increases a player's inventory. Rewards are guaranteed to be created, not to remain
indestructible after exposure. Human playtesting remains authoritative for difficulty and fun.

## Runtime candidate

The clean-source 48-case live reference matrix passes with Replay42/navigation6/rewards1,
exact shadow and accepted-input replay, no outstanding/failed planner work, and maximum work
65,536 within the unchanged allowance. The 19,664 planner samples have p50 0.120ms,
p95 1.209ms and p99 1.814ms on the native macOS host. These scripted reference arenas are
regression measurements, not a claim about human-level strength; physical mob escape and
reward cases supply the feature-specific evidence above. An initial run emitted stale identity
labels; the corrected run completes through the standard resource-measurement wrapper.

Candidate `b0047825118bf18f950e38e9e2be0875ec8ec56a` produces image
`sha256:0276d761ae0d0e14ac7bcecb73a68eaba87d0e1e85d7d7231bf06e04851f418b`, with
server binary SHA-256 `23213bb13b6c9fb01347052b8a382a1cd897f1cff004174c36c6239b15102d49`.
The runtime layer was refreshed; pinned Trivy 0.74.0 reports zero fixable HIGH/CRITICAL findings.
Cargo deny and both npm audits pass with zero npm vulnerabilities. Repository checks pass.

All nine container web files are byte-identical to accepted v1.3.35. The unchanged 7,448-case
frontend acceptance and compressed budgets (399,832/400,000 JS; 17,524/20,000 CSS bytes) are
reused. The new image passes two native multiplayer/room scenarios in 9.813s and both seeded
lair browser scenarios in 33.369s, without retries/skips. Actual desktop and Polish 320px
captures were inspected; movement, one mob per lair, reconnect, rematch and disabled arrays pass.

Kubernetes on OrbStack passes probes, exact image/binary identity and both native multiplayer
scenarios (2/2, 10.3s). An initial isolated-preview attempt used the production origin allowlist
with port18286 and was correctly denied before session issuance. Setting only that namespace's
allowlist to its test origin resolves the configuration error; both reports are retained locally.

Compose localhost:8085 now runs the same accepted v1.3.37 image without seed mounts, with CPU
diagnostics enabled. Health/readiness, binary identity and both served bundles pass. v1.3.35's
immutable image and Compose override are retained for rollback. Temporary test containers,
Kubernetes namespace and reward worktree are removed after acceptance. No hosted rollout or
image registry publication is claimed.
