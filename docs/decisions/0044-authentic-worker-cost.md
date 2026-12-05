# ADR 0044: Measure queued worker execution separately from legacy planning time

Status: accepted within the approved CPU resource-measurement work.

## Context

The existing timer excludes pre-plan cancellation, budget setup, result construction and delivery.
On successful jobs it includes an optional test witness callback; the ordinary league supplies no
callback. Preserve this legacy placement and report shape rather than silently redefining it.
Full execution also contains test-only RNG snapshot preparation that must not become AI cost.

## Decision

Use an opt-in fixed-storage ledger in the shared planner owner, compiled only for tests with
`cpu-experiments`. Enable it only for deterministic zero-worker pumps. Planner clones share the
ledger; disabled state adds no clock reads or sample allocations. Production worker threads and
blocking receive wait are outside this instrument's scope.

Copy actual originating controller seat/profile into test-only job metadata at both ordinary and
refuge submission. Do not recover exact profiles from the many-to-one policy mapping. Unknown or
mismatched origins enter an explicit unattributed bucket and prevent complete attribution.

Measure successful nonblocking dequeue lock/receive spans separately from job execution. Execution
starts before the by-value execution call and ends after every return and owned-value cleanup.
Include cancellation checks, budget setup, planning, result assembly and nonblocking delivery.
Distinguish pre/post-plan cancellation, failed planning, delivery, full-channel drops and disconnected
receivers. Preserve queue order, work, RNG, inputs and all legacy counters.

Subtract disjoint diagnostic spans for RNG witness preparation and the complete optional witness
callback block. Retain gross, excluded and exclusive elapsed nanoseconds and event counts. Never
hold the ledger lock across execution or callbacks. Basis inspection, empty dequeue polls and report
aggregation remain outside both measured intervals. These elapsed values include scheduling and
measurement overhead; they are not CPU time.

Take/reset fixed snapshots only between completed pumps, separating setup, running and terminal
cancel/drain. Add an optional worker sidecar without changing existing fields or runner defaults.
Keep missing/mismatched lifecycle coverage unavailable rather than intersecting seats. Report
unattributed work explicitly. Complete-controller-compute stays false, memory unmeasured and
resource acceptance pending-threshold.

## Acceptance

Write failing tests before implementation. Use deterministic clocks for exact exclusion arithmetic,
all job outcomes, disabled behavior and unknown origins. Exercise actual ordinary/refuge metadata,
preserve legacy counters and input/state/RNG/work, and verify on/off league shadow/replay parity.
Lifecycle job totals must reconcile with the unchanged aggregate queue report, including final drain.
Reuse the frozen four-case compact schedule and all raw repetitions; record source, executable,
capture and machine identities. No full league or held-out evaluation is needed for instrumentation.
Current status belongs only in the [backlog](../../BACKLOG.md#single-player).
