# Match lifecycle controls — 2026-12-04

The full arena layout had hidden rematch and leave actions in the Match drawer. Terminal results
now retain the arena layout and put Play again/Main menu in its visible outcome row. Active
Restart/Exit use native confirmation with safe Cancel focus and scoped gameplay-input suppression.

Restart is a client coordinator over existing commands: acknowledged leave, create the same
configuration, restore authoritative settings, then wait unready. It retains restoration state
through reconnect and rejects stale/cross-room frames. Human peers must rejoin the new code;
normal same-room rematch consent remains unchanged.

Independent review found and resolved failed-admission intent leakage, source-round rollover
before leave acknowledgement, lost restoration on reconnect, stale dialogs across scope changes,
and enabled no-op actions during recovery. Native dialogs now remount on scope/finality changes,
with launch/confirm disabled while unavailable. Browser acceptance additionally found a mobile
result card below the visible screen and overflowing active controls; the viewport assertions
now check actual action visibility and usable arena-stage height, not only CSS visibility or a
potentially clipped canvas.

The original compressed JavaScript was within 168 bytes of its 400,000-byte budget. Polish dictionaries
now ship as hashed JSON with bounded fetch, nested-shape validation, immediate identified English
fallback, preserved cold-Polish preference and latest-wins language switching. No dependencies,
coverage floors, bundle limits or public gameplay fields were changed.

Rust gameplay is exactly v1.3.38 apart from local product package versions. Its core/server suites,
coverage, 48-case Replay43 reference matrix and distinct Linux verification are reused; the
v1.3.39 server was freshly built and accepted through native Kubernetes checks.

## Tested source and runtime

Application candidate: `074b348b854a46ee76c11ef160ad7e5442e75e65`. Subsequent changes update
browser harnesses and dated evidence only. Accepted image:
`sha256:b02d2731df66f8d149fe8e5ab119a1049fc6e4ade5feafeb8390abc01fef0aba`.
Server SHA-256: `55c7bfefc443c8b352104353c075a927776bb9727f186b098c1f149514b26df9`.
Compressed container assets: JavaScript 395,482 / 400,000 bytes; CSS 17,947 / 20,000 bytes.

Independent runtime/UI review approved the final controls, restoration fences and compact
mobile layout. Native multiplayer 2/2 passes; Kubernetes accepts the exact image with Ready
pod, zero restarts, healthy probes, matching server binary and matching served JS/CSS/Polish
JSON assets. The pinned Trivy 0.74.0 scan reports zero fixable HIGH/CRITICAL findings.
Unchanged Rust/npm dependency audits are reused from the preceding releases.

Final complete-match browser acceptance passes 3/3 in 76.950 seconds, including consensual
rematch, cancellation/Escape, confirmed restart with saved rules and zero scores, active exit,
mobile/Polish result actions, cold Polish startup and failed-locale English fallback. Viewport
acceptance passes 2/2 in 36.1 seconds across 1440, 1024, 390 and 320 CSS-pixel widths, including
200% root text, all four inventories and usable arena-stage geometry. Corrected old rematch
test callers access the result buttons directly rather than opening a covering Match drawer.

The final enabled-lair case passes in 27.8 seconds after its stale rematch wrapper is removed;
the unchanged disabled-lair case also passes. Both use the accepted image and real clients.
Final full frontend gate passes: 179 files / 7,473 tests; coverage is 95.37% lines,
88.92% branches, 91.6% functions and 92.37% statements. API/realtime/gameplay validators,
ESLint, Knip, production build and unchanged bundle ceilings pass. Browser-test static/scenario
gates and repository checks pass. No checks, source ceilings or coverage floors were weakened.
The unique Linux Rust job 47218255646 from v1.3.38 is reused because no Rust behavior changed.

## Visual acceptance

![Compact active match controls](images/match-controls-2026-12-04-mobile.png)

![Visible Polish rematch and main-menu actions](images/match-controls-2026-12-04-result-pl.png)
