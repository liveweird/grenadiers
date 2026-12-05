# Bounded chain-aware escapes — 2026-12-05

Source `4e27982b366bb6308f0290eda54c03e3ce0b423c` adds one longer occupied-board planting option
and explicit chain-time binding to the optional challenger. It includes the [observed-heading
and recovery corrections](cpu-own-contexts-2026-12-05.md). Live Hard70 is unchanged.

## Mechanical acceptance

After existing alternatives fail, a root may derive one straight refuge beyond its blast radius,
using known floor, exact speed/residual, a stable first placement cell and cadence rounding.
All six response/order branches must agree on actual placement, range and detonation, retain
supported escape speed and validate survival through flame retirement. Requested canonical fuses
remain unchanged. Early-chain commitments separately store expected detonation and match it to
fresh observed-ID forecasts; missing, changed or reidentified anchors cannot invent authority.

The engine oracle proves a 75-update route separately from the original 84-update tape. In that
authored map-37 state, the new bomb's canonical deadline is 7078, its observed chain detonation
is 7054, and flames retire at 7084. Physical, planner and closed-loop regressions pass. The model
keeps its 65,536-unit allowance, 224-update horizon, bomb limits and completed fallback rules.

Review found two boundary defects before acceptance: renewal starting after a publication-phase
retirement could miss its equality exit, and post-detonation reidentification could resemble
anchor disappearance. Dedicated tests now require retirement at the public boundary and reject
both stored-ID and structurally bound anchor presence. Independent final integration review is
clear. A shortened noncanonical timer is rejected before activation; active-suffix revalidation
coverage remains separate and intact.

## Frozen development comparison

All 128 episodes finish naturally with exact shadow/replay, empty CPU provenance, correct shared
delivery and drained queues. There are 64 complete paired cases. Search scores **6 wins/54 draws/
4 losses**, 0.515625, versus Hard70's 10/46/8, also 0.515625. The independently recomputed paired
difference is zero; the eight-map 95% interval is [−0.07900910464036046, 0.07900910464036046].
This does not establish superiority or qualify for promotion.

Relative to corrected v1.3.49, map-11/One/Hard changes from loss to natural timeout draw at 10,800
updates. Map-29/One/Hard remains the same loss. Map-37/Two/Hard still loses, with a changed
trajectory: 6,964 updates and ten bombs versus 6,925/eight previously. That establishes episode
change, not that the authored shielding tactic caused it or solved the full game. The two loss
families repeat across both simulation labels. Search has no chain-specific lifecycle sidecar;
the existing zero continuation counters are authentic-reference fields, not proof of no Search use.

All 64 Hard-focal episodes remain identical to both preceding comparisons after excluding only
wall-clock fields. All 1,550 recorded Rust hashes match immutable Git. Physical evidence retains
54 groups: 44 of size two and ten of size four; duplicated labels do not imply independence.
Search places 1,256 bombs, collects 138 pickups and has 249,440 raw stationary updates.
Non-exempt stalls, avoidable deaths and comparable resource costs are not established by these
totals. Cold held-out maps remain untouched; retain the earlier best variant and frozen Hard70.

- Report: `target/cpu-league-chain50-development.json`, SHA-256
  `e20e005ba97473cd2d3434daf4b105290fa73270ffb4c84acce5691ca50f922b`.
- Frozen executable SHA-256: `c581d555d027fb6ac826dab746f01331a82565aca2b6111c066d856933943ea9`.
- Elapsed: 106.771 seconds with parallel image builds; no resource-parity claim.

## Release checks

- Native core debug/release: 2,243 passed/two intentional ignores each; challenger server:
  37 passed/seven opt-in ignores each. Strict workspace feature Clippy, rustfmt, repository,
  source-size and independent source/evidence review pass.
- Distinct Linux/arm64 release: full core 2,243/two ignored, server 37/seven ignored.
- Image: `sha256:6e3a6c99daf9cb1229d33f5fcbc87703269b6f7c8ab35ec6655cd3cdc7987dc6`.
- Server SHA-256: `8e042dc783f82a0f2a71f859bdc638825e8b49fa783ce766aeadc30549b573b6`.
- Hardened Docker preview: health/readiness JSON return 200; ten assets equal v1.3.49;
  native multiplayer two passed, no skips/flakes. Isolated Kubernetes is Ready, zero restarts,
  with the same binary. Pinned Trivy reports zero fixable HIGH/CRITICAL findings on the exact export.
- Exported OCI index resolves to Linux/arm64 manifest
  `f4ad50753bfa815da10b694c757e9ab8c06fa2b0cc5008bd43826391adfd654d`, then config
  `0b6cb07880064c552c969ed242c00293e29c97f2be0449f738206f3a6d4f9911`; verified hashes and DiffIDs
  bind the scan to that payload. Unchanged frontend/dependency/default-policy evidence is reused.

Artifacts use `target/cpu-chain50-*`; compact comparison metadata is retained separately.
