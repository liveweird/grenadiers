# ADR 0046: Measure per-seat CPU command service separately from native game work

Status: accepted within the approved CPU resource-measurement work.

## Context

Observation and worker instruments omit per-tick command service: receiving results, validating
certificates, preparing and committing continuation commands, and maintaining controller state.
Whole-service wall time also includes native game-input operations and test diagnostics.

## Decision

Extend the existing opt-in test-only ledger with fixed per-seat service counters. Measure each
executed controller body in its existing order: teleporter, continuation, route, scheduled stop,
then result polling/application. Close the interval after the body returns and owned temporaries
are released, before propagating errors. Preserve rotation, command priority and fatal short-circuit:
later unserviced seats get no sample. Non-running per-seat cancellation is included; shared witness
clearing, array resets and outer dispatch remain outside. Empty controller lists produce no samples.

Include certificate validation/admission, retained-observation replay, work, RNG and policy-memory
commitment as controller compute. Exclude three complete native calls through service-specific
wrappers: output submission, input fencing and manual-action ID lookup. Record actual calls,
including `Err`/`None`; simulated rejections bypassing a call do not increment its counter.
Retain the existing observation escape-output boundary unchanged.

Subtract disjoint controller/driver diagnostic spans: trace preparation/recording, wait-authority
lookup/annotation and test rejection-flag bookkeeping. Entire native output/fence boundaries already
include their evaluator/receipt work; never subtract it again. Keep real cleanup outside the
rejection-flag exclusion. Reuse fixed controller diagnostic scratch and the injected clock; no
generic profiler, sample vectors or timing data in policy observations/jobs.

`PhaseServiceCost` records gross, diagnostic-excluded, native-boundary-excluded and exclusive
nanoseconds; service/diagnostic calls; and output, input-fence and manual-ID counts. Require
`gross = exclusive + diagnostic + native`. Disabled/inactive instruments read no additional clocks
or allocate samples; production omits them. Preserve every existing report field and timing scope.

The optional `authenticServiceCost` sidecar separates setup/running by sorted physical seat.
Missing lifecycle snapshots, empty/mismatched active maps, inactive-seat costs and invalid
arithmetic remain unavailable. Covered zero-work phases remain valid. These are elapsed intervals
including scheduling/instrumentation overhead, not CPU time. Complete controller compute stays
false, memory unmeasured and numerical resource acceptance pending-threshold.

## Acceptance

Test exact clock arithmetic, all native kinds, disabled behavior, phase separation and early/error
closure. Exercise actual ordinary/manual/refuge, continuation and teleporter paths, physical
fencing after rejection and fatal short-circuit; label injected errors as plumbing coverage.
Keep on/off accepted inputs, state, RNG/work, queue activity, traces, shadow/replay and untimed
reports exact. Reuse current-protocol eligible fixtures and the frozen compact schedule; do not
broaden eligibility or use held-out cases for instrumentation. Status belongs only in the
[backlog](../../BACKLOG.md#single-player).
