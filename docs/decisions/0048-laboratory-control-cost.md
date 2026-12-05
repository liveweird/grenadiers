# ADR 0048: Measure laboratory control-boundary cost separately

Status: accepted within the approved CPU resource-measurement work.

## Context

Laboratory Search and Reactive controllers already report decision time through the legacy side
metric. That scope includes controller-local observation/history ingestion, planning and committed
controller diagnostics. Replacing or summing it with another decision timer would double-count work
and change a stable diagnostic contract. Applying a decision and servicing its movement lease cross a
different boundary that includes local control bookkeeping plus native runtime and diagnostic calls.

## Decision

Keep `controllerTimeNanos` and all existing decision, program, refusal, evaluator and trace scopes
unchanged. In the existing explicit cost run, add an optional `laboratoryControlCost` sidecar from the
Search and Reactive sides that were actually constructed. Its rows are sorted by physical seat and
contain controller identity plus setup and running `apply` and `lease` phases. Setup is zero. Running
includes update zero and the update that ends the round, without a synthetic terminal-drain sample.
Search/Reactive pairs remain measurable without native CPU controllers; ordinary runs and cases with
no laboratory side omit the sidecar.

Each phase uses the nine-field `PhaseControlCost`: gross elapsed nanoseconds, native-boundary and
diagnostic exclusions, exclusive elapsed nanoseconds, calls, errors, native action/publication calls
and diagnostic witness calls. Measure the complete boundary method, closing the scope before its
`Result` propagates. Exclude native action/publication bodies and diagnostic witness registration,
while retaining local metrics, identifier, accepted-history and lease bookkeeping in the measured
scope. Search retained-wait annotation and acceptance diagnostics remain outside the boundary.

Select each phase by the actual boundary seat. Preserve paired scheduling: compute both decisions
before applying Search and then Reactive, and stop before the later apply if the earlier apply fails.
Disabled or ineligible work performs no additional clock reads or sample allocation. The scope is
`laboratory-control-v1`; complete controller compute remains false, memory remains unmeasured and
resource acceptance remains pending-threshold.

## Acceptance

Use deterministic clocks to prove exact gross/exclusion closure, success/error accounting,
saturation and disabled behavior at the boundary. At report level, cover zero work, physical seat and
policy identity in both orientations for Search with Hard and Standard references, Search/Reactive
and Hard/Reactive. Prove apply cadence at update zero and every third update, lease cadence on every
running update, and 400 apply plus 1,200 lease calls per laboratory side for a censored 1,200-update
case. Require setup to remain zero and no terminal-only sample to appear.

Compare measured and unmeasured normal report fields after removing only declared timing sidecars and
existing elapsed fields, retaining state, randomness, work, queue, physical fingerprint, shadow and
replay evidence. Treat that as report parity rather than a separate byte-level input capture. Keep
the existing authentic and laboratory-projection compact probe schedules, schemas and prefixes
unchanged. The laboratory probe's full reports gain this additive optional sidecar; the native
24-episode compact schema remains unchanged. Do not run held-out evaluation for instrumentation
alone. Work status belongs only in the [backlog](../../BACKLOG.md#single-player).
