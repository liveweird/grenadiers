# Proposed bounded Program12 task-learning pilot

## Question and prerequisites

Test whether one small policy update sequence improves completion of both owned-bomb-survival
preludes over a fresh policy. This is a task diagnostic, not stronger arena play, learned cue use,
general safety or permission to scale training. Keep the pilot inactive and preserve the frozen
Hard70 and Search comparisons.

Require the accepted [development controls](../history/cpu-clearance-control-2026-12-06.md),
[first training fixture](../history/cpu-training-support-2026-12-06.md) and
[alternating scheduler](cpu-learning-bridge.md#inactive-alternating-task-scheduler) and
[native factory](cpu-learning-bridge.md#inactive-native-task-factory).
A concrete reviewed runner and acknowledgment of the [incomplete historical accounting](../history/cpu-learning-budget-2026-12-06.md)
must precede optimizer execution. The limits below are a proposal, not a renewed allowance.

## Fixed experiment

Use one fresh CPU policy seed 1001, the existing Program12 factory/configuration and one vector
environment. Train only on canonical map 80, simulation 101/opponent 31; alternate east/south
on actual reset. Preserve objective, reward, 3177/25 ABI, native cap 10800 and charged 72-update
prefix. Use no warm start, action mask, reward/architecture change, seed search or held-out map.

Ceilings are eight 64-transition rollouts (512 delivered macro transitions), 128 completed
minibatch optimizer steps, 8192 primitive reservations shared by all phases, and 120 seconds
from the bounded launcher's start including initialization and cleanup. Macro selections,
delivered transitions, reservations, successful exchanges and actual running updates are
separate counters. An unsuccessful exchange still consumes its reservation.

## Required native-factory integration

First verify the trusted factory and scheduler without a model: execute two reference-controlled
task completions on map 80 through maintained `DummyVecEnv`. Its final automatic reset creates
a third charged prefix; close/finalize that unfinished child too. Verify one live engine at a
time, close-before-create, run IDs 0/1/2, child-local generation, terminal observation versus
next-reset observation, all primitive reservations and native replay. Freeze this distinct
integration manifest before one invocation. Bound each requested task by 360 running updates,
the final prefix by 72, total reservations by 288 and its worker watchdog by 120 seconds.
Stop on the first failure without another case, substitution or automatic retry.

## Trial phases and stop rules

1. Evaluate the fresh policy deterministically on the two development-map-11 preludes, directly
   through Gym, with at most 360 running updates each. If both succeed, stop before optimization:
   the baseline is saturated for this question. An externally censored baseline also stops
   before optimization because improvement would be unresolved. Direct evaluation avoids
   vector autoresets.
2. Collect stochastic training rollouts on map 80. Count exposure only from matching objective/
   prelude metadata with `taskSucceeded` and raw task reward 1. After rollout two, stop orderly
   if either mirror has supplied no positive exposure. The stop occurs after all 128 transitions
   and returns enter completed buffers, before optimizing rollout two; at most 16 optimizer
   steps from rollout one may have completed.
3. After an orderly exposure stop or planned collection, finalize the training environment,
   then run the same two deterministic development evaluations if budget permits. Report each
   mirror separately. Require final success on both and improvement over the fresh baseline
   for a narrow positive signal. Censoring, regression or unchanged failure gives no extension.
4. Accept a checkpoint only after all engines finalize and the parent verifies source, phase,
   budget and artifact identity. Protocol, reset, budget, optimizer or finalization failure
   makes collection incomplete and suppresses checkpoint acceptance. No automatic retry follows.

At an external evaluation limit, record external censoring and unresolved native outcome;
never fabricate native truncation, draw or task success. Preserve partial evidence and actual
attempted/completed optimizer counts, including interruption inside an optimizer call.

## Maintained-library boundaries

In pinned SB3, `_on_step` runs before buffer insertion; returning false at transition 128 would
discard that transition. Use a dedicated orderly-stop exception from `_on_rollout_end`, whose
return value is ignored and which precedes policy updating. Test the exact ordering with the
maintained collector, fake environments and unchanged optimizer state. See the
[on-policy implementation](https://stable-baselines3.readthedocs.io/en/v2.9.2/_modules/stable_baselines3/common/on_policy_algorithm.html)
and [callback interface](https://stable-baselines3.readthedocs.io/en/v2.9.2/guide/callbacks.html).

Vector autoreset runs before returning a completed step, including the last requested transition.
Charge/finalize that next 72-update prefix. If it fails, no vector sample has returned; do not
manufacture a buffer transition. Preserve `terminal_observation` separately from the next child.
See the [vector interface](https://stable-baselines3.readthedocs.io/en/v2.9.2/guide/vec_envs.html).

## Deadline, provenance and verification

The existing relative worker watchdog is insufficient by itself for the proposed all-in limit.
Start monotonic and wall deadlines before preparation/heavy imports, calculate remaining worker
time and reserve at least two seconds for termination/kill cleanup. Refuse an exhausted launch.
Measure total actual elapsed time; an overrun cannot be accepted as within budget. Keep legacy
supervision behavior intact and test the new absolute-deadline envelope with controlled clocks.

Keep ABI checkpoint sidecars unchanged. A separate hash-bound run manifest must bind objective,
prefix schedule, reward, cohort, policy/environment seeds, source/dependency/native identities,
limits, actual phase counters, baseline/post outcomes and checkpoint bytes. Compatibility alone
does not certify training provenance; load only trusted local checkpoints.

Before execution, verify fake-learner orchestration, optimizer guards, exposure-stop ordering,
failed autoreset/no sample, partial collection, evaluation censoring, budget exhaustion and
checkpoint suppression after any failed finalization. Unit tests must not invoke maintained
`.learn()`, `train()` or a policy optimizer. Work status belongs only in [BACKLOG.md](../../BACKLOG.md#single-player).
