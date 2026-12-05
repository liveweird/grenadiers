# ADR 0045: Separate synchronous CPU observation cost from diagnostics and admission

Status: accepted within the approved CPU resource-measurement work.

## Context

Worker planning time omits synchronous observation ingestion, route validation and publication-time
continuation renewal. Timing the entire publication would also charge recipient projection,
submission, test diagnostics and native game-input admission to this work. Those have different
owners and must remain distinct.

## Decision

Extend the existing opt-in, test-only `cpu-experiments` ledger with fixed per-seat observation
counters. Measure each controller's observation body after recipient projections and before the
submission passes. Include the missing-sequence, unavailable-publication and non-running controller
paths. A wrapper closes the interval on every early return without changing seat order or decisions.

Include synchronous observation acceptance, hazard/intent memory, teleporter/contact/route/pulse
validation, escape following, publication-time continuation grant preparation and adapter updates.
Exclude the complete native output-admission call reached by escape following, retaining surrounding
controller bookkeeping. Separately exclude test-only diagnostic preparation and recording inside
controller methods. Nested work belongs to its outer exclusion once; never subtract it twice.

Record gross elapsed nanoseconds, diagnostic and native-admission exclusions, exclusive elapsed
nanoseconds and their event counts. Require `gross = exclusive + diagnostic + native admission`.
Disabled or inactive measurement performs no additional clock reads or sample allocations.
All instrumentation stays outside production builds and never enters policy observations or jobs.
Keep existing timing fields, actions, work budgets, randomness and queue behavior unchanged.

The optional `authenticObservationCost` sidecar separates setup/running by physical seat. Missing
lifecycle snapshots, empty active maps or mismatched active maps remain unavailable. A covered
phase can have zero calls when no observation occurred. Inactive seats cannot carry costs.
These are elapsed intervals including measurement and scheduling overhead, not CPU time.
Per-tick command service, service-time continuation preparation/commit, lab-policy projections,
per-update distributions and memory remain outside this instrument. Complete controller compute
stays false, memory unmeasured and numerical resource acceptance pending-threshold.

## Acceptance

Use deterministic clocks to prove exact subtraction and closure through early paths. Exercise actual
route/pulse/continuation diagnostics and escape admission, physical seat order, disabled operation
and ledger reset/disable. Keep on/off native tape, state, RNG and work exact, and league reports
identical outside the new sidecar and existing typed timers. Preserve the frozen compact schedule,
all raw repetitions and source/binary identity. Do not run held-out evaluation for instrumentation.
Current work status belongs only in the [backlog](../../BACKLOG.md#single-player).
