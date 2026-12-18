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
    In the matched native Solo screen, the scripted player won all 18 rounds. Hard
    was eliminated earlier than Standard in four of six pairs. The 15×13 Map 23
    pursuit trace identifies four short reversals toward a visible approaching mob.
    At each reversal, a longer movement away passes the native hazard and contact
    proof within the work allowance. Two graph egress variants leave the native
    input unchanged. A certified local retreat changes the movement, but all six
    matched Solo rounds still end in defeat without a survival gain. The Hard75
    fresh farming preference addresses the earlier target selection before lair
    births. It extends the Map 23 round by 115 updates and improves CPU wins and
    accepted bombs across the 72-case roster screen. Investigate remaining missed
    productive plants and pursuit escapes using the current policy and matched inputs.
    [Hard75 pre-birth farming](docs/history/cpu-hard75-prebirth-farm-2026-12-18.md) ·
    [Map 23 pursuit and paid alternatives](docs/history/cpu-live-solo-map23-pursuit-2026-12-18.md) ·
    [Matched native Solo screen](docs/history/cpu-live-solo-difficulty-2026-12-18.md) ·
    [Standard and Hard browser observations](docs/history/cpu-difficulty-challenger-follow-up-2026-12-17.md#solo-opening-in-the-browser)
- [next] **AI-CHALLENGER — approved search/learning experiment.** Keep the frozen
  Hard70 reference, v1.3.55 Search source and executable, and v1.3.57–v1.3.58
  comparisons. Apply the [experimental contract](docs/game/cpu-challenger.md).
  [Experiment history](docs/history/cpu-challenger-chronology-2026-12-15.md)
  - **Live Hard behavior.** Trace credible missed safe attacks and ordinary movement
    stalls on current Hard75. Prioritize progress toward useful firing positions,
    preserving a certified fallback and ordinary placement, contact and admission
    checks. Use both reference matrices and human playtesting to assess pressure,
    defense and stalls beyond the scripted pursuit cases.
    [Hard75 comparison](docs/history/cpu-hard75-prebirth-farm-2026-12-18.md)
  - **Challenger search.** Retain the completed ordinary plant pass and existing
    fairness, work and replay limits. Retain the Map 37 post-flame trial as a
    development comparison. Keep the Map 23 junction replay as a movement
    comparison. Map 29 and Map 37 native replays showed safe plants that
    changed the rival's route before detonation. The single-exit rule
    triggered early while the control rival stayed outside the flame, then
    repeatedly selected plants in one encounter without improving the score.
    The Map 37 staged approach and North–West escape produced a matched
    native win. Its geometry-based variant gained one physical Map 17 win
    by movement and made no extra plant across the development league.
    The computed escape won the evaluator-windowed Map 37 replay.
    Resuming after a confirmed Stop also won the natural Map 37 round.
    On Map 29, a proved route to row four makes an earlier plant and escape
    possible. Standard62 retreats north and turns out of the blast in both
    native attack arms. A bounded rival-retreat trial found the direction
    of the dodge, but ran out of work before it could verify both movement
    orders. The 96-case screen preserved the score and existing wins.
    Park further tuning of this retreat rule until a reproducible gameplay
    issue warrants revisiting it.
    [Rival-retreat screen](docs/history/cpu-rival-retreat-2026-12-18.md) ·
    [Earlier Map 29 firing positions](docs/history/cpu-map29-earlier-firing-2026-12-18.md) ·
    [Firing-lane Stop recovery](docs/history/cpu-quiet-firing-lane-stop-resume-2026-12-17.md) ·
    [Firing-lane retry](docs/history/cpu-quiet-firing-lane-retry-2026-12-17.md) ·
    [Map 37 firing-lane trials](docs/history/cpu-map37-firing-lane-2026-12-17.md) ·
    [Interception follow-up](docs/history/cpu-interception-follow-up-2026-12-17.md) ·
    [Interception replays](docs/history/cpu-interception-development-2026-12-17.md) ·
    [Close-attack replays](docs/history/cpu-close-attack-development-2026-12-17.md) ·
    [Map 23 junction trial](docs/history/cpu-map23-junction-exit-2026-12-17.md) ·
    [Map 37 comparison](docs/history/cpu-difficulty-challenger-follow-up-2026-12-17.md#post-flame-frontier-trial) ·
    [Plant-first comparison](docs/history/cpu-plant-first-hard70-2026-12-13.md)
  - **Resource acceptance.** Set the frozen subject, workload and numerical limits
    for the reference phase using the paced transport evidence. Complete resource
    acceptance, production-owner integration and broader mechanics and human
    playtesting before promotion.
    [Resource assessment](docs/game/cpu-resource-assessment.md) ·
    [Paced transport evidence](docs/history/cpu-search-renewal-transport-observer-2026-12-13.md)
  - **Learning.** Preserve the objective, reward, action/history interface, cohort
    boundaries and work accounting for a separately reviewed design. Keep held-out
    cases untouched during tuning. Any new frozen trial needs review because the
    remaining training allowance is unknown.
    [Training evidence](docs/history/cpu-learning-budget-2026-12-06.md)
- [parked] **Campaign stages and PvE progression.** Revisit after arena multiplayer and
  lair mobs; a campaign remains separate from the confirmed arena environment features.

## Engineering follow-ups

- [blocked] **DEPENDENCIES — API-lint tool advisory.** Await a compatible upstream fix for the
  three moderate findings in the Spectral/CommonJS/glob chain. The
  [2026-12-13 recheck](docs/history/api-lint-advisory-2026-12-06.md#december-13-follow-up)
  confirms latest bundler 1.8.0 retains it and npm proposes an unsuitable downgrade.
  Recheck when a relevant upstream dependency change is published. HIGH/CRITICAL gates remain
  clear. Retain the current API rules and avoid forced downgrades or unverified major overrides.
- [todo] **DEPENDENCIES — node-semver advisory.** The 1.3.87 web dependency audit
  adds a moderate range-parsing denial-of-service finding in `semver` 6.0.0–6.3.1.
  Check whether a compatible transitive update resolves it while preserving the API tools.
  [Advisory GHSA-rfgr-cjwv-66j6](https://github.com/advisories/GHSA-rfgr-cjwv-66j6)
- [blocked] **DEPENDENCIES — TypeScript 7 compiler migration.** Dependabot #8 proposes
  TypeScript 7.0.2, which does not provide the compiler API used by validator generation,
  scenario checks and typed linting. Revisit when the tooling supports the new compiler API
  or a side-by-side arrangement can preserve those checks.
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
