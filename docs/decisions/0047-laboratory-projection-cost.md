# ADR 0047: Measure laboratory recipient-projection cost separately

Status: accepted within the approved CPU resource-measurement work.

## Context

The paired league eagerly projects both recipient views before Search or Reactive decisions. Native
controller projection already has its own cost sidecar, while evaluator-only companion views are
league infrastructure. Charging every paired projection to a laboratory controller would therefore
mix controller work with native and evaluation work.

## Decision

In the existing explicit cost run, create an optional `laboratoryProjectionCost` sidecar from the
Search and Reactive sides that were actually constructed. Its rows are sorted by physical seat and
include controller identity plus setup and running `PhaseProjectionCost` values. Setup is zero:
publication in running update zero belongs to the running phase. Search/Reactive pairs remain
measurable even when the driver has no native CPU controllers. Runs without a laboratory side omit
the sidecar, as do ordinary league runs.

Time only the raw v21 recipient-projection call for the destination seat of each present laboratory
side. Stop timing before formatting an error, and count both successful and failed attempts before
the result propagates. Preserve the eager projection order, the unmeasured native/evaluator companion
views and all downstream decisions. A failed attempt is not described as a consumed delivery.

The scope is `laboratory-projection-v1`. Complete controller compute remains false, memory remains
unmeasured and resource acceptance remains pending-threshold. Disabled and ineligible projections
perform no added clock reads or sample allocation. The sidecar does not change authentic eligibility,
the native cost ledger, policies, privacy, state, randomness, work or queues.

## Acceptance

Use a deterministic clock to prove exact success/failure closure and prove an ineligible call neither
samples the clock nor changes the projection result. Exercise zero work, running update zero, physical
seat order and policy identity for Search/Hard, Search/Reactive and Hard/Reactive in both orientations.
Require ordinary runs and authentic-only cases to omit the sidecar. Compare measured and unmeasured
normal report fields after removing the declared timing fields, and retain exact shadow and replay
verification. Treat this as report parity evidence only.

Keep the existing authentic v5 compact probe unchanged. Add a separate ignored six-case laboratory
probe using development maps 11, 17, 29 and 31, cap 1,200, one warmup, five alternating measured
passes, fresh controllers and one isolated test thread. It measures the current experimental Search
implementation and does not redefine the separately frozen retained Search executable. Do not run
held-out evaluation for instrumentation alone. Work status belongs only in the
[backlog](../../BACKLOG.md#single-player).
