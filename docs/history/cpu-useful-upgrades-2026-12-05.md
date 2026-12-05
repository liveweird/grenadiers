# Useful-upgrade experiment — 2026-12-05

## Scope and implementation

Source `644d3a03a9bdf47b894876e98a58173aa34cf34d` tests nearest useful visible basic upgrades
before automatic rival pursuit. It reuses the unchanged policy utility predicate, ignores capped
upgrades as targets, charges actor/pickup scans before traversal and preserves deterministic
path/cell ordering. Geometry-based rival reachability remains independent of objective selection.
Scoring, safety, model scope, logical ceilings and live Hard70 are unchanged.

Independent review found no remaining source issue after the native acceptance module was
registered. Six selector tests cover all basic upgrades, caps, blocked/unreachable drops, ties,
budget refusal and the unchanged empty-pickup fast path. Two native State tests prove repeated
held-three movement/real collection and actual capped statistics. A separate completed-branch
scoring test proves all-hypotheses winning preference; it is not a native winning witness.
The State/History harness does not claim ordinary mailbox admission coverage.

## Frozen development comparison

Report: `target/cpu-league-pickup57-development.json`, 615,694,838 bytes, SHA-256
`f26ecdf3687d048c67c3b9c2550c983c714834a6ee4c5b2a3559fd9df3438130`.
Binary SHA-256: `502bb1a90748c554b58f3aeaffafa784dae5eeac77fd6d41512abc740031dd9c`.
The unchanged wrapper is `8c959d3f171e28b9032373ab9311697f881e41823c68d85dcd4eb9943d6b9c9b`.
All 1,600 Rust files and nine build inputs match pinned Git and the executable bytes verify.
The isolated release run took 138.747 seconds; heavy builds started afterward.

All 192 reports validate and the complete compact summary recomputes from raw reports.
All 96 reference-only episodes match v1.3.56 outside four typed timing fields. This is report
equivalence, not cross-version input-tape byte equality. Thirty-eight Search physical-subset
fingerprints change, forming nineteen matching pairs across simulation labels. This grouping
does not prove complete tape identity; do not treat seed labels alone as independent trials.

| Opponent | Prior Search W/D/L | Pickup-first W/D/L |
| --- | ---: | ---: |
| Hard70 | 2/28/2 | 0/30/2 |
| Standard62 | 4/28/0 | 6/26/0 |
| Reactive v2 | 4/28/0 | 2/30/0 |
| Combined | 10/84/2 | 8/86/2 |

Hard70 focal remains 30/56/10. Search pickups fall 174→172 and bombs 1,678→1,674. The outcome
changes are three case keys: a win becomes a draw against Hard70 on map17, a draw becomes
a win against Standard62 on map29, and a win becomes a draw against reactive v2 on map29.
Each repeats across simulation labels. Non-exempt stationary updates fall 69,908→68,294,
but unknown waits rise to 103,120/1,017,778 controllable updates (10.132%); longest non-exempt
stationary span remains 51. These partial metrics do not establish a universal stall improvement.

The combined map-clustered score difference versus Hard70 is −0.072917, development interval
[−0.131066, −0.014768]. Known-map evidence is exploratory. The hypothesis did not improve
the measured candidate; v1.3.55 remains the retained best, with immutable source/binary/report
preserved. Neither variant is promoted and held-out maps remain untouched.

The first strict summary recomputation used Homebrew Python 3.15.2, whereas the measurement
worktree resolved Apple Python 3.9.6. Standard-library statistics differed by one floating-point
unit in one interval endpoint. Re-running the unchanged strict inspector using the measurement's
explicit interpreter passed; no tolerance or assertion was weakened. CONTRIBUTING now records
this interpreter-identity requirement. Proofs: `target/cpu-pickup57-evidence.json`,
`cpu-pickup57-metadata.json`, and `cpu-pickup57/inspect-same-python.log`.

## Verification

Native core experimental debug/release passes 159 each. Server challenger debug/release passes
99 each, eight intentional opt-in ignores. Strict workspace feature/all-target Clippy, default
workspace check, rustfmt, executable repository checks and diff checks pass. Runtime artifact
acceptance passes on the same implementation source. Pinned Linux Rust 1.99.1 passes core
experimental 159, server challenger 99/eight ignored and finite-wait witness seven.

Accepted image: `sha256:4ec5897d659771180769508ea067042e1e0cc8f441a0266f598e929c548bba28`;
server SHA-256: `c03916e74921b645360b1a64371bd6fff7338ffac63b2e3585ff07ba12ef1ab1`.
The isolated preview returns JSON status ok/HTTP 200 for both API health and readiness. Eleven
served assets match v1.3.56. Pinned Trivy 0.74.0 reports zero fixable HIGH/CRITICAL. Independent actual
image, executable and scan RootFS checks match. Browser and Kubernetes evidence is reused from
v1.3.56 because this slice changes offline experimental goals/tests/docs/version and internal
function visibility, with no frontend, production policy, transport or deployment change; these
are not newly run v1.3.57 browser/Kubernetes tests.

Runtime logs were initially written under the worktree despite the assigned absolute paths.
They were moved with byte/hash verification to the primary checkout; the 2.3 MB duplicate was
removed. No duplicate host Cargo cache was created. Temporary preview resources were removed.
Proofs: `target/cpu-pickup57-acceptance.json`, `cpu-pickup57-identity.json` and
`cpu-pickup57-runtime/`. The retained v1.3.56 image provides rollback.

Current priorities and unresolved limits belong only in the [backlog](../../BACKLOG.md#single-player).
