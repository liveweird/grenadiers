# Expanded match view — 2026-12-02

Active matches use the available window instead of retaining the lobby sidebar. The Match panel
contains the roster, settings, readiness/rematch and leave actions; own inventory and effect
timers remain beside the arena. Mobile scores reserve their own row so they cannot obscure the
upper players. Desktop scores occupy the surrounding frame. The camera fits the complete tray,
including the existing round transitions, without changing its 55-degree elevation.

Room/round and recovery changes close transient panels without remounting the arena. The
keyboard-controls dialog separately resets unfinished key capture. Authoritative round/match
outcomes and recovery alerts remain outside the closed drawer.

## Verification

- The default 28-case browser corpus passes across the broad run (19 accepted cases) and
  focused reruns of the nine remaining cases after helper corrections. This includes all board/
  controller combinations, rendered duels, CPU progress, reconnect/rematch, settings, turning,
  accessibility and viewport checks. Failed attempts remain in the local logs; timeouts and
  assertions were not relaxed. Final viewport checks cover the last score-marker CSS change.

- Source review addressed stale panel state, hidden recovery/outcome messages, renderer remounts,
  abandoned key capture and mobile layout/score identity issues. Source limits and locale parity
  are unchanged. Final application source is `7c1a55cf1a38c9201698e346e18d12afafb47387`.
- Frontend acceptance retains every case: 7,441 cases in 174 files under shuffled coverage,
  plus seven isolated generator cases. Coverage: 95.54% lines, 92.58% statements, 88.95% branches,
  91.85% functions. Existing thresholds remain unchanged. The final CSS-only corrections are
  checked in the production browser rather than repeating the unrelated unit corpus.
- Production bundle: JavaScript 399,834/400,000 compressed bytes, CSS 17,522/20,000.
  Web/E2E lint, types, unused-code checks, generated contracts, scenario mappings and repository
  checks pass. Native dependency audits pass the HIGH policy; known moderate advisories stay in
  the backlog. The pinned image scan reports zero fixable HIGH/CRITICAL vulnerabilities.
- Final image: `sha256:bd00228a0f4344733eb24724207c724d3b65ec969e73d22e4ce629fdf4e1baf1`.
  It was accepted in the isolated Docker preview on port 18285 and local OrbStack namespace
  `grenadiers-check-v134`. Kubernetes startup/readiness/liveness, restricted non-root UID65532,
  read-only filesystem, single-owner strategy, UI/assets and two real-socket scenarios pass.
  Pod/image binary SHA-256 agrees:
  `296a6a0ad00b04e3a5d8238d1ea58b027fe76d3ee724a1dd5b34ecf8b4fa782c`.
- Browser runs found two fixture defects: default native room configuration omitted required
  protocol21 spike settings, and final rematch cleanup clicked a drawer that could already be
  unmounted. Typed environment fixtures and Escape cleanup address them without changing
  production protocol behavior, event deadlines or coverage limits.
- One focused command accidentally targeted the older default port8085. Its results were
  discarded; browser-origin and served-asset checks now precede ad-hoc acceptance. Settings
  inspections use the public Match/settings panels rather than hidden controls.

The additional legacy full-match fixture predates this UI change: its generator7 clear floor
splits the two spawns into disconnected components, and its final waypoint also occupies the
other player's cell. The default browser corpus is accepted; the specialized fixture refresh is
tracked separately in the engineering backlog.

Screenshots are dated evidence, not fingerprints to update with future artwork.

![Expanded desktop match](images/match-view-2026-12-02-desktop.png)

![Compact match](images/match-view-2026-12-02-mobile.png)

![Compact match at 200% text](images/match-view-2026-12-02-mobile-200.png)
