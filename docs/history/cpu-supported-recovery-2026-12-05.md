# Supported hazard recovery — 2026-12-05

Candidate `1ce3aa531406acd68a4f2da8c7eb2d6d0c00696d` completes the disabled occupied-board
model/recovery milestone. It does not replace live Hard70 or establish playing-strength acceptance.
The [earlier safety correction](cpu-own-bomb-safety-2026-12-05.md) records the first comparison.

## Recovery corrections

Supported recovery reuses the already admitted stationary scenario. Continuation renewal makes
the same exact-first choice; only an unsupported scene enters the general uncertain forecast.
Work exhaustion propagates. This avoids treating a supported stationary bomb as possibly
occupying the actor's current cell and refusing every escape.

When straight and adjacent-cell turns fail, recovery may align toward the current cell center
before turning either way. Exact speed/residual, three-update cadence, turn tolerance and
full motion/hazard checks constrain those candidates. Existing successful routes retain priority.
Recovery retains nominal terminal snapshots but validates own survival through its declared
hazard retirement. That boundary still uses the existing earliest-hazard anchor.

The map-43 regression needs nine North updates to align, then a lateral turn. Tests preserve the
same admitted continuation at executions 7090, 7093, 7096, 7099 and 7102, spanning the actual turn,
and physically survive beyond flame expiry. An upgraded-speed case selects cadence six instead
of nine. Additional regressions reject later own deaths hidden behind predicted rival wins.
Independent review found no remaining actionable defects after closing the turn-retention test gap.

## Frozen comparison

The same 128-episode development matrix has 64 paired cases, complete terminal coverage and
exact shadow/replay throughout. Search scores 6 wins/56 draws/2 losses (0.531250), compared with
Hard70's 10/46/8 (0.515625). The paired difference is +0.015625; the eight-map 95% interval is
[−0.087956810, 0.119206810]. Search places 1,026 bombs and collects 126 pickups; Hard70 places
1,478 and collects 444. These totals do not establish normalized activity or resource parity.

Both former map-43 losses become timeout draws at 10,800 updates, fingerprint `4d8df48c88e5c837`.
The two remaining losses repeat the same map-37 trajectory under both simulation streams:
6,874 updates, fingerprint `7c73a534197daed6`. The best retained 75-test source still has the
higher measured score, 0.562500. Cold held-out maps remain untouched.

Independent streaming validation recomputes all results, pairings and interval, verifies all
1,536 Rust hashes against the immutable commit, and matches the frozen executable/report hashes.
All 64 Hard70-focal episodes remain identical after excluding wall-clock timing. The 54 distinct
physical fingerprints are reported without counting duplicated seed labels as independence.

- Full report: `target/cpu-league-recovery48-development.json`, SHA-256
  `91cbd4faa3d028326379d9470de2ec94a99fbae83a8d1f87246bb36de6c65805`.
- Compact statistics: `target/cpu-league-recovery48-development-summary.json`.
- Executable SHA-256: `6d7e5260496c88b79402deebb10485522bfd4ab071ff0c2113f6d44868414624`.
- Full comparison elapsed: 98.408 seconds. Timings have the previously disclosed unequal scopes.

## Residual tactical limitation

The map-37 public arena at tick 6897 reveals a bottom corridor whose movement exits are blocked
after the rival plants at `(13,11)`. Ordinary recovery alone cannot establish a safe route.
This does not prove death unavoidable under the full action set: a shielding counter-bomb and
a longer escape are a separate engine-oracle experiment. Version 1.3.48 retains its 60-update
planting vocabulary and canonical-deadline guard. No shielding tactic or new live difficulty is
claimed. Public-board capture and its temporary, removed logging delta remain under
`target/cpu-map37-public-arena-*`.

## Release acceptance

- Native core debug/release: 2,210 passed, two intentional ignores, each; strict workspace feature
  Clippy, rustfmt, repository and source-size checks pass. Server challenger: 37 passed/seven
  opt-in ignores in both profiles. Final test-only strengthening also passes focused checks.
- Distinct Linux/arm64 release: 99 experimental tests, 10 occupied-forecast tests and 37 server
  tests pass; seven server measurements remain intentionally opt-in.
- Accepted default image:
  `sha256:52d0ab004759eb2467c2e672485d9b81907a6f032724903fc3ecfc843d5e03a6`.
- Server SHA-256: `0cac3541ecea3264df5df36a376514e225b189298cf9d567059469a7279fd89d`;
  it equals the previous default 1.3.48 candidate. Ten served assets equal released v1.3.47.
- Exact-image native multiplayer: two passed, no skips/flakes; health/readiness return 200.
  Local Kubernetes reaches Ready with that exact image and binary, zero restarts, and configured
  startup/liveness/readiness probes.
- Pinned Trivy 0.74 reports zero fixable HIGH/CRITICAL findings on the exact image export.
  Unchanged frontend/default-policy/dependency evidence is reused; no complete duplicate CI wait.

Artifacts: `target/cpu-recovery48-*`, `target/cpu-supported-recovery48-*`. Task-owned preview,
namespace, verification tag and scan export are removed. The production image is retained for
deployment. Distribution is source plus locally accepted image; no hosted deployment is claimed.
