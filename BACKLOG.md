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
- [next] **AI-CHALLENGER — approved search/learning experiment.** Preserve the current Hard70
  bot as a frozen baseline and build an isolated challenger before changing live difficulty.
  Follow the [approved experimental contract](docs/game/cpu-challenger.md).
  - Delivered: fair reference harness, exact stepped Rust learning bridge, and the capped
    three-seed local PPO pilot with independent frozen-checkpoint development comparison.
    [Pilot evidence](docs/history/cpu-learning-pilot-2026-12-04.md) shows survival through idling,
    no wins and no useful tactical improvement. The optional larger raw-PPO tranche is stopped;
    live Hard70 remains unchanged.
  - Delivered: bounded fair observation/history, fixed-point tactical model, joint full-cycle
    bomb hypotheses, reachable farming goals, three-update committed-progress ranking and
    revalidated escape programs for new plants and already observed hazards.
    Promotion still requires the acceptance work below.
  - Delivered: authentic-controller output sink, equal-delivery league and bounded policy/death
    diagnostics. The 75-test candidate scores 0.5625 versus Hard70's 0.515625 on eight development
    maps, with eight wins and no losses. Its gain is below five percentage points and its interval
    crosses zero; [retained comparisons](docs/history/cpu-search-development-2026-12-04.md) do not
    authorize promotion. Live Hard70 is unchanged.
  - Candidate work: phase-correct joint prediction and retained planting for supported foreign
    bombs/flames, with explicit admission restrictions and the original shared work ceiling.
    Keep [draft PR #378](https://github.com/liveweird/grenadiers/pull/378) unmerged while the
    remaining survival regressions are diagnosed; prepared version 1.3.48 is not a published release.
    The extended candidate is rejected: 2 wins/14 draws/48 losses, score 0.140625 versus Hard70's
    0.515625. Preserve the 75-test variant as the best measured search result and diagnose the
    extended policy's deaths before widening mechanics or training more. See the
    [retained comparison](docs/history/cpu-search-development-2026-12-04.md).
    The proven premature-win seam is fixed: all own plants now require an independent full
    escape/safety suffix, with terminal value snapshotted and the full work cap preserved.
    The [corrected 128-episode comparison](docs/history/cpu-own-bomb-safety-2026-12-05.md)
    improves Search to 4 wins/56 draws/4 losses, score 0.500000 versus Hard70's 0.515625.
    Exact map 17 now survives to a natural timeout draw. Diagnose the four remaining losses
    before widening mechanics; the best retained 75-test variant remains stronger in this screen.
  - Generalize origin-aware occupied contexts to existing own bombs before relying on
    extra-capacity pickup pressure; preserve real accepted-input binding and complete escapes.
  - Complete the frozen aggressive/reactive opponent, non-exempt stall/avoidable-death metrics
    and isolated resource measurement before candidate freeze and untouched held-out evaluation.
    Preserve exact replay, input/privacy boundaries and honest hypothesis/support coverage.
  - Revisit learning through a separately measured action abstraction, visible-progress reward
    or curriculum variant after the search comparison. Item/mob/four-player curriculum remains
    deferred. Keep the approved local resource cap; no paid/cloud compute is assumed.
  - Promote search, learned policy or a hybrid only after held-out improvement within the
    runtime budget. Retain ordinary validated inputs, fair observations and accepted-input
    replay; do not inherit every conservative heuristic veto blindly.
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
