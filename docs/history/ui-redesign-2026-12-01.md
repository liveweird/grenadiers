# Interface redesign — 2026-12-01

The interface now frames the original pixel artwork with a slate-and-brass palette, a quieter
header, separate multiplayer/solo/join groups and a compact scoreboard. The arena fits both
available dimensions through a size-contained grid region. Inventory growth stays in its own
horizontal scroll region. Binding-derived key hints replace the long visible instruction
paragraph; the complete localized instructions remain the arena's accessible description.

The settings pane retains draft persistence, focus containment, Escape dismissal and return
focus. Its restrained fade avoids translating controls outside the viewport. The full room
roster remains available even at 320×568. Container queries collapse admission forms when
text enlargement leaves less room, and the header wraps rather than clipping controls.

## Verification

- Web unit/coverage suite, focused final component regressions, lint, unused-code checks,
  contracts, production build and repository checks pass with unchanged thresholds.
- Production-build Chromium acceptance passes: accessible lobby/settings, keyboard focus,
  four supported viewports, actual 200% root text enlargement, Enter-submitted joins and
  the compact-room roster. Existing rendered keyboard duel, four-player/dense inventory,
  solo/reconnect/rematch and Polish controls pass.
- Resizing assertions wait for container-query reflow and canvas resize observations before
  checking the same no-overflow condition. No geometry minimum was reduced.
- Independent review caught the hidden compact roster; it was restored and covered before
  acceptance. Game rules, CPU policies, protocol and sprite pixels are unchanged.
- Release audits required compatible updates to `url`/`form_urlencoded`, `cross-spawn` and
  `ws`, plus a fresh Debian runtime layer. Native package managers generate the locks; no
  direct dependencies, overrides, advisory ignores or quality thresholds are added.

These are dated presentation evidence, not images that must be refreshed with later artwork.

![Desktop match](images/ui-2026-12-01-desktop.png)

![Narrow lobby](images/ui-2026-12-01-mobile.png)

See the [release record](../releases.md#v1333--2026-12-01) for accepted source and runtime identity.
