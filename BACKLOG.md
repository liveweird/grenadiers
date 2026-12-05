# Product backlog

Outstanding work only. Implemented behavior belongs in the [feature guides](docs/README.md),
[release records](docs/releases.md) and [changelog](CHANGELOG.md); completed items leave this file.
Historical requests and checkpoints remain in [backlog history](docs/history/backlog.md).

Each top-level item starts with one status: `[next]` current delivery, `[todo]` confirmed work,
`[new]` a proposal awaiting a product decision, `[parked]` deliberately deferred, or `[blocked]`
waiting on a stated dependency. Explicit user requests and accepted plans are confirmed work;
new assistant suggestions start as `[new]`. Existing authorization carries forward without
repeated approval for routine implementation choices. Entries are not delivery-date promises.

## Arena presentation

- [todo] **ARENA3D — human visual feedback.** Evaluate camera/depth, sprite detail, readability,
  texture revisions and filter strength after the first playable version.
- [new] **Full 3D character models.** Consider after the billboard trial; retain the actor-view
  boundary while commissioning any required models, rigs and animation.

## Single-player

- [todo] **SOLO-CPU — validate and tune the staged hybrid.** Compare the
  [private Solo opponent](docs/game/single-player.md) on Easy, Standard and Hard with all items enabled.
  Follow the [accepted design](docs/game/single-player-cpu.md).
  - **CPU4 — human difficulty and playability validation:** collect feedback on pressure,
    stalls, fairness, unexpected item/death behavior and the difference between levels. Turn
    reproducible weaknesses into bounded tuning or further combat/equipment tactics. Preserve
    real queued-driver progress regressions, both reference matrices, bounded planning work
    and exact accepted-input replay; measure trajectory and cost alongside survival/outcomes.
- [next] **AI-CHALLENGER — approved search/learning experiment.** Preserve live Hard70 as
  the frozen baseline. Follow the [experimental contract](docs/game/cpu-challenger.md).
  The [useful-upgrade experiment](docs/history/cpu-useful-upgrades-2026-12-05.md) did not improve
  development results. Retain v1.3.55's frozen Search source/binary as the best measured variant;
  v1.3.57 remains a recorded alternative, with no live promotion. Preserve both frozen references.
  - Diagnose goal progress and interruptions before further pressure tuning. Unconditional useful
    pickup priority collected no more upgrades and lost wins; objective selection alone does not
    establish that a completed action actually advances that objective. Use public decisions and
    native trajectories, preserve completed winning plants and existing safety/work limits, and
    measure against the retained best rather than treating the latest experiment as an improvement.
  - Keep the remaining map-29 loss unresolved: the first movement-only probe found no rescue.
    Earlier decisions or other fixed action families remain untested. Do not infer inherent
    unavoidability, reactive avoidability or self-bomb causality.
  - Complete isolated resource measurement and unresolved stall/ineffective-cycle coverage before
    selecting a candidate for untouched held-out evaluation. Monitor the remaining high strategic-refusal rate
    against Search using the new reason counters; changes require a distinct frozen identity.
    Authentic-only
    continuation counters cannot establish Search behavior. Investigate the remaining full-game
    map-29/map-37 losses without inferring success from the authored oracle. Preserve exact replay,
    input/privacy boundaries and honest hypothesis/support coverage.
  - Revisit learning through a separately measured action abstraction, visible-progress reward
    or curriculum variant. The larger raw-PPO tranche is stopped; item/mob/four-player curriculum
    remains deferred. Keep the approved local resource cap; no paid/cloud compute is assumed.
  - Promote search, learned policy or a hybrid only after held-out improvement within the
    runtime budget. Retain the best measured search variant and frozen Hard70, ordinary validated
    inputs, fair observations and accepted-input replay. Do not tune against cold held-out maps.
- [parked] **Campaign stages and PvE progression.** Revisit after arena multiplayer and
  lair mobs; a campaign remains separate from the confirmed arena environment features.

## Engineering follow-ups

- [new] **Capability rotation and production replay export.** Establish recovery/consumer needs
  before changing authentication or adding durable storage. Current limitations are documented
  in [security](docs/security.md) and [architecture](docs/architecture.md).

## Playtesting and extensions

- [todo] **BASELINE — human browser/network validation.** Complete human playtesting and decide
  supported browser/network conditions; automated coverage and its limits are documented in
  [testing](docs/testing.md#ordered-websocket-delay). The 1.0 release records the current limits and
  upgrade/rollback guidance; remaining archived M7/M8 validation criteria stay open. CPU difficulty
  and campaign content remain separate tracks.
- [todo] **TURN — tune with human evidence.** Tolerance is already configurable. Evaluate early/
  late turns, speed levels, collision/fire contact and network delay; preserve fixed-point safety.
- [todo] **Expanded interactions.** Exercise item combinations, replacement/stacking, reconnect,
  generation and privacy. Keep the [implemented catalog](docs/game/expanded-items.md) authoritative.
- [new] **More room controls.** Consider fixed-round versus wins-to-finish semantics, round time,
  initial capacity/range and caps, flame duration, countdown/result pacing, soft-block density,
  item frequency/pools/weights and configurable effect durations. Existing numeric controls,
  item switches and creator/readiness/rematch policies are already implemented; see
  [settings](docs/game/settings.md). New cross-field combinations need explicit validation.
- [new] **Further art.** Beyond the walking, bomb and death frames, consider idle
  animation, environment detail, layered authoring sources, accessibility and measured effects
  budgets. Follow the [artist handoff](assets/art/README.md).
