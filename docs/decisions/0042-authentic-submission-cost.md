# ADR 0042: Measure authentic planner submissions as a separate elapsed-cost phase

Status: accepted within the approved CPU resource-measurement work.

## Context

Authentic controller timing currently covers dispatched planning and omits synchronous work.
Whole observation/service spans also contain native admission and evaluator diagnostics, so
wrapping them without exclusions would give a misleading comparison. Submission is a smaller
complete boundary with no such nested exclusions for the existing league profiles.

## Decision

Instrument both actual candidate-submission passes, from before the observation clone until
the controller's submit method returns. Include validation, payload/channel allocation, sender
lock acquisition and the enqueue attempt. Count each call as enqueued or declined; false returns
do not establish a particular rejection cause. Skipped/absent candidates create no sample.
Preserve ordinary-before-refuge queue priority and attribute costs by physical seat.

Use a default-disabled fixed-storage ledger under the existing test/experiment compilation
boundary. Disabled measurement reads no additional clock and allocates no samples; production
builds omit it. Eligibility is checked against actual distinct Hard70/Standard62 controllers.
Timing never enters observations, jobs, RNG choices or policy decisions.

An explicit measurement runner emits optional `authenticSubmissionCost` data with separate
setup/running totals and ordinary/refuge counts. Omit it for disabled or inapplicable seats.
Preserve existing runner defaults, report fields and legacy timing/coverage descriptions.
Report elapsed nanoseconds, including scheduling/lock delays and measurement overhead, not CPU
time. Projection, observation/renewal/service, worker execution, action admission, iteration
samples and controller memory remain outside this phase. Set complete-compute coverage false,
memory unmeasured and resource acceptance pending-threshold; no numeric threshold is invented.

## Acceptance

Use deterministic clocks to test accumulation and disabled behavior. Exercise real ordinary and
refuge calls, successful/declined/full-queue attempts, physical-seat attribution, omitted candidates
and supported-profile checks. Preserve queue order, native on/off input tapes, final state and
RNG/work. Short on/off league cases must preserve all existing non-timing report fields and
shadow/Replay43 results. Missing/inconsistent lifecycle coverage must not produce a partial seat
intersection presented as complete phase coverage.

Freeze a small declared development schedule, warm it once, then retain five measured passes
with fresh controllers and predetermined alternating order. Keep individual repetitions, source,
binary and machine identity, and run the release executable alone on one test thread. No full
192-case rerun or held-out access is required for this instrumentation. Submission records can
later join the complete cost ledger without changing this boundary. Work status belongs only in
[BACKLOG](../../BACKLOG.md#single-player).
