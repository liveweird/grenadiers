# ADR 0051: Separate resource evidence coverage from numerical acceptance

Status: accepted reporting contract; numerical resource-acceptance criteria remain undecided.

## Context

The accepted elapsed-distribution and isolated-RSS artifacts establish different, partial scopes.
Neither defines an approved time/memory ceiling or a complete controller resource comparison.
The existing Search contract does define logical-work and structural limits. Reporting all these
as a single pass would hide missing evidence; requiring every unmeasured allocation category to
be profiled would introduce new obligations without an acceptance decision.

## Decision

Add a pure, standard-library assessment of the accepted v1.3.66/v1.3.67 artifacts. A committed
history manifest pins their digests, source commits, executables and scopes. The tool reads and
validates existing data only: no builds, subprocesses, network, game episodes or profiling.
Changed/malformed evidence, duplicate keys, nonfinite values, invalid numeric types and incompatible
scopes are input errors. Missing coverage remains explicit; missing required files are input errors.

Output `cpu-resource-assessment-v1` separates measured coverage, existing approved limit clauses
and acceptance. Preserve each artifact's source, executable and machine identity independently.
Shared policy names, non-timing parity or a common host do not make different binaries one measured
subject. Do not sum elapsed phases into CPU time, convert RSS to controller heap, divide process
memory by seats, or use episode averages as proof of individual decision limits.

The manifest retains the existing [Search clauses](../game/cpu-challenger.md#search-and-resource-contract).
No new numerical elapsed, RSS or heap thresholds are approved. This contract version rejects
fabricated thresholds and weakened clauses; it has no arbitrary threshold flags or pass path.
A valid assessment reports `resourceAcceptance: pending` and `promotionEligible: false`.
Exit 2 means valid but pending, exit 1 means invalid input with no published output, and exit 0
is reserved for help or future explicitly reviewed acceptance semantics. Publish atomically without
replacing previous output; preserve input bytes. A pending report cannot quietly become a green gate.

## Controller-memory meanings

Retained payload means named inline values and explicitly enumerated owned buffers at a declared
lifecycle boundary. Live elements and reserved buffer capacity are different quantities; include
nested owned storage once. Neither is total allocator usage, overhead or fragmentation. Heap
allocation volume and peak live allocation require allocation/reallocation/free lifetimes, which
snapshots cannot recover. Process RSS retains only [ADR 0050](0050-isolated-process-memory.md)'s scope.

Native ownership spans controller state, queued observation/job, worker execution and delivered
result. Cancellation/channel state and the shared planner must be accounted according to ownership,
not multiplied by seats. Hazard BTreeMap nodes are opaque to exact safe capacity sizing. Laboratory
history, accepted snapshots and action-boundary leases are separate owners. Search's inline Copy
continuations differ from native continuation certificates' nested buffers. Test-only diagnostics
and layout must remain distinguishable from production layout.

## Consequences and acceptance

Unmeasured retained payload, heap, allocation traffic and per-seat/per-phase memory remain distinct
coverage gaps. They do not automatically become mandatory profiling projects. Numerical acceptance
needs a reviewed definition of the required subject, scope, coverage and matching thresholds.
Existing resource/stall/privacy/replay gates still apply before held-out candidate selection and
promotion. Bounded development diagnosis and tuning may continue while acceptance is pending.

Tests cover immutable identities, strict input parsing, deterministic separate-source reporting,
missing coverage, undefined thresholds, pending exit status and publication without replacement.
Independently verify the real accepted artifacts and report. No new performance workload is needed.
The history-work diagnostic's invocation maximum is not a top-level decision total; investigate
cumulative before/after spending separately without weakening the existing history allowance or
claiming a violation without a reachable reproduction. Status belongs only in the [backlog](../../BACKLOG.md#single-player).
