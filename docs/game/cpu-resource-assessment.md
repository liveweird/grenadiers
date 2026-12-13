# CPU resource evidence and acceptance

The offline resource assessment reads the accepted elapsed-distribution and process-RSS artifacts.
It reports what they establish and what remains undecided. See
[ADR 0051](../decisions/0051-resource-evidence-assessment.md) for the reporting contract and the
[Search/resource clauses](cpu-challenger.md#search-and-resource-contract) for existing limits.

## Evidence is separate from acceptance

Per-update elapsed phases are measured within their declared scopes; they cannot be summed into
complete controller CPU time. Isolated peak RSS covers the whole Rust child and its harness,
including the possible clean-launcher accounting floor on Linux. It does not establish controller
heap, retained allocations or allocation traffic. No approved elapsed or memory ceilings exist yet.

The assessment preserves each artifact's source, executable and machine identity. Policy labels
and untimed parity do not make different executables a single measured subject. Evidence for the
current experimental alternative is not a resource comparison for the retained best Search binary.
Existing episode work aggregates and invocation maxima do not prove every top-level decision limit.

This reporting contract has no acceptance pass path. It records existing clauses, measured partial
coverage, unmeasured categories and explicit pending reasons. Unmeasured categories are not all new
mandatory profiling projects; the required subject, coverage and numerical thresholds need a
separate reviewed acceptance decision. Pending resources continue to gate held-out candidate
selection and promotion, while bounded development tuning and diagnosis may proceed.

## Proposed measurement for a frozen candidate

Freeze the candidate's source, executable, policy switches, workload and host. Verify
ordinary admission, exact replay and the established Search and history work limits before
collecting elapsed time. Match measurements to the frozen subject even when two variants
produce the same game behavior.

In the offline release harness, compare authentic Hard70, retained Search and the frozen
candidate with the same map, seat, opponent, seeds and update limit. Start with the
[map-11 matched workload](../history/cpu-matched-resource-2026-12-13.md). Include full
development matches that exercise enabled extensions. The opening workload alone may
finish before those paths run. Balance policy order. Measure whole-process peak RSS in
serial fresh processes with optional cost instrumentation disabled. Preserve the phase
timing scopes and report distributions and event counts for each phase. Record setup and
drain costs separately from running updates.

After real worker integration, reuse the [owner reference workloads](performance.md#workloads)
with active CPU seats and shared planning workers. Include a bounded completion, reset
and cancellation case. Record queue wait, worker execution, result-to-admission age and
owner work separately. The existing runtime tick p99 of at most 8.33 ms and observed
owner publication lag p99 of at most 50 ms retain their original scope, along with frame
size, ordinary admission and cleanup limits.
The [native Hard70 reference](../history/cpu-native-owner-load-2026-12-13.md)
runs one and eight real roster owners on a shared pair of planning threads.
The [Search shadow experiment](../history/cpu-native-search-shadow-2026-12-13.md)
adds frozen Search decisions to that worker topology and measures delivery
at the next live update. The [controlled application](../history/cpu-applied-search-worker-2026-12-13.md)
compares ordinary admission on native Search workers against synchronous
Search with a per-result barrier. The candidate's paced, applied workload
remains the subject of the runtime acceptance decision. The [paced Driver experiment](../history/cpu-paced-search-worker-2026-12-13.md)
samples ordinary Search and Hard70 application on one shared pool during one
supported two-seat match. Its Driver timing excludes the production owner command
loop, registry and sockets. The [paced room-load comparison](../history/cpu-paced-search-room-load-2026-12-13.md)
runs one and eight such matches on a pair of shared workers in separate
fresh processes from the same executable. The [renewal-prefix comparison](../history/cpu-search-renewal-prefix-load-2026-12-13.md)
measures owner preparation and fallback admissions alongside worker
delivery with the optional renewal enabled and disabled.
The [workerless renewal comparison](../history/cpu-search-renewal-workerless-2026-12-13.md)
tests a full bounded queue and a sender disconnect under controlled service.
The [consecutive renewal comparison](../history/cpu-search-renewal-consecutive-2026-12-13.md)
tests whether two or three fresh checks preserve the same escape under repeated misses.
The [occupied mailbox comparison](../history/cpu-search-renewal-occupied-mailbox-2026-12-13.md)
keeps the previous cancelled job pending while two fresh owner-only renewals are admitted.
The [native owner lifecycle experiment](../history/cpu-search-native-owner-lifecycle-2026-12-13.md)
uses a real roster owner and native worker with paused game time to verify retirement through
resume, the next round and cleanup.
The [owner replay proof](../history/cpu-search-native-owner-replay-2026-12-13.md)
verifies exact Replay43 from those actual accepted operations.
The [repeated load comparison](../history/cpu-search-renewal-repeated-load-2026-12-13.md)
samples three fresh eight-room processes per renewal mode. Queue and worker timing still
describe timely results, and each cohort starts on one synchronized clock.
The [transport observer](../history/cpu-search-renewal-transport-observer-2026-12-13.md)
includes missed jobs and compares two synchronized samples with two evenly staggered
samples. It attributes dequeue timing to the actual owner poll interval.

The acceptance decision still needs a reference host and supported load, CPU decision
and job latency limits, missed or stale result limits, an RSS limit and required lifecycle
duration. It also needs to specify whether the whole-process RSS and ownership evidence
cover the required scope. Include controller allocation measurements only where the
decision requires them. The work ceiling and native queue capacities remain structural
limits. The timing samples give measurements for the workloads they describe.

## Run the offline assessment

Keep the accepted v1.3.66 and v1.3.67 measurement files in their recorded local `target/` paths,
or supply their locations explicitly. The committed history manifest pins accepted digests and
identities; replacing it is a reviewed evidence change, not threshold configuration.

```sh
/Library/Developer/CommandLineTools/usr/bin/python3 -B scripts/assess-cpu-resources.py \
  --update-cost target/cpu-update-distributions66-measurement.json \
  --process-memory target/cpu-process-memory67-measurement.json \
  --output target/cpu-resource68-assessment.json
```

Use a supported explicit Python interpreter on Linux. The tool does not launch a game, build,
profile or contact any service. It preserves inputs and refuses to replace existing output.
Exit 2 means a valid **pending** assessment; exit 1 means invalid input and no published report.
Help exits 0. No arbitrary budget/approval flags can turn partial evidence into acceptance.

## Memory ownership contract

| Owner or quantity | Required distinction |
| --- | --- |
| Native controller | Latest observation, policy/hazard memory and retained routes/continuations are distinct owned state. |
| Queued/in-flight/delivered planning | Observation transfer, cloned hazard memory, cancellation/channel state and returned plan span different lifecycle boundaries. |
| Shared planner | Its Arc-owned queue/workers are shared; do not charge the allocation once per seat. Queue/channel capacities are structural bounds, not time/memory acceptance budgets. |
| Laboratory controller/boundary | History, accepted snapshots and input-boundary leases are separate owners; inline Copy continuation values do not own the native certificate's nested buffers. |
| Selected retained payload | `len × size_of(T)` describes live element payload; `capacity × size_of(T)` describes reserved payload capacity. Include nested owned buffers without double counting. |
| Allocator usage | Container node storage, allocator overhead, fragmentation and short-lived allocations are not established by payload counts or snapshots. |
| Test instrumentation | Test-only fields, diagnostics and traces do not establish production object layout or controller heap. |

Source ownership boundaries are in the [native controller](../../server/src/game/rooms/cpu/controller.rs),
[worker](../../server/src/game/rooms/cpu/worker.rs),
[Search controller](../../server/src/game/rooms/roster_owner/cpu_challenger_search.rs) and
[continuation types](../../core/src/cpu/routing/continuation_types.rs).

A future memory measurement must name its owners, lifecycle boundary, shared-allocation handling
and omitted storage before claiming a quantity. `size_of::<CpuController>()` in a test build or
RSS divided by player count cannot establish controller heap. Allocation volume needs lifetime
observations, not snapshots. The history diagnostic's maximum covers an individual budget invocation. Current checked-input
bounds keep charged top-level history work within the existing allowance; cumulative regressions
cover recovery and maximum collections. This concerns recorded logical units, not complete
computational charging, CPU time or memory. See the [qualified verification](../history/cpu-history-work-2026-12-06.md). Current work status belongs only in the [backlog](../../BACKLOG.md#single-player).
