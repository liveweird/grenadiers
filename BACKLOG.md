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
  Keep v1.3.55's frozen source/binary as the retained Search baseline. Preserve v1.3.57/v1.3.58 as
  recorded alternatives, with no live promotion.
  - Use the bounded pickup/collection traces for further strategic diagnosis. More collected
    upgrades did not preserve combat conversion against the reactive opponent; neither objective
    selection nor a positive movement prefix establishes stronger play. Preserve winning
    candidates, admitted escapes and safety/work limits. Compare future variants with the retained
    best, and require more than collection counts before selecting a candidate.
  - Use the retained v1.3.55 map-29 loss as a frozen regression case. Movement-only probes at ticks 8940 and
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
    establish loss causality. The [exact rejection witness](docs/history/cpu-map29-rejections-2026-12-12.md)
    shows all ten candidates survived their committed prefix and failed at the modeled blast
    time. The [earlier bomb-escape experiment](docs/history/cpu-map29-side-exit-2026-12-12.md)
    completed a south alternate at the critical junction, but the selector kept the original
    north route. It preserved the Reactive win and the Hard70 loss. Map-37 Hard70 stalls
    increased, so retain v1.3.55. The [replacement decision](docs/history/cpu-map29-side-exit-decision-2026-12-12.md)
    tied on both win checks. North scored one minimum projected upgrade to south's zero,
    which decided the comparison. The [pickup replay](docs/history/cpu-map29-pickup-provenance-2026-12-12.md)
    traced the difference to a visible extra bomb which Search collected on the predicted
    tick. The [paired native replay](docs/history/cpu-map29-south-replay-2026-12-12.md)
    turned the loss into a timeout draw by choosing south once, while raising non-exempt
    stationary time from 3.59% to 8.67%. The [stall observer](docs/history/cpu-map29-south-stall-2026-12-12.md)
    found that a blocked east move outranked moving roots and suppressed the approach-turn
    fallback. The [displacement guard](docs/history/cpu-map29-move-progress-2026-12-12.md)
    ends that stall while preserving the south draw and all eight ordinary results. The
    matched stationary rate falls from 4.15% to 1.91%. The
    [full development comparison](docs/history/cpu-move-progress-development-2026-12-12.md)
    improves paired score from 52 to 55 out of 96 and lowers stationary time from
    6.90% to 2.39%. The score gain sits below the promotion threshold. One map-41
    Standard62 trajectory changes from timeout to mutual elimination under both
    seed labels. The [native replay](docs/history/cpu-map41-survival-2026-12-12.md)
    found that a straight plant left both actors overlapping the bomb tile.
    Unsupported-scene refusals prevented further movement after the lease expired.
    The [rival-stop plant check](docs/history/cpu-map41-rival-stop-2026-12-12.md)
    restores the timeout in a one-decision replay and in both development seed labels.
    The other 94 physical fingerprints and the paired score are unchanged.
    Keep the combined candidate in the lab. Its gain of 3.125 percentage points remains
    below the five-point promotion threshold. Continue checking other stall and
    ineffective-cycle windows while preserving intentional waits and known wins.
    The [map-23 replay](docs/history/cpu-map23-stalls-2026-12-13.md) locates both
    largest stationary rates in retained escape commands. A remote rival bomb
    anchors a recovery that alternates between two blocked edges of the same
    frontier tile, with a refusal and a lease Stop at each end. Use that
    exact cycle to test progress through the frontier while preserving
    the independently witnessed waits and escape safety.
    The [frontier plant replay](docs/history/cpu-map23-frontier-plant-2026-12-13.md)
    clears both blocks and leaves Search alive in both opponent cases after a
    single alternative decision. The [96-case frontier screen](docs/history/cpu-frontier-plant-development-2026-12-13.md)
    lowers map-23 stationary time by about 83% in both cases but drops the
    score from 55 to 53 and introduces a map-17 survival regression. Keep
    the prior combined candidate. The [native map-17 traces](docs/history/cpu-frontier-map17-regressions-2026-12-13.md)
    reproduce the first changed plant and the later Hard70 elimination.
    The [fixed movement replay](docs/history/cpu-frontier-map17-regressions-2026-12-13.md#fixed-movement-replay-from-the-lease-stop)
    survives both blasts by completing the original southward escape and
    stopping in the refuge. The [closed-loop bound continuation](docs/history/cpu-frontier-map17-regressions-2026-12-13.md#closed-loop-replay-with-a-bound-refuge)
    reproduces that survival and reaches a timeout with responsive Hard70.
    The [general binding pilot](docs/history/cpu-straight-refuge-pilot-2026-12-13.md)
    wins one map-23 draw but introduces another map-17 loss. Preserve the
    exact refuge replay and retain the prior combined candidate. The
    [map-29 native comparison](docs/history/cpu-map29-protected-2026-12-13.md)
    finds a blocked forward junction beyond the losing route and an open
    lateral exit beyond the corresponding winning route. The
    [one-decision connectivity probe](docs/history/cpu-map29-protected-2026-12-13.md#replay-with-a-preference-for-a-side-exit)
    turns the Hard70 loss into a timeout without affecting the Reactive win.
    The [96-case connectivity screen](docs/history/cpu-connectivity-development-2026-12-13.md)
    reproduces the rescue under both seed labels and preserves the other 94 cases.
    Keep this combined candidate as the development comparison. Its 4.17-point
    gain over retained Search and interval touching zero remain below the promotion criteria.
    The [map-17 and map-31 frontier replays](docs/history/cpu-frontier-reversals-2026-12-13.md)
    trace two more draws to within-tile motion at the reached frontier. At
    both frontiers, the center-distance score favors reversing, all sampled
    straight plant rollouts fail at their own blast, and the planner tries no turn.
    The [bounded later turn](docs/history/cpu-frontier-reversals-2026-12-13.md#closed-loop-replays-with-a-later-turn)
    lets Search place the bomb, survive the blast and win both exact
    replays. The [wider late-turn screen](docs/history/cpu-frontier-late-turn-development-2026-12-13.md)
    wins ten previously drawn case labels and gives back eight wins.
    Four case labels acquire focal deaths. Keep the 56-point side-exit
    candidate as the development comparison. The [first-choice traces](docs/history/cpu-frontier-late-turn-development-2026-12-13.md#first-choices-in-the-gains-and-regressions)
    find identical measured trigger inputs in one gain and one regression.
    The [paired fair-observation replay](docs/history/cpu-frontier-late-turn-development-2026-12-13.md#identical-fair-inputs-before-the-map-17-choice)
    confirms that the two map-17 Search controllers receive the same complete
    observations and accepted-input histories up to the choice.
    The [narrower filters](docs/history/cpu-frontier-late-turn-filters-2026-12-13.md)
    reach 58 points with stronger demolition and progress checks and 57
    with an added residence requirement. The residence arm introduces a loss.
    The [early demolition check](docs/history/cpu-frontier-late-turn-cost-2026-12-13.md)
    removes 95.39% of the added planning work and reproduces all 96
    structural-filter matches. The [map-41 chain trace](docs/history/cpu-map41-late-chain-2026-12-13.md)
    finds an unsafe renewed wait followed by 22 unsupported-scene refusals.
    The [first-refusal recovery](docs/history/cpu-map41-late-chain-2026-12-13.md#movement-recovery-at-the-first-refusal)
    uses the still-supported renewal forecast to escape the same chain and
    win the exact replay. The [guarded development screen](docs/history/cpu-map41-late-chain-2026-12-13.md#the-guarded-recovery-across-96-development-cases)
    reproduces the win under both seed labels and leaves the other 94 cases
    unchanged. The score rises from 58 to 59. The uncertainty interval and
    earlier stationary regressions still block promotion. The
    [combined screen](docs/history/cpu-frontier-late-turn-cost-2026-12-13.md#combined-with-guarded-chain-recovery)
    preserves all 96 reports outside timing and the expected 95.39% savings
    in optional later-turn work. The [later map-17 trace](docs/history/cpu-frontier-late-turn-development-2026-12-13.md#different-responses-after-the-map-17-escape)
    finds opponent movement first differs at 1608, ahead of the first
    different Search decision at 1794. The [candidate trace](docs/history/cpu-frontier-late-turn-development-2026-12-13.md#candidate-checks-around-the-map-17-divergence)
    attributes the later choice to a completed demolition plan against
    Hard70 and exhausted certification work against Standard62. Close
    this map-specific branch. The [map-23 score audit](docs/history/cpu-frontier-late-turn-filters-2026-12-13.md#the-lost-map-23-win-and-two-positive-controls)
    confirms both first-plant openings are used and Search wins the
    control with the later column-13 attack. Preserve the supported
    opening choice under the established criteria.
    The [map-17 seat-One stall trace](docs/history/cpu-map17-structural-stalls-2026-12-13.md)
    finds repeated north and south recovery into blocked tiles at `(3, 1)`
    while both lateral neighbors are open. The [candidate comparison](docs/history/cpu-map17-structural-stalls-2026-12-13.md#the-sideways-candidates-already-pass-the-forecast)
    confirms both side routes already certify through the bomb forecast.
    Final distance to the old frontier favors the same-cell vertical routes.
    Replay one existing lateral route through ordinary admission and measure
    native access and survival before changing recovery ranking.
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
    The [map-23 process sample](docs/history/cpu-rival-stop-resource-sample-2026-12-13.md)
    compares the incremental rival-stop check in the exact development binary
    across identical physical trajectories. Wall time varies more between
    repetitions than between modes. The [matched map-11 sample](docs/history/cpu-matched-resource-2026-12-13.md)
    adds native Hard70 to the comparison. The three modes share the executable,
    schedule conditions and update count. Production worker load and numerical
    acceptance remain open. The [paired map-37 sample](docs/history/cpu-frontier-late-turn-cost-2026-12-13.md#elapsed-time-in-the-map-37-hard70-match)
    records a 47.69 ms paired median reduction in Search intake and planning
    under early demolition rejection, with identical match behavior.
    Monitor the high strategic-refusal rate
    against Search using the new reason counters; changes require a distinct frozen identity.
    Authentic-only
    continuation counters cannot establish Search behavior. Use the
    [retained map-37 corridor replay](docs/history/cpu-map37-retained-2026-12-12.md)
    as a regression case for the existing escape. Its 12 retained Search cases draw,
    with stall diagnosis still open. Preserve the map-29 rescue while
    examining the remaining reached-frontier stalls.
    Preserve exact replay, input/privacy boundaries and honest hypothesis/support coverage.
  - The [bounded one-seed task pilot](docs/history/cpu-program12-runner-2026-12-12.md#corrected-one-seed-trial)
    completed. Collection hit its exposure stop after two rollouts. Only the south prelude
    succeeded after training, so the trial closed without a checkpoint. Preserve the objective,
    reward, action/history ABI, cohort boundaries and primitive accounting for any separately
    reviewed training design. Keep the stopped raw-PPO tranche and
    [failed two-move control](docs/history/cpu-owned-bomb-skill-2026-12-06.md) retired.
    [Historical budget evidence](docs/history/cpu-learning-budget-2026-12-06.md) does not establish
    remaining allowance. A concrete reviewed trial needs acknowledgment of that uncertainty;
    no fresh two-hour allowance, reward change, held-out use or live activation is assumed.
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
