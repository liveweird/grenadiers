# ADR 0049: Derive per-update resource distributions from existing counters

Status: accepted within the approved CPU resource-measurement work.

## Context

Episode totals hide expensive individual updates and zero-work periods. Dividing a total by update
count cannot establish tail latency. Existing phase ledgers and laboratory decision counters already
provide cumulative observations; another set of hot-path timers would change their scopes.

## Decision

Add non-destructive fixed snapshots of native driver and worker ledgers. Preserve enable/take/disable,
clock boundaries and eligibility. Driver snapshots reject open observation/service spans. Worker
snapshots reject visibly incomplete dequeue/execution buckets, but a mutex does not prove complete
job execution: use them only at the zero-worker harness's quiescent, sole-thread pump boundaries.

In explicit cost mode, take a baseline after existing setup resets and sample cumulative deltas at
the end of each completed running update, after both pumps. Include zero-work and death-ending
updates. Index zero denotes the first pre-step running index. Jobs queued during setup but executed
in that first pump belong to update zero; setup totals and terminal drain remain separate.

Validate all counter fields with checked arithmetic, stable maps/identities and existing outcome/
exclusion identities. Reject regressing or saturated inputs and missing expected coverage. Retain
precise collector failure and reject distributions at finalization; do not fabricate zero samples
or change operational-error propagation. Unattributed worker work has its own bucket.

The optional `updateCost` report groups raw nanoseconds and event-count vectors by actual physical
seat, policy and phase. Native phases cover projection, ordinary/refuge submission, observation,
service, worker dequeue and execution. Laboratory phases cover projection, legacy decision time,
application and lease checks. Applicable phases include every completed update; absent phases are
omitted. Reconcile series sums with unchanged running totals and worker lifecycle/queue outcomes.

Use nearest-rank p50/p95/p99 over all values, including zeros: sorted index
`ceil(percent * count / 100) - 1`. Empty series have null quantiles/max and zero totals. Active
updates count positive event counts, independently of elapsed time. Keep episodes, cases, phases
and repetitions separate. Preallocate bounded vectors only when enabled, capped at 10,800 updates,
with one reusable quantile scratch vector. Never buffer jobs or complete per-event snapshots.

Report outer initialization, sampling and aggregation elapsed time separately, outside existing
phase timers. Serialization remains outside those spans. Existing clock/bookkeeping overhead is
still included; no exact overhead subtraction or cross-phase CPU total is claimed. Native legacy
planning time is nested in worker execution and receives no duplicate series. Laboratory decision
time keeps its original internal diagnostics. Complete compute stays false, memory unmeasured and
resource acceptance pending-threshold. Default/production behavior remains unchanged.

## Acceptance

Test non-destructive snapshots, reset/disable/eligibility and incomplete/open spans; quantile ties,
zeros, empty/singleton/even counts, overflow and schemas; checked deltas, maps, cadence, real terminal
and censored cases, unknown origins and exact reconciliation. Preserve untimed reports, state,
RNG/work/queue/trace fields, physical fingerprints, shadow and replay.

Keep the six-case laboratory schedule and full-report probe envelope unchanged, adding the optional
field. Add it explicitly to the four-case native episode DTO and version that private summary to
`authentic-partial-cost-v6`; preserve its prefix, schedule and old fields/scopes. Compatibility copies
remove the new field and normalize only that scope for frozen v5 validation. Freeze source, binary,
capture code and raw repetitions; do not use full-league, training or held-out runs for instrumentation.
Work status belongs only in the [backlog](../../BACKLOG.md#single-player).
