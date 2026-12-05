# ADR 0043: Separate authentic recipient-projection elapsed costs

Status: accepted within the approved CPU resource-measurement work.

## Context

Submission-only timing omits the protocol projection that creates each authentic controller's
observation. The paired league helper also projects views for scheduling, traces and laboratory
controllers. Charging those extra views to authentic AI would double-count evaluation work.

## Decision

Time each actual per-CPU protocol projection in the native driver, from immediately before the
protocol function call until its Result returns. Record elapsed nanoseconds and attempted,
succeeded and failed calls by physical seat. Preserve every protocol branch, error conversion,
projection order, observation and downstream controller behavior. Exclude publication selection,
collection into the observations vector, subsequent observation/renewal/service and paired league
projections. Search/Reactive consumed-projection costs remain unmeasured in this slice.

Extend the existing opt-in fixed-storage authentic ledger and lifecycle snapshots. Reuse its
actual-profile eligibility checks, physical-seat bitmap, clock handling and reset/disable paths.
Rename internal ownership to authentic cost; preserve the serialized submission sidecar unchanged.
Add a separate optional `authenticProjectionCost` sidecar, with setup/running totals and the same
strict lifecycle coverage checks. Disabled/default execution reads no additional clock or sample
allocation; production omits instrumentation. Timing never enters policy observations or jobs.

Projection totals include allocation, scheduling delays and instrumentation overhead. They are
elapsed time, not CPU time. Complete-compute coverage stays false, memory unmeasured and acceptance
pending-threshold. Existing partial timing fields retain their scopes; neither this addition nor
the sum of the two measured phases establishes total resource parity.

## Acceptance

Use deterministic-clock success/failure/disabled tests, actual native projection attribution,
physical seats and lifecycle/early-return cases. Preserve native on/off input tapes, state, RNG
and work. Four on/off league scenarios must preserve normal non-timing report fields and exact
shadow/replay while validating both sidecars and omission for inapplicable seats. Missing or
inconsistent coverage must not be hidden by intersecting seat sets.

Reuse the declared four-case compact schedule: one warmup, five alternating measured passes,
fresh controllers, cap 1,200 and one isolated release test thread. Retain all repetitions for
both phases and freeze source, executable, capture code and machine/toolchain identity. Do not
rerun the full league or access held-out maps for instrumentation alone. Work status belongs
only in the [backlog](../../BACKLOG.md#single-player).
