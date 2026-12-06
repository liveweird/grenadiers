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
  The [committed-pickup experiment](docs/history/cpu-pickup-progress-2026-12-05.md) proves a native
  follow-through improvement but is weaker overall: 6/86/4 versus retained best v1.3.55's 10/84/2.
  Keep v1.3.55's frozen source/binary as the best measured Search; preserve v1.3.57/v1.3.58 as
  recorded alternatives, with no live promotion.
  - Use the bounded pickup/collection traces for further strategic diagnosis. More collected
    upgrades did not preserve combat conversion against the reactive opponent; neither objective
    selection nor a positive movement prefix establishes stronger play. Preserve winning
    candidates, admitted escapes and safety/work limits. Compare future variants with the retained
    best, and require more than collection counts before selecting a candidate.
  - Keep the retained best's map-29 loss unresolved: movement-only probes at ticks 8940 and
    [8760](docs/history/cpu-earlier-movement-2026-12-06.md) found no rescue in their tested families.
    The earlier trace exposes twelve alternating movements, then 65 strategic refusals beginning
    before the rival bomb appears. [Exact native candidate inspection](docs/history/cpu-candidate-coverage-2026-12-06.md)
    identifies a better-scoring existing south approach omitted by fallback-only enumeration.
    [Shared-budget competition](docs/history/cpu-approach-competition-2026-12-06.md) proves native
    progress but trades the protected Reactive win for a draw while curing the Hard70 loss;
    eight-case score stays unchanged and work increases. The
    [follow-up diagnostic and guard](docs/history/cpu-competition-followups-2026-12-06.md)
    isolate an early distance-only switch, but suppressing that class still loses the same
    protected win. Retain v1.3.55 and stop this optional-competition family; the switch does not
    establish loss causality. Further work needs a distinct, bounded strategy or action
    representation hypothesis, preserving known wins, safety and budget behavior. Other
    windows/action families remain untested; do not infer inherent unavoidability or bomb causality.
  - Complete isolated resource measurement and unresolved stall/ineffective-cycle coverage before
    selecting a candidate for untouched held-out evaluation. The [partial authentic measurement](docs/history/cpu-worker-cost-2026-12-05.md)
    covers native recipient projection, submission, successful dequeue and deterministic worker
    execution. The [observation measurement](docs/history/cpu-observation-cost-2026-12-05.md)
    adds synchronous observation and publication-time renewal with disjoint diagnostic/native-admission
    exclusions. The [command-service measurement](docs/history/cpu-service-cost-2026-12-05.md)
    adds per-seat polling, continuation preparation/commit and command bookkeeping, separating
    native output/fence/ID-provider operations and diagnostics. The [laboratory projection measurement](docs/history/cpu-laboratory-projection-cost-2026-12-05.md)
    adds Search/Reactive destination projections while excluding evaluator-only companion views.
    The [laboratory control measurement](docs/history/cpu-laboratory-control-cost-2026-12-05.md)
    adds decision application, accepted-history recording and lease checks with native/diagnostic
    exclusions, retaining existing decision/history/planning timers. The [per-update distributions](docs/history/cpu-update-resource-distributions-2026-12-05.md)
    retain raw elapsed/event series, exact nearest-rank summaries and separate collection overhead,
    preserving existing phase scopes and prior untimed behavior. The [isolated process-memory envelope](docs/history/cpu-process-memory-2026-12-05.md)
    retains whole-child peak RSS from sixty fresh development episodes, with explicit harness,
    reporting and possible clean-launcher accounting coverage. Controller heap, per-seat/per-phase
    allocation, retained storage and allocation traffic remain unmeasured. The [resource assessment](docs/game/cpu-resource-assessment.md)
    separates coverage, existing clauses and pending numerical acceptance; it mandates no blanket
    profiling project. The [history-work verification](docs/history/cpu-history-work-2026-12-06.md)
    bounds current charged top-level history work below the unchanged allowance and checks reset,
    recovery and maximum collections; invocation maxima remain distinct from cumulative work.
    Strategic/stall diagnosis remains restricted to existing development cases, preserving
    the retained best source/binary and earlier bounded-intervention limits. Resource acceptance
    remains pending; elapsed phases and process RSS alone do not establish resource parity.
    Monitor the high strategic-refusal rate
    against Search using the new reason counters; changes require a distinct frozen identity.
    Authentic-only
    continuation counters cannot establish Search behavior. Investigate the remaining full-game
    map-29/map-37 losses without inferring success from the authored oracle. Preserve exact replay,
    input/privacy boundaries and honest hypothesis/support coverage.
  - Revisit learning through a separately measured action abstraction, visible-progress reward
    or curriculum variant. The larger raw-PPO tranche is stopped; item/mob/four-player curriculum
    remains deferred. Keep the approved local resource cap; no paid/cloud compute is assumed.
    The [fixed-program exploration screen](docs/history/cpu-program12-exploration-2026-12-06.md)
    records more observed cells and fewer requests, but both arms lose all eight cases; this
    supplies no strength or further-training signal. The
    [inactive aligned-cap interface](docs/history/cpu-program12-learning-interface-2026-12-06.md)
    validates Gym/history, reward timing and checkpoint compatibility without learning.
    The [inactive owned-bomb task](docs/history/cpu-owned-bomb-skill-2026-12-06.md) passes its
    unit/interface checks, but the first native positive fails: center entry leaves approximately
    76 units of footprint overlap with the blast row. Collection stops with one of four planned
    cases, no lifecycle success and no accepted native conformance. Preserve that frozen failure;
    do not retry its controls, run the other cases or proceed to the conditional map-80 preflight.
    The separately decided [full-footprint reference control](docs/history/cpu-clearance-control-2026-12-06.md)
    passes all four development controls with independently reconstructed geometry, lifecycle and
    rewards. Preserve v1.3.74's failure and the explicit reuse of idle-negative patterns.
    The [first-training-fixture preflight](docs/history/cpu-training-support-2026-12-06.md)
    passes all four cases on canonical `trainingMaps[0] == 80`, with unchanged controller/task
    and independently checked cohort/prerequisite/source identities. This supports that fixture
    only. The [inactive alternating scheduler](docs/history/cpu-alternating-task-2026-12-06.md)
    verifies child finalization order and automatic-reset prefix accounting with fake children.
    Next work: prepare the bounded pilot runner and trusted native factory, direct evaluation,
    callback/optimizer phase accounting, deadline/cleanup reserve and checkpoint provenance.
    Validate them without policy optimization before requesting execution. Historical budget
    reconciliation remains unresolved; a concrete trial needs acknowledgment of that uncertainty.
    Preserve legacy environments/checkpoints and primitive budget accounting.
    Further training still needs a distinct justified proposal and aggregate pilot accounting;
    no fresh two-hour allowance, reward change or live activation is assumed.
  - Promote search, learned policy or a hybrid only after held-out improvement within the
    runtime budget. Retain the best measured search variant and frozen Hard70, ordinary validated
    inputs, fair observations and accepted-input replay. Do not tune against cold held-out maps.
- [parked] **Campaign stages and PvE progression.** Revisit after arena multiplayer and
  lair mobs; a campaign remains separate from the confirmed arena environment features.

## Engineering follow-ups

- [blocked] **DEPENDENCIES — API-lint tool advisory.** Await a compatible upstream fix for the
  three moderate findings in the Spectral/CommonJS/glob chain. The
  [2026-12-06 assessment](docs/history/api-lint-advisory-2026-12-06.md) confirms latest bundler
  1.8.0 retains it; npm proposes an unsuitable downgrade. Recheck 2026-12-13 or on an upstream
  dependency fix. HIGH/CRITICAL gates remain clear; retain the current API rules and avoid a
  forced downgrade or unverified major override.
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
