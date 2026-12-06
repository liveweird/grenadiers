# Local learning bridge v1

This contract joins the optional Rust benchmark to the Python Gymnasium adapter. It grants no
production access. The engine owns seeds, real State, queued opponent, ordinary validation and
replay. The policy receives only normalized fair features and its own bounded proposal history.
The [experiment contract](cpu-challenger.md) owns budgets and promotion criteria.

## Process and requests

Start the already-built Rust test binary with its exact ignored interactive test, `--exact`,
`--ignored`, `--nocapture`, `--quiet`, and one test thread. `--quiet` keeps the harness test
name from prefixing the first JSON frame. Do not start Cargo for each environment step.
Requests are limited to 4,096 bytes before allocation grows further.
One process owns one environment. A client sends one JSON line per request, one request at a time:

```json
{"id":1,"op":"reset","arenaSeed":11,"simulationSeed":101,"opponentSeed":31,"updateCap":10800}
{"id":2,"op":"step","action":9}
{"op":"close"}
```

Reset replaces any previous episode. Seeds are byte values; updateCap is 1..10800. Initial
configuration is a 15x13 duel, human-controlled learning seat One and actual queued Hard70 seat
Two, all optional items/environment OFF, real basic drops retained. The source and experimental
controller identity are recorded separately. This asymmetric reference-opponent setup is a
capability screen, not proof of production superiority.

Action is Discrete(10): `action % 5` selects Stop, North, East, South, West; `action >= 5` adds
ordinary Bomb input. Inputs are admitted for the next physical update. Advance at most three
running updates per step, stopping at a natural result or the remaining update cap. Use the same input expiry and
manual-ID validation as the benchmark. Count admission and physical placement separately.

## Responses

Ignore Rust harness noise; each protocol response starts a new line with `CPU_LAB_V1 ` followed
by a JSON object. Echo the integer request id and operation; wrong/stale ids are errors.

```json
{"id":2,"op":"step","featureVersion":1,"features":[],"reward":0.0,"terminated":false,"truncated":false,"info":{"physicalTick":183,"runningUpdates":3}}
```

The example omits feature contents; the real vector must have exactly 1576 finite values in
[-1,1]. Reset returns the initial fair view with reward zero and both flags false. Natural
round results set terminated only. An update cap without a result sets truncated only; never
turn it into a draw. A truncation must return its actual final fair observation for correct
value bootstrapping. Terminal results may retain the last fair vector if no result-phase view
is available; terminal value is zero. The terminal info may add the honest episode report.

Terminal reward: own win +1, own loss -1, natural draw 0. Initially there is no shaping and no
reward for requesting bombs. Terminal outcome is public. Do not put hidden contents, seeds,
private opponent intent or privileged counterfactuals in policy observations or critic inputs.
Optional later shaping must have its own visible-progress definition and be reported separately.

Errors use `{"id":2,"op":"error","error":"invalidAction"}`. Invalid input must not advance
physics. Early exit, malformed JSON, nonfinite features and missing responses fail the run rather
than becoming training samples. The Python side bounds lines to 65536 bytes and exchanges to
15 seconds. Close reaps only its own process. This protocol is local experiment tooling.

## Fair feature layout

Build features from v21 recipient `Observation` alone, never from environment State or seeds.
The eight row-major planes each contain 195 cells in this order:

1. Hard terrain (1 or 0).
2. Visible soft block (1 or 0).
3. Visible ordinary timed bomb: 0 if absent, otherwise `0.01 + 0.99 * remaining/180`, clamped.
4. Visible finite flame: remaining/30, clamped; zero if absent.
5. Visible basic pickup: capacity=1/3, range=2/3, speed=1; zero if absent.
6. Living own actor cell (1 or 0).
7. Living rival actor cell (1 or 0).
8. Remaining game time / 10800, clamped and repeated across the plane.

Append sixteen scalars: own x/y, rival x/y (positions divided by width/height in fixed-point
units), own heading dx/dy, rival heading dx/dy, own/rival speed normalized by the public maximum,
own/rival bomb capacity normalized by the public maximum, own/rival blast range normalized by
the public maximum, then own/rival live bomb count normalized by the same capacity maximum.
Use canonical public maxima, clamp finite values, and retain signed heading components.
The version-one encoder uses speed denominator 5120 fixed-point units/second and capacity/range
denominators 8. Positions divide by board width/height times 1024 units per cell. These are
covered by encoder tests. No private residual,
held inputs, origin grace or cooldown estimate belongs in these features.

Hidden bombs/actors, remote/contact weapons, effects or unsupported overlays fail explicitly in
this initial bridge. Basic upgrades are ordinary real mechanics; the learned policy gets their
visible effects rather than a privileged prediction. Add differential hidden-state-equivalence,
shape/bounds, two deterministic reset, invalid-action-without-advance and natural/truncation tests.

The first policy may use two consecutive feature vectors plus one-hot previous requested action.
Requested input history is not proof of admission or physical placement. Keep policy inference
work (including encoder/history and network multiply-accumulates), timing and guard suppression
visible. A tiny MLP is an experiment, not evidence that these features or weights are sufficient.

## Bounded command programs

The inactive `cpu_learning.action_program` tooling represents short requested command sequences;
it does not change Gymnasium's ten-action space, bridge v1, checkpoints, rewards or live CPUs.
`Movement` uses the existing values Stop=0, North=1, East=2, South=3, West=4.
`Segment(movement, chunks)` and `ActionProgram(segments, bomb_on_start=False)` are immutable.
Segments must be a tuple containing one to three `Segment` values. Each duration is an integer
from one to three; booleans are invalid durations. The sum must not exceed three chunks.
Movement must be a `Movement` member and the bomb flag a boolean. Invalid constructor inputs
raise `ValueError`. Stop segments permit a deliberate wait.

`ActionProgram.compile()` returns a tuple of existing primitive action IDs. It repeats each
movement for its chunk count, adds five to the first action only when `bomb_on_start` is true,
and always appends a final Stop action. Thus every program contains two to four actions and
requests at most one Bomb, with a maximum of twelve running updates. For example,
East for two chunks followed by South for one, with an initial Bomb, compiles to `(7, 2, 3, 0)`.
Compilation is deterministic and has no engine, observation, reward or policy access.

Send each compiled action through an ordinary step exchange, inspect its resulting observation,
and stop immediately on either `terminated` or `truncated`; never send later chunks after either
flag. An exchange may advance fewer than three updates. Compilation neither executes a program
nor certifies escape, admission, bomb placement or safety. A later policy integration needs a
separate action-space identity and evaluation contract.

The shared cases in `server/src/game/rooms/roster_owner/cpu_challenger_action_program_cases.json`
bind Python compilation to native session conformance. Python tests cover validation, bounds,
mapping and immutability; Rust tests exercise the declared primitives through ordinary native
admission, early stopping, exact shadow/Replay43 verification and queue cleanup. Run the Python
suite with the isolated interpreter described in the [learning tools](../../experiments/cpu-learning/README.md).

## Program12-v1 exploration contract

`program12-v1` is a separate, optional action abstraction. Its ordered vocabulary contains 25
programs: idle; four straight directions without Bomb; those four with an initial Bomb; eight
perpendicular turns without Bomb; those eight with an initial Bomb. Direction order is North,
East, South, West. Turn order is North→East, North→West, East→North, East→South, South→East,
South→West, West→North, West→South. Straights use three movement chunks; turns use two root
chunks then one turn chunk. Idle uses three Stop chunks. All append the compiler's final Stop.
Freeze the ordered compiled-action table and its SHA-256 over compact JSON arrays, without
whitespace. Every full program advances twelve updates through four ordinary exchanges.

The optional `ProgramEnvironment` wraps the primitive environment, with any evidence/budget
wrappers inside it. It is not a Gymnasium training adapter. Existing `ProposalHistory`,
`EvidenceEnv` and `BudgetedEnv` cannot be placed outside it unchanged: they assume ten actions
and three-update steps. Existing environments, trainers and checkpoint loaders remain unchanged;
ten-action checkpoints have no interpretation in this vocabulary.

`reset()` returns the primitive fair observation and information. `step(program_id)` returns a
`ProgramStep` with final `observation`, raw `reward`, `terminated`, `truncated`, `elapsed_updates`,
`completed` and a tuple of `primitives`. Each primitive record contains its `action`, resulting
`observation`, raw `reward`, flags, `running_updates`, `physical_tick` and `elapsed_updates`.
Only the unchanged 1576-value fair vector is an observation; diagnostic records are not policy
features. Invalid program IDs raise `ValueError` without dispatch, close or state change.

Inspect every primitive response. Running-update and physical-tick counters must be nonnegative
integers, with zero running updates at reset. For each primitive, both counter deltas must equal
its `elapsed_updates`, from one to three. Program elapsed time is their sum. A short nonterminal,
nontruncated advance is invalid. Stop immediately on either ending flag or an error. Reset or
post-dispatch engine/protocol/counter/budget errors close and poison the owned environment;
subsequent reset/step calls cannot touch it. Close is idempotent. Ordinary episode endings permit
a new reset before close. A program is completed only after four primitives and twelve updates,
never merely after an interrupted prefix.

Raw terminal outcome remains distinct from future discounted return. A later learner must use
actual duration K, not assume a partial program lasts twelve updates: for legacy γ=.995 per
three updates, δ=γ^(1/3), continuation discount is δ^K, with primitive rewards discounted by
their preceding elapsed-update offsets. Full programs have γ^4 continuation discount. Partial
truncation needs an actual-duration bootstrap; unchanged fixed-γ PPO cannot consume this
interface directly. This slice adds no optimizer integration or reward shaping.

The opt-in exploration screen compares uniform primitive and uniform program sampling on the
eight canonical development maps, simulation seed 101, opponent seed 31 and independent policy
RNG seed 1001. Reset the policy RNG for each paired case. Run sixteen episodes total, each with
a 1200-update cap, under one 120-second process-group watchdog. Reserve and count every primitive
exchange; engine-update caps, not macro selections, determine the paired time allowance.
Preserve natural results versus censoring. The parent writes the top-level result, including
incomplete runs. `complete=true` and exit 0 require exactly one record per arm for every fixed map,
matching seeds/cap and successful native finalization. Deadline exits 124; other incomplete runs
exit 125. Kill the worker/engine process group on expiry. Preserve partial records without a
complete paired aggregate. No alternate maps, rotations, sweep, training or held-out use is included.

Report actual updates, primitive exchanges, program selections/completions, action frequencies,
mandatory final-Stop requests and Bomb requests per engine update. Compare recipient-position
changes and distinct observed own cells only after three-update exchanges with neither ending
flag. Count excluded ending and short/partial samples separately; a terminal frame may retain
the pre-result observation and must not add a sampled cell. These are
sampled movement facts, not universal stalls, useful bombing or strength evidence. Retain the
vocabulary, native finalization result and raw case records. Keep `nativeEngine` binary identity
and provenance-file hash/content separate from `pythonSources`, which hashes the new screen,
adapter, compiler and every executed helper. Legacy checkpoint/PPO screening manifests do not
describe this variant. The changed
sampling prior is part of the result, not a controlled-away detail. A future training proposal
must first reconcile aggregate pilot time; a new watchdog does not grant another two hours.

## Inactive aligned-cap PPO interface

`ProgramTrainingEnv` is an optional Gymnasium interface above `ProgramEnvironment`, with primitive
budget/evidence wrappers inside the program executor. It accepts only the 10800-update cap,
starting at update zero. The existing trainer, worker, checkpoint loader, history wrapper and
ten-action environment remain unchanged; this interface is not wired into them.

Its history schema is `program12-history-v1`: previous and current macro-boundary fair vectors
plus a 25-value previous-requested-program one-hot, totaling 3177 values. Reset duplicates the
initial fair frame and clears the requested-program history. Program IDs are integral scalars,
including NumPy integers; reject booleans and out-of-range values before dispatch, then convert
valid IDs to Python `int` for the executor. Diagnostic information never enters policy features.

Every nonterminal transition and every accepted truncation must complete four primitives and
twelve updates. Truncation must occur at the configured full cap and retain the actual final
3177-value observation for bootstrapping. Reject partial truncation rather than invent duration.
Natural termination may end earlier and has zero bootstrap. Propagate mid-program budget or
protocol failure as failed collection, close the environment and produce no macro sample.

For primitive rewards rᵢ with preceding elapsed updates Kᵢ, return
`Σ (.995 ** (Kᵢ / 3)) * rᵢ`, preserving raw terminal outcome separately in diagnostic information.
This is temporal aggregation of existing rewards, not shaping. A terminal outcome in the first,
second, third or fourth primitive has weight 1, .995, .995² or .995³ respectively. PPO uses
`gamma=.995**4`; full-cap truncation therefore receives the correct twelve-update bootstrap.
The final observation must precede any vector-environment autoreset.

The fresh CPU-only PPO factory uses identity `program12-ppo-v1`, the existing two 16-unit hidden
layers per actor/critic, learning rate .0003, entropy coefficient .01 and four epochs. Set
`gae_lambda=.95**4`, `n_steps=64` and `batch_size=16`. These preserve nominal time decay and the
legacy 768-/192-update rollout/minibatch spans; they do not make advantages, entropy effects or
learning trajectories equivalent. Early episode endings shorten actual spans. Macro selections
cannot replace primitive exchanges as the budget unit.

Checkpoint compatibility metadata must bind the policy/history/action identities, vocabulary
digest, featureVersion1, 1576 base features, input3177/action25, cap10800 and discount/rollout
configuration. Validate metadata before loading; reject legacy or mismatched identities and
shapes. Checkpoint metadata is a compatibility check, not permission to load untrusted files.
Preserve the existing rule that checkpoints must come from trusted local runs.
The save/load helpers require `.zip` paths and pair them with `.zip.metadata.json` sidecars.
Bind the checkpoint SHA-256 before library loading; validate both instantiated model layers and
the serialized reconstruction recipe before saving and after loading. Each fresh factory must
receive its own architecture values, without mutable configuration shared between models.

Acceptance uses deterministic fake environments, maintained-library vector/return-buffer checks,
fresh-policy inference and untrained save/reload checks. Do not call `.learn()`, step a policy
optimizer or run `check_training.py`, which deliberately trains three short real-engine seeds.
This establishes technical compatibility only. Idle remains legal and sparse terminal rewards
may still favor idling; neither the exploration screen nor this interface justifies a new PPO
tranche. Aggregate pilot accounting and a distinct justified trial remain separate decisions.

## Inactive owned-bomb-survival skill

`owned-bomb-survival-v1` is a separate task, not a game-win reward or trained opponent. Its pure
observer reads only legitimate public history: own living-cell plane, own live-bomb count,
actual clocks and own requested Bomb inputs. Count feature `1574` represents an integer count
from 0 to 8, divided by eight; the living-own plane is `features[975:1170]`. Retain constant-sized
generation/count/window state.

After initial clock 0, require fresh deltas from 1 to 3. Missing, duplicate, regressing or wrong-generation
observations invalidate the witness until reset. Arm after observing a positive own count; a later zero
starts the empty window. Require thirty actual consecutive zero-count updates. A positive count
or any new Bomb request cancels the window; after a request, require a fresh positive observation
again. A rejected or unseen request cannot create credit. Evaluate success only at a completed
macro boundary with a fresh living actor; never latch it midway through a macro or credit native
ending frames, which may retain stale features. This identifies no bomb and proves no placement,
causality or general safety against other hazards.

The optional skill wrapper composes `ProgramEnvironment` directly, using the shared transition
history/copy/reward helpers. Native reset begins at zero, then executes six charged, replayed
programs. `east-bomb` is `(2,2,2,8,4,4)`; `south-bomb` is `(3,3,3,5,1,1)`. These are two mirrored
tasks: an adjacent east bomb cues South escape, while a south bomb cues East escape.

Require seventy-two actual prelude updates, a fresh living actor near corner center `(1536,1536)`
(within 256 per axis), own count 1 and the expected adjacent visible bomb. Refuse an unsupported
prelude; never adjust pose, substitute a seed or assume exact movement symmetry. Reset returns
the actual post-prefix frame, duplicated with zero requested-program history for the same 3177-value
input layout. Preserve observer prelude history. Native clock remains 72; policy elapsed time
starts at zero separately. The remaining 10728 updates stay aligned to full programs.
Accept cap truncation only after a full four-primitive, twelve-update program at native 10800;
an early or partial truncation closes collection without returning a transition.

Keep task/native facts separate: objective/prelude IDs, task termination/success/outcome/reward,
native termination/censoring/outcome, actual clocks and policy elapsed time. Native outcome is
unresolved until a natural result. Skill success may end an unfinished native game; the next
reset must finalize that prefix with exact shadow/Replay43. Native loss may fail the task; native
win/draw before the witness is an interruption, never skill success. Preserve cap censoring and
collection errors. Temporal task reward is `.995**3` for full-boundary success, the actual
primitive-offset penalty for native loss, and zero for interrupted/censored/running tasks.

Reset/step diagnostics retain bounded relevant public traces (24/at most 4 primitive records)
for independent observer replay. Reset diagnostics also retain the expected adjacent cell and
the actual bomb-plane value checked by the prelude guard. `failure_diagnostics()` preserves
the available public records and this witness when collection raises; the checker records
native finalization alongside the failure. Case artifacts retain each actual task reward,
termination flag and observer progress. These diagnostics are not policy features. Matching checkpoint ABI does not
certify this task's objective, prelude or training provenance.

Native conformance is exactly four fixed cases on development map 11, simulation 101/opponent 31:
each prelude followed by two perpendicular escape programs then idle, and each prelude followed
only by idle. Positive controls require actual target-cell entry, the lifecycle witness and native
survival; negative controls require no skill success and an honest native outcome. Use at most 360
native updates per case and one 120-second process-group watchdog, charging every primitive.
Finalize/replay every case. Retain and stop on a failed prelude or positive witness; no geometry
or seed sweep follows. This validates a task interface, not learning or match strength, and grants
no additional training allowance.

See the [dated task record](../history/cpu-owned-bomb-skill-2026-12-06.md) for native results
and the distinction between center-cell entry, full-footprint clearance and survival.

## Full-footprint reference control

`owned-bomb-clearance-control-v1` is a separate, training-free reference controller for the
unchanged `owned-bomb-survival-v1` task. It uses `m1-public-footprint-v1`: a 15×13 board,
1024 units per cell and a 320-unit half-footprint. The frozen two-move experiment retains
its own identity and failed evidence. Idle negative action patterns are intentionally reused
under the new manifest; they do not supply previously uncollected results for that experiment.

Read the current fair frame from the adapter's float32, 3177-value history. Recover integer coordinates only
within the frozen float32 encoder's conservative rounding bound, `denominator * 2^-24`
(less than 0.001 native unit). Require exact float32 re-encoding, whole-body board bounds,
a living actor and agreement between the decoded center cell and the living-own plane.
Reject unsupported positions; raw float comparisons at tangency are insufficient.

For `east-bomb`, escape South until the actor's top clears spawn cell `(1,1)`:
`ownY - 320 >= 2048`. For `south-bomb`, escape East until `ownX - 320 >= 2048`.
The orthogonal footprint must remain inside the spawn corridor `[1024,2048]`, so its center
must be in `[1344,1728]`. This establishes geometric separation from that one cell, not
general safety from all hazards.

Inspect actual fresh, completed boundaries. While uncleared, select the declared perpendicular
straight program, with at most three escape programs. Failure to clear after the third ends
the case immediately. After clearance, select idle and recheck corridor/clearance at every
fresh nonending boundary; losing clearance fails. A stale native terminal pose cannot establish
clearance or survival. Positive task success requires both a clearance witness and the separate
public lifecycle witness. Native loss/interruption and erroneous negative credit stop collection.

The opt-in checker has four separately named east/south positive/negative cases on development
map 11, simulation 101/opponent 31. Preserve the same native binary, charged prelude, 360-update
case limit, 480 primitive reservations and 120-second process-group watchdog. The case limit
does not fabricate native truncation or a result. Retain normalized coordinates, decoded integer
positions, margins, decisions and escape counts so independent review can reconstruct the
controller. Freeze the new identity and executed source before its single invocation; retain
incomplete failures without a seed/geometry substitution or automatic further run.

This reference control changes no policy input, reward, optimizer, native gameplay or live AI.
Training-cohort support, optimizer allowance and playing-strength evaluation remain separate.
The [dated control record](../history/cpu-clearance-control-2026-12-06.md) retains the fixed
native results, independent audit and runtime acceptance.

## First training-fixture support preflight

`owned-bomb-training-support-v1` checks the accepted clearance controller on the first canonical
training fixture. Keep `owned-bomb-clearance-control-v1`, its geometry, task, reward, ABI and
preludes unchanged. Use `load_cohorts(CANONICAL_COHORTS)` and its existing content, schema and
disjointness checks, then require `trainingMaps[0] == 80`. Do not sort, sample or search the list.

The dedicated opt-in checker fixes map 80, simulation 101/opponent 31 and the same native binary.
It has four new training-support case IDs, ordered east positive/negative then south positive/
negative. Preserve the three-escape bound, 360 running updates per case, 480 primitive reservations
and one 120-second process-group watchdog. Expose no map, cohort, seed or budget override.

Validate the canonical cohort and accepted prerequisite references before engine creation in
parent and worker; recheck source/cohort stability afterward. Bind cohort bytes separately from
executed Python hashes, including `config.py`. Retain the accepted development source/report/audit
references, actual map selection, task/geometry identities and all public/reward/finalization
evidence. Shared runner/report seams preserve earlier CLI defaults and expected fixtures; never
validate map-80 evidence by temporarily relabeling it as a development case.

Stop on the first unsupported prefix, failed positive, false negative credit, protocol/replay or
deadline failure. Retain the incomplete result without another case, substitute map or automatic
retry. A complete result establishes support on this fixed training fixture only. It authorizes
no optimizer execution, remaining allowance, cohort-wide support or strength claim. The earlier
cohort proposal conditioned on the failed two-move control remains cancelled.
The [dated support record](../history/cpu-training-support-2026-12-06.md) retains the fixed
native results, independent audit and runtime acceptance.

## Inactive alternating task scheduler

`AlternatingOwnedBombTaskEnv(factory)` composes fresh trusted task children under
`owned-bomb-alternating-v1`. Actual resets select `east-bomb`, `south-bomb`, then repeat;
seed arguments do not rewind that schedule. The factory must return a newly owned
`OwnedBombSkillEnv` with the unchanged native/task configuration and primitive budget/evidence
wrappers inside it. A factory owns cleanup if construction fails before returning.

The scheduler owns each returned child. It closes/finalizes the previous child before calling
the factory again and retains at most one active child. It preserves the float32 3177-value,
zero-based 25-action ABI, child-local `generation`, task/native flags, rewards and clocks.
Successful resets add a monotonic `runEpisodeId` starting at zero and the schedule identity;
native time remains 72 and policy elapsed time zero after the real child prelude.

Validate spaces, observations, identities, exact boolean ending flags and coherent clocks.
Resets must be nonending; step duration is twelve updates except genuine native termination,
which may be partial. Task-only success and truncation remain full-duration. Collection or
cleanup failure poisons the scheduler and yields no fabricated transition or retry. Terminal
task children remain owned until reset or close; final close is idempotent.

The maintained [SB3 vector interface](https://stable-baselines3.readthedocs.io/en/v2.9.2/guide/vec_envs.html)
automatically resets a completed task before returning its vector step. The returned observation
belongs to the new child; `terminal_observation` preserves the old terminal frame. A future
collector must charge and finalize the extra prelude even after its last requested transition.
If autoreset fails, the vector step raises; it has not returned a sample to the collector.

This component supplies no native factory, optimizer/evaluation runner, checkpoint provenance
or global pilot deadline. It resets no shared budget and establishes no training allowance.
The [dated scheduler record](../history/cpu-alternating-task-2026-12-06.md) retains fake-test
coverage, independent review and runtime acceptance.

## Inactive native-task factory

`NativeOwnedBombTaskFactory(engine_binary, engine_provenance, budget)` composes the existing
native transport, fixed-case environment, evidence, shared budget, program executor and task.
It validates the preserved bridge and canonical first training map before process creation.
Calling the factory with a declared prelude creates its child; construction itself creates no
new budget, resets no deadline and exposes no arbitrary map/seed control.

The returned managed child owns its lifecycle. Only one child may be outstanding. Clean close
must propagate through the entire chain and verify closed, nonbroken, zero-exit native state
before another engine is allowed. Dirty finalization permanently blocks further creation.
Construction failures clean resources before transfer; cleanup failure preserves the original
error and prevents further creation. A raw-engine fallback covers failed delegated cleanup.

The caller supplies the shared primitive budget; child resets still execute and charge their
ordinary preludes. Factory assembly does not establish a source-wide trial deadline, complete
pilot, real factory/scheduler integration or optimizer permission. The proposed integration
precheck must verify that composition before any learning trial.
The [dated factory record](../history/cpu-native-task-factory-2026-12-06.md) retains fake-test
coverage, independent review and runtime acceptance.
