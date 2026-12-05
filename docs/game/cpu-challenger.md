# CPU challenger experiment

Approved search and local-learning experiment; live CPU replacement is conditional on evidence.
The user approved the stages and continued autonomous implementation. Status lives in BACKLOG.md.

## Objective and reference

Compare bounded action-sequence search and a learned policy with frozen Hard70. Measure outcomes,
useful bombing, stalls and cost; no approach is assumed superior. Reference source is v1.3.38 merge
`d37898501854343c9686d6ee8bb2ff8707d4070f`: Hard70/Standard62/Easy68, rules10/gameplay21,
ContactV2, generator7/pits2, navigation7/reward1 and accepted-input Replay43. UI39 changes no Rust
behavior apart from local versions. Retain source/binary identity with every measurement.

## Capabilities and ownership

| Capability | Responsibility | Dependencies |
| --- | --- | --- |
| fair-model | Partial tactical predictions from fair observations/history | Existing pure core |
| benchmark | Seeded episodes, ordinary input, honest metrics, exact replay | Existing roster runtime |
| search-policy | Bounded candidate programs and rival hypotheses | fair-model |
| learning-pilot | Local bridge, training and frozen-checkpoint comparison | benchmark, shared boundary |
| promotion | Real queued CPU integration and expanded acceptance | Measured winning challenger |

Benchmark and fair-model proceed independently, then search integrates; learning follows the bridge.
Developer A owns new server `roster_owner/cpu_challenger_*` and a dedicated measurement script.
Developer B owns new `core/src/cpu/experimental/*`. Coordinator owns module registration, Cargo
features, canonical docs and integration. Preserve all other writers. Source ceiling remains 400 lines.

## Initial mechanics and boundary

Gate all experimental access behind nondefault `cpu-experiments`; server enables core's matching
feature. No live selectable policy, wire fields or replay identity are added for the laboratory.
Use two players, ordinary timed bombs, walls and real basic upgrades. Optional items, storm,
lairs and pits are OFF. `EnabledItems::OFF` does not disable capacity/range/speed drops; there is
no no-drops flag. Preserve real rules and declared drop weighting. Authored drop-free fixtures
are allowed only when labeled as such. Hidden contents remain unknown until exposed.

Agents receive only v21 `observe_cpu_recipient`, legitimate bounded own history and independent
randomness. Never expose actual State, seeds, future rival commands, hidden loot, evaluator
counterfactual callbacks or privileged rewards to the agent. Never reconstruct game::State from
Observation. `TacticalScene` is a separate partial prediction with named assumptions.

Use existing cpu/game types in this integration API (equivalent existing aliases are acceptable):

```rust
pub struct History; // At most 32 observation/admission records.
pub struct OwnAdmission {
    pub key: MemoryKey,
    pub execution_tick: Tick,
    pub movement: Option<MovementIntent>,
    pub bomb_accepted: bool,
}
impl History {
    pub fn new(key: MemoryKey) -> Self;
    pub fn observe(&mut self, observation: &Observation, work: &mut WorkBudget)
        -> Result<(), HistoryError>;
    pub fn admitted(&mut self, admission: OwnAdmission) -> Result<(), HistoryError>;
    pub fn remember_decision(&mut self, decision: &Decision);
}
pub struct Proposal {
    pub intent: Intent,
    pub hold_ticks: u8,
    pub execution_tick: Tick,
}
pub enum NoPlan { UnsupportedScene, UnconfirmedStop, NoCompletedCandidate, WorkExhausted }
pub struct Diagnostics {
    pub work_spent: u32,
    pub completed_candidates: u16,
    pub model_updates: u32,
    pub unsupported_branches: u16,
}
pub struct Decision {
    pub proposal: Result<Proposal, NoPlan>,
    pub continuation: Option<EscapeContinuation>, // Opaque candidate, not an admitted fact.
    pub diagnostics: Diagnostics,
}
pub fn decide(observation: &Observation, history: &History,
    execution_tick: Tick, work: &mut WorkBudget) -> Decision;
```

Own exact residual starts only after a Stop actually executes and a resulting observation confirms
that basis. Admission alone, unchanged pose or collision is insufficient. Unknown rival residual,
pending turns and grace stay explicit assumptions. Origin grace follows actual admitted/publicly
matched bomb placement, never bomb acceptance alone; footprint exit permanently ends it.
History rejects wrong keys/regressing ticks; rejected commands never become accepted history.
`movement=None` means no movement input; Stop is explicit. Holds are 1..=12 updates; initial
learning vocabulary uses three updates. The runner binds DecisionId/epoch/serial, allocates manual
IDs, preserves unconditional deadlines, permits one outstanding request/result, discards stale
results and permits only current missing/exhausted requests to cause fallback Stop.

Distinguish ordinary engine rejection, unsupported model scenes and strategic/risk refusal.
Do not inherit every Hard70 strategic veto as an action mask. Acceptance of Bomb input is not
proof of placement. Newly destroyed block cells carry unknown loot; do not simulate exact collection there until
a fresh observation resolves it. Block destruction does not invalidate a rollout that remains
on previously known floor through flame expiry. Reobserve/replan before unknown collection effects; report
support coverage rather than counting unsupported real scenes as successes.

## Search and resource contract

Each decision shares at most 65,536 logical units across all attempts. History ingestion has a
separate allowance at most 8,192. Charge variable scans, motion, blast visits and hypothesis
expansion before work; a nominal model step cannot hide uncharged board scans.
Initial ceilings: eight root programs, beam width four, two fresh-board response hypotheses and
256 physics updates. Include approach/plant/escape/re-engage and continue versus evade/counter-bomb
rival responses. They are hypotheses, never future inputs. Default fuse/flames are 180+30 updates;
a short prefix alone cannot establish bomb value. Require complete nominal plant escape under
named assumptions, reject tails beyond the horizon, score only completed comparable rollouts,
and retain the best completed fallback on exhaustion. Execute the first short chunk and replan.
Occupied-board planting additionally checks a stationary rival, requiring all six response/order
branches within the same allowance; the work ceiling is not increased for that extra hypothesis.
Measure actual feasibility and isolated elapsed percentiles; ceilings are not strength claims.

Reuse small pure blast/fixed-point geometry kernels. Avoid a general simulation rewrite. Verify
supported predictions differentially against real motion, collisions, chain blasts and deadlines.
Unsupported required facts yield a charged UnsupportedScene, never a forged exact prediction.

## Benchmark and promotion

Start beside `live_cpu_evaluation*`: replace its human-seat reference script with challenger,
keep actual CPU owner/runtime.action/Replay43, and label experiment identity in a sidecar, not
false Hard70 provenance. Initial capability screen discloses human-seat/control asymmetry.
Observation publication is sampled at a declared fixed cadence, commands apply on the next
update, and the same configured delay is used for paired contenders. Record exact schedule;
production superiority requires equivalent timing and actual queued-worker integration.

Freeze map identities before tuning. Existing 48 cases remain regression references, not holdout.
Smoke: eight authored cases through full bomb lifecycles. Development: 8 maps × 2 physical spawn
rotations × 2 simulation streams × 2 opponents = 64 episodes/contender. Heldout: 32 disjoint maps
× 2 rotations × 2 streams × 3 frozen opponents = 384. League: Hard70, Standard62, and one fixed
aggressive/reactive script. Stop at first natural result or 10,800 updates; censoring is not draw.
Report distinct map/trajectory groups, not duplicate zero-RNG trajectories as independent samples.

Score is win=1/draw=.5/loss=0, with censored episodes separately reported and paired complete-case
coverage explicit. Require complete terminal coverage before promotion. Report exact position
stalls and loops excluding dead/frozen/declared-wait time; proposed/admitted/physically placed
bombs, complete detonation/survival, visible block contribution and pickups. Keep ambiguous
chain contribution unattributed: current StepEvent does not establish causal block/kill ownership.
Evaluator-only alternative-action replay against frozen recorded rival tape gives bounded rescue
witnesses, not universal survival against a responsive opponent or intrinsic unavoidability; no privileged shaping.
Report model support/refusal categories, work/exhaustion, stale delivery and replay mismatches.

Promotion requires ≥5 percentage-point paired league-score gain and map-clustered 95% interval
excluding zero, no unresolved material stall/death regression, and privacy/input/replay/resource
acceptance. A material regression is >5 percentage points in avoidable-death episode rate or
>20% increase in non-exempt stationary/ineffective-loop updates, with denominators shown.
Do not tune on repeatedly inspected holdout. Inconclusive means retain live Hard70.

## Local learning and verification

Use the same fair observations/actions and real headless engine. Start with small local CPU
policy/history; no privileged critic. Terminal outcome is primary; optional bounded shaping uses
actual recipient-visible progress, never bomb requests. Report raw versus narrowly guarded
proposals and suppression. PettingZoo/RLlib are optional adapters, not prerequisites.
Measure 100,000 engine ticks and 10,000 learner exchanges including serialization/optimizer/memory.
Initial three seeds × 100,000 decision transitions; extend only with reproducible development
signal to ≤1 million/seed. Entire training pilot ≤2 local elapsed hours; no cloud/paid compute.
At three updates/decision maximum is nine million physics updates. No signal is inconclusive,
not proof RL cannot work. Record exact dependencies/checkpoints/sample and elapsed counts.

Acceptance: deterministic smoke and exact shadow/Replay43; hidden-state equivalence; Stop/origin
and accepted-but-absent Bomb; upgrade exposure; differential motion/blast/chain; stale identity,
delayed/missing publication and budget exhaustion. Run focused feature tests, debug/release,
strict lint and repository gates without weakened thresholds. Expensive episodes remain opt-in.
Opt-in test commands:
`cargo test -p grenadiers-core --features cpu-experiments cpu::experimental --lib` and
`cargo test -p grenadiers-server --features cpu-experiments cpu_challenger --lib`.
Promotion additionally requires broader mechanics, real worker load and human playtesting.
Rollback before promotion disables the experiment; live Hard70 stays unchanged.

The opt-in [bounded death-intervention probe](cpu-death-interventions.md) preserves manual requests
and tests movement alternatives in native runtime forks. Its coverage and outcomes remain separate
from policy inputs, ordinary league reports and promotion acceptance.

The optional [local learning bridge](cpu-learning-bridge.md) defines stepped ordinary inputs,
fair feature encoding and exact capped observations. It is not enabled in the production image.

The [dated model-foundation record](../history/cpu-tactical-kernel-2026-12-04.md) describes the
initial bounded motion/history snapshot and its explicit experimental limits.

## Optional joint tactical model

The model admits two living actors with ordinary mechanics and supported basic upgrades. On a
fresh board, eight baseline movement/plant roots share one work allowance. Plant roots model one joint
bomb timeline, Continue/Counter rival hypotheses and both movement priorities through the full
180-update fuse and 30-update flame lifetime. A rival response is a declared hypothesis, not a
prediction of private inputs. Supported existing own and foreign hazards admit joint planting; other
occupied scenes retain movement recovery.

The nearest reachable useful visible basic upgrade takes strategic priority over automatic
rival pursuit. Capacity/range at their configured caps and maximum speed are not useful targets.
Without such a drop, a reachable rival precedes destructible-block approaches. Rival reachability
diagnostics describe geometry independently of the chosen objective. Existing completed winning
candidates still outrank upgrade or approach progress; goal priority is not a safety exemption.
See [ADR 0040](../decisions/0040-useful-upgrade-goals.md).
If supported baseline planning has no completed returnable candidate, a bounded non-plant
approach-and-turn pass considers the nearest admissible junction within three forward cells.
Cadence-rounded turns, including immediate assisted turns, share the existing work allowance;
at most sixteen variants are generated. Only three ordinary movement updates are admitted,
then planning runs again. Every required branch must progress during that prefix and remain
safe through the modeled hazard tail. No bomb anchor or retained-wait exemption is created.
Successful baseline choices, unsupported refusals and failed active renewals retain their paths.
See [ADR 0038](../decisions/0038-projected-approach-turn.md).

For Pickup objectives, candidates with strictly positive target progress in every required
branch during the committed three updates rank after win evidence but before demolition and
later upgrade credit. This is a boolean preference, not raw-distance maximization. When no
candidate strictly progresses, the previous demolition/upgrade/progress ordering remains;
other objectives retain that ordering too. Existing admitted escapes keep their safety priority.
See [ADR 0041](../decisions/0041-pickup-commitment-progress.md).
The existing later progress key still favors the committed prefix before an imagined distant
endpoint. A bounded native witness establishes pickup collection, not general playing strength.
Only fully completed branches are scored. Exhaustion retains the best completed candidate;
unsupported scenes refuse explicitly. Basic upgrades apply after damage, and a bomb retains its
placement-time range. Hidden contents never enter tactical predictions.

These are partial-model guarantees, not playing-strength evidence. The laboratory adapter,
equal-delivery league and promotion acceptance are separate capabilities. Production still uses
the frozen reference controller. See the [joint-model record](../history/cpu-joint-model-2026-12-04.md).

## Retained escape programs

When a straight planting root fails, a bounded two-leg alternative may turn at a cadence-aligned
time and stop after its escape. Both movement priorities and both rival-response hypotheses must
complete safely. `remember_decision` stores the proposed program separately from observed facts.
Only matching ordinary admission and the publicly observed owned bomb can activate that escape.

A newly planted program uses absolute execution ticks, checks every observed hazard again and
remains committed. Speed changes, mismatched placement, missed cadence, stale identity or
unmatched admission invalidate it. Bomb-origin grace still requires genuine overlap and ends on
exit. Its stop tail lasts through flame expiry; there is no invented late re-engagement movement.
History scanning and suffix evaluation retain their existing separate bounded allowances.

An already observed timed bomb can also anchor a recovery program. Its historical placement tick
is separate from the new program's execution clock and residual basis. Reuse requires the
effective accepted movement and matching public hazard at the next observation. The planner
checks a stationary rival during the actual three-update command prefix, rejecting directions
that make no physical progress, and evaluates Continue through the hazard lifetime under both
movement priorities. This is a declared partial response model, not worst-case future safety.
Flame-only scenes retain movement recovery without inventing a bomb anchor.

Each decision revalidates the retained route against all currently observed hazards. Hazard
selection is charged once and reused; exhaustion during a later prefix, bend, rollout or score
retains an earlier fully completed candidate. A validated recovery for an older observed bomb,
regardless of owner, may yield only to a fully completed plant with its own bound escape. Fresh
plant commitments, ordinary movement and exhausted attempts keep the validated route. Live
Hard70 is unchanged.

## Supported occupied-board planting

Joint search admits at most two observed ordinary, unpaused timed bombs and finite visible
flames. Publicly visible own bombs count within that same limit. Own-origin overlap requires an
exact History-derived certificate matching the observed bomb's ID, owner and cell; leaving its
footprint ends grace permanently. During initial admission, other actor/bomb overlaps,
unsupported mechanics or missing required facts fall outside exact admission; uncertain recovery
remains available where its own requirements are satisfied. A new plant must not require multiple
origin certificates that History cannot retain. The strict forecast entry point keeps its original
foreign-only admission; experimental callers explicitly provide owned context. Historical bomb
range is independent of its owner's current range. All bombs share one chain/shielding timeline.

A retained validated escape has a separate renewal entry: up to four observed bombs and no new
hypothetical placements. This is the existing combined simulation limit of two observed plus
two proposed bombs. Initial admission stays at two; neither uncertain fallback nor a retained
commitment can bypass renewal's four-bomb ceiling.

Consecutive supported public views three updates apart can certify a rival still overlapping its
own newborn ordinary bomb. History binds the public bomb's identity, owner, cell, birth, range,
timer and current observation tick. Missing/unpaid ingestion, changed bound facts, unsupported
rules/actors, visibility loss or footprint exit discard the proof; an old overlap cannot recreate
it. Harmless basic upgrades and unrelated bomb detonations do not discard valid proof. Forecast
admission and duel motion consume the same certificate. See the [renewal decision](../decisions/0032-cpu-renewal-contexts.md).

E0 follows movement against old occupancy, old-flame swept damage, pre-pickup/pre-explosion
placement eligibility, joint newborn endpoint damage and pickups. Dead/full/occupied rival
Counter attempts place nothing while retaining their movement hypothesis. Eligible same-cell
requests veto both. Nominal terminal value and endpoints stop in that update. Occupied rollouts
visit every update, including deadlines within the fresh-board shortcuts; demolition value
subtracts the baseline without the newly proposed own bomb and never claims causal ownership.
Insertion grants native temporary grace to every overlapping actor during the simulated prefix.
A new plant is refused if its first publication would still require unproved living
recipient/foreign-bomb or living rival/own-bomb overlap. Dead actors require no renewable grace.

Occupied plant roots retain a cadence-aligned 60-update movement program and a stop tail through
flame expiry. When existing alternatives fail, at most one longer straight candidate per root
targets known floor `bomb_range + 1` cells away. It requires a centered transverse coordinate,
an unchanged first-update placement cell, charged clear-corridor checks and exact speed/residual
travel rounded upward to three updates, with `60 < end_offset <= 180`.

Common placement/range, unchanged escape speed and common actual detonation are required for
binding. Continue, Counter and Stationary must each
complete under both movement priorities. Prefix-only stationary checks cannot prove a later
escape will remain unblocked. Owned programs may deliberately wait behind cover when both model
orders also predict no immediate progress; intentional Stop remains valid. Only complete work is
scored within the original shared ceiling, and the validated recovery survives partial attempts.

An early-chain commitment stores its expected actual detonation separately from the requested
canonical fuse. Actual detonation must follow the first public placement observation, precede
or equal the canonical deadline, and occur after the movement portion ends. Full flame retirement
must fit the validated horizon. Each fresh renewal matches the public bomb's canonical identity
and recomputes its chain time by observed ID. A changed prediction or premature disappearance
invalidates the commitment. At/after expected detonation, a still-present or structurally
reidentified anchor is refused; absence can enter the validated Stop tail while unrelated
hazards remain. Every command still revalidates current hazards through retirement. Canonical
commitments keep their existing behavior. A publication at retirement ends the commitment before
the following execution tick can overrun its lifetime. See the [chain-time decision](../decisions/0033-cpu-chain-aware-escapes.md).

A predicted rival death cannot certify an unfinished own-bomb escape. For a new own plant,
retain the nominal terminal value separately and continue the committed own escape against the
same hazard timeline through detonation and flame expiry. The modeled dead rival stays stationary
and no longer blocks movement. Own death rejects the candidate; budget exhaustion cannot turn an
unfinished safety check into a win. This counterfactual safety check also applies to an E0 predicted
win and does not change the real engine's same-update terminal behavior.

Recovery reuses the admitted stationary hazard scenario rather than rebuilding a broader model
that might mark the actor's current cell as possibly occupied by a moving bomb. Continuation
revalidation makes the same model choice from each new observation. Unsupported contexts can use
the general uncertain forecast only within its admission requirements; renewal bounds and
origin-proof failures remain enforced. Work exhaustion propagates without changing assumptions.
If the existing straight and adjacent-cell turns find no escape, recovery may align toward the
current cell center before turning either way. The switch respects exact movement residual and
the three-update cadence; full motion/hazard checks and later observation revalidation still apply.
Recovery also validates its declared hazard lifetime beyond a predicted rival death, retaining
the nominal value separately.

During an assisted turn, movement residual validation follows the publicly observed heading until
alignment finishes; a requested perpendicular direction does not imply alignment is complete.
Observed recovery retains its deterministic anchor as provenance and validates through the latest
retirement of every admitted bomb and visible flame. Normal earlier-anchor disappearance does not
cancel that candidate while hazards remain. Fresh renewal checks every current hazard against the
stored lifetime and revalidates the route; a later bound cannot silently extend an old proof.
Newly planted own-bomb identity and admission matching remain required.

## Equal-delivery laboratory contract

Keep the original asymmetric queued-Hard70 screen. A separate league uses two human-configured
seats because room configuration requires the creator seat to be human. Lab identities and
reference profiles belong in the sidecar; ordinary actions create HumanAction replay records
with empty CPU provenance. Do not label search outputs as Hard70 plans or change runtime
controller authorization. The authentic reference retains its complete controller, worker,
continuation, combination, route, certificate and admission behavior through a test-only,
default-disabled Driver output sink. A reduced core planner is not the frozen reference.

Publish both recipient-filtered views at the same physical tick, every three running updates.
Controllers receive only their own immutable view and bounded history. Available ordinary inputs
enter the mailbox before the next physical update; peer queued inputs are never observations.
Authentic reference route/certificate delays are intrinsic controller behavior and are reported
separately from shared transport timing. The reactive laboratory policy has no such worker delay.
Search currently plans for observation tick plus one;
additional configurable delivery delays require a new explicit execution contract.

Rotate contender assignment between physical seats on the same generated board. Record map,
actual spawns, simulation stream, per-controller independent RNG identity and reference-source
identity. Each side owns its action IDs, accepted history, leases and diagnostics. Stop at the
first natural result or 10,800 running updates, cancel outstanding work and check exact shadow
and accepted-input Replay43. A cap-only ending is censored, not a draw.

Equal-delivery development uses eight frozen maps × two seat assignments × two simulation
streams × Hard70/Standard62/reactive opponents: 96 episodes per contender, 192 total. The original
128 episodes retain their order; the reactive cases append. The deterministic independent
`aggressive-reactive-v2` policy uses fair observations and accepted-input history to escape
hazards, pressure visible rivals, demolish useful blocks and approach visible basic upgrades.
It plants only with a complete nominal escape and confirms physical placement before retaining
own-bomb origin grace. Its conservative heuristic follower does not promise safety against all
future rival actions. The older clock-driven reference remains an input-boundary fixture.
See [ADR 0034](../decisions/0034-reactive-league-opponent.md) for the frozen policy and work limits.
A frozen reference identity establishes reproducibility, not aggressiveness or playing strength.
When a cramped position has no complete planting escape, reuse that traversal for safe movement
without planting. Retain frontier targets across publications and center before placement;
escape refuges instead stop once the full footprint is safe. A supported newer same-world/seat
view can recover from a rejected publication by rebuilding hazard memory from public facts and
discarding pending placement, route and origin-grace assumptions. Reject wrong recipients before
binding identity. See [ADR 0035](../decisions/0035-reactive-opponent-resilience.md).
Pair contenders on complete case keys, aggregate within maps and expose duplicate physical
trajectories instead of treating seed labels as independence. Keep cold held-out maps untouched
until candidate freeze. This laboratory still requires authentic production-worker integration,
broader mechanics and human acceptance before promotion.

Run the opt-in release comparison with
`python3 scripts/measure-cpu-league.py --release --output target/cpu-league.json`.
The wrapper requires committed source, freezes a content-addressed executable and verifies source
hashes before and after the run. Schema 4 records frozen reactive policy files, build inputs and
per-opponent paired outcomes alongside the combined comparison. `measure-cpu-search.py` retains
the earlier asymmetric capability screen; its results
must not be treated as equal-delivery league evidence.

Current laboratory fields disclose raw stationary updates separately from non-exempt stalls.
`finiteWaitMetrics` classifies only controllable updates: documented finite Stop waits, known
directional commands, or unknown waits. Witnesses require actual Stop admission and committed
authority, with finite scope/epoch/receipt bounds and revocation on replacement or fencing.
Start-of-update eligibility uses native next-update freeze semantics and includes a death-ending
update when the actor was alive and unfrozen. Dead/frozen counts remain separate.
Unwitnessed Stops are unknown, not exemptions or avoidable stalls. Existing raw stationary
semantics stay unchanged, and the broader stall-availability/promotion gate remains incomplete.
Summaries sum counts, take maximum span fields across episodes, and report a null unknown fraction
when no controllable denominator exists. Shared start-capture time is counted once per report;
per-seat time covers lookup/classification, excluding tracker overhead and controller/runtime
work. See [ADR 0037](../decisions/0037-finite-wait-metrics.md).
Search and reactive cost include decision/history ingestion and planning. Legacy authentic timing
starts at planning and excludes queue wait, setup, delivery and synchronous renewals. Its successful
path includes any optional witness callback; the ordinary league supplies none. Preserve that
historical scope. These fields cannot establish resource parity.
An explicit measurement runner records separate authentic submission and recipient-projection
phases. Submission covers observation clone through validation/channel allocation and enqueue
return, including declined attempts. Projection covers each native per-CPU protocol call through
its Result return, counting success/failure; paired laboratory views and Search/Reactive
projection costs are excluded.
The optional `authenticSubmissionCost` sidecar separates setup/running and ordinary/refuge costs
by physical seat for Hard70/Standard62. `authenticProjectionCost` separately records per-seat
setup/running projection attempts, successes and failures. `authenticWorkerCost` separately records
successful nonblocking dequeue and full execution, subtracting diagnostic RNG preparation and
witness callbacks. It separates setup, running and terminal drain, preserves unknown-origin costs,
and reports whether all executed jobs are attributed to actual controller seats/profiles.
`authenticObservationCost` records per-seat setup/running observation and publication-time renewal,
subtracting disjoint test diagnostics and native input-admission calls. Recipient projection and
submission remain separate; per-tick command service and service-time continuation preparation
are outside this observation scope.
`authenticServiceCost` separately measures each executed controller service body, including
continuation preparation/commit and non-running cancellation. It excludes complete native output,
input-fence and manual-ID calls plus disjoint diagnostic work. Error paths close the current seat's
span before propagation; seats skipped by a fatal error get no sample. Counts describe executed
calls, including errors and missing IDs, rather than accepted game actions.
`laboratoryProjectionCost` separately records protocol projections destined for Search/Reactive,
by physical seat and policy identity. It excludes paired views built only for evaluation and
leaves native projection and decision timers unchanged. Setup is zero; the first update-0
projection belongs to running. Attempts include failed protocol calls, and success means an
`Ok` projection, not delivery to a controller. Both eager paired calls retain their original order.
See [ADR 0047](../decisions/0047-laboratory-projection-cost.md).
`laboratoryControlCost` records decision application and each executed movement-lease check by
physical seat/policy. It includes local ID generation, accepted-history recording, validation,
lease updates and ordinary counters; complete native action/publication calls and diagnostic
movement-receipt registration are excluded. Helpers share their caller's span, and errors close
that span before propagation. Setup is zero; update-zero and the death-ending update are running.
The corresponding `sides` row's `controllerTimeNanos` remains the decision/history/planning measure,
including its original internal diagnostics; it is neither copied nor subtracted. Outer program,
refusal, witness-annotation and evaluator diagnostics remain outside the new spans.
See [ADR 0048](../decisions/0048-laboratory-control-cost.md).
`updateCost` groups raw elapsed/event-count vectors by physical seat, policy and applicable phase.
It samples checked cumulative deltas after each completed running update, including zero-work and
death-ending updates; setup and terminal drain remain separate. Nearest-rank p50/p95/p99/max use all
updates, with null quantiles for empty series. Unknown worker origins retain a separate bucket.
Initialization, snapshot/delta/append sampling and aggregation have separate outer overhead spans;
existing phase instrumentation remains included and serialization is outside those spans.
Native legacy planning overlaps worker execution, so it has no duplicate series. There is no
cross-phase CPU total, pooling across episodes or exact clock-overhead subtraction.
See [ADR 0049](../decisions/0049-per-update-resource-distributions.md).
Blocking receive, production threads, empty polls, basis inspection and report aggregation are
excluded. Disabled/default reports omit these sidecars, and production builds omit the instruments. This is partial elapsed cost, with complete
compute coverage false, memory unmeasured and acceptance pending-threshold; see [ADR 0042](../decisions/0042-authentic-submission-cost.md) and
[ADR 0043](../decisions/0043-authentic-projection-cost.md), and
[ADR 0044](../decisions/0044-authentic-worker-cost.md), and
[ADR 0045](../decisions/0045-authentic-observation-cost.md), and
[ADR 0046](../decisions/0046-authentic-service-cost.md).
Run the compact opt-in probe with a release test executable and one test thread:

```sh
cargo test -p grenadiers-server --locked --release --features cpu-experiments --lib \
  game::rooms::roster_owner::cpu_challenger::league::authentic_cost_tests::authentic_cost_compact_release_probe \
  -- --exact --ignored --show-output --test-threads=1
```

The summary retains one warmup and five alternating measured passes across four declared
development cases. Freeze the source and executable, retain the raw summary and machine/toolchain
identity, and run without competing builds. The private summary uses `authentic-partial-cost-v6`
and includes `updateCost` raw series and per-update percentiles. Existing episode totals do not
become per-update percentiles; neither view establishes complete controller cost.
For isolated whole-process peak RSS, use the separate [process-memory capture](cpu-process-memory.md).
Its reports do not establish controller heap or per-phase memory. The [resource assessment](cpu-resource-assessment.md)
keeps measured coverage separate from acceptance criteria and numerical thresholds.
Authentic continuation counters remain separate from Search's `searchProgramDiagnostics`.
Search-only counters classify selected programs, missing selection, actual renewal results and
command phases. Unknown phase includes decisions without selection. Counts describe decision
snapshots, not unique bombs or observed chains; each laboratory decision is tied to a publication.
Optional bounded records expose the selected model program and distinguish requested from bound
expected detonation. Unbound plain plants retain known request facts while geometry and expected
timing remain null. Command phase does not establish physical turn completion; predicted bomb
birth is not placement evidence. See [ADR 0036](../decisions/0036-search-selection-diagnostics.md).
Reactive sidecars classify refusals as unsupported scene, strategic, work exhaustion or other
boundary refusal. Their counters must sum to total refusals and are omitted from other policies.
Optional bounded death traces are evaluator diagnostics, never controller observations, and are
omitted from ordinary reports. Sidecar copying and formatting are excluded from controller timing;
core DTO construction remains part of the timed decision. See the
[dated Search-diagnostics acceptance](../history/cpu-search-diagnostics-2026-12-05.md) for retained evidence.
Opt-in decision traces also retain recipient-visible pickup cells/kinds and actual evaluator
collection seat/cell/kind. A disappearing target alone does not establish who collected it.
The selected map-17 seat-two probe samples bounded 80-decision windows from repeated native
prefix runs; it does not change ordinary reports or expose evaluator facts to planning.
