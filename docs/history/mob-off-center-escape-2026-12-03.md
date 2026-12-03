# Off-center mob escape — 2026-12-03

The v1.3.37 escape fix covered committed escape legs but missed a pursuit interrupted between
centers. The mob began retreating, then rejected both threatened centers and could no longer
reach the center required by its escape planner.

Navigation7 evaluates both reachable leg centers with exact initial travel/residual and swept
footprint clearance. A threatened candidate must lead to a complete bounded center-based escape.
This preserves progress through future blast cells without ignoring earlier deadlines. Searches
and transit scans share the existing 8,192 allowance; navigation1–6 retain their original paths.
Private Replay43 selects navigation7 with unchanged reward1, gameplay21/rules10, generator7/pits2,
ContactV2 and CPU68/62/70. Replay42 remains the navigation6/reward1 archive.

Independent review rejected an initial hard-traversability-only shortcut: with an origin blast
in 30 ticks and destination blast in 100, retreating can die while continuing forward survives.
The accepted candidate validates the complete footprint instead of ranking raw deadlines.

## Verification and accepted image

Source candidate: `6f0efe0009e9e80540c3d2db043cb62efad406cd`; release-evidence edits are docs only.
Independent core review approved the final deadline, collision and work-budget invariants.

- RED reproduced the original second-retreat-tick freeze and the inverse +30/+100 deadline
  failure. GREEN follows 24 directional/offset traces through detonation, including offsets
  beyond the logical-cell boundary and tick 39 just before the next center. Remote/Contact,
  advanced destination deadlines, hard obstacles/fire and the CPU contact envelope also pass.
- Strict workspace Clippy, ordinary debug/release/instrumented suites pass: **2,101 core + 892
  server cases**, plus integration/doc checks. Coverage is **86,967/93,346 lines (93.17%)**.
  The expanded fixture then passes its three cases in both profiles; its first command selected
  zero cases and was corrected to `sight_chase_`. That empty selection is not counted as a pass.
- The unchanged four-million-mask case and five archived native timing fixtures retain their
  previous acceptance. No test range, floor, budget, exclusion or lint rule was weakened.
- All 48 live reference cases pass with Replay43/navigation7/reward1, exact shadow/replay,
  zero outstanding/failed planner work and maximum work 65,536. The wrapper accurately marks
  the root checkout dirty because of independent web/E2E work; all Rust, API, test, workflow
  and script inputs match the recorded candidate. Measurement ran after heavy checks stopped.
- The clean Git export excludes the independent UI slice and produces image
  `sha256:77246291e3fbf13bbfef0db7629c773fb1464b25a20af22c73f349d7f1c6848e`.
  Server SHA-256: `87093efcb24a112b8e9081f9fe01352c376230591e94d5ecf65f6bdba13afeb4`.
  The refreshed runtime passes pinned Trivy with zero fixable HIGH/CRITICAL findings.
- Every one of its nine web artifacts equals accepted v1.3.37 byte-for-byte; unchanged frontend
  acceptance and budgets are reused. Native multiplayer passes 2/2 (9.977s), lair browsers 2/2
  (33.916s), and isolated OrbStack Kubernetes native multiplayer 2/2 (10.546s), with probes,
  image/binary identity and served assets verified. No retries/skips are used.

Dependency graphs are unchanged apart from local product versions; v1.3.37 Rust/npm audit
acceptance is reused. These are local accepted-image results, not a hosted rollout or registry
publication. Arbitrary remote triggering still permits only best-effort escape.
