# ADR 0036: Report selected Search programs separately from attempted work

Status: accepted within the approved CPU experiment.

## Context

Search's aggregate diagnostics count candidate work but cannot identify its selected model
program, expected chain timing or continuation revalidation. Authentic controller counters do not
measure Search. Add diagnostics before changing tactics or running cold held-out evaluation.

## Decision

Add a small immutable typed diagnostic DTO to experimental `Diagnostics`, populated from the
selected `Completed` result. Distinguish projected movement, fresh timed plant, observed recovery
and retained escape. Copy execution tick, movement/manual, root/turn and available absolute
switch/end/retirement bounds, bomb owner/cell/range/birth and confirmed observed ID. Record requested
detonation separately from bound expected detonation; unknown or unchecked agreement stays `None`.
An expected early detonation is a model prediction, not proof of an observed chain or its cause.
Observed recovery provenance is not a new own plant.

Record retained-escape revalidation as not attempted, accepted or refused with the actual `NoPlan`
reason. Preserve that result if another candidate is selected afterward. Absence of a continuation
does not identify a history invalidation reason. Root/turn/stop-tail are command phases at the
execution tick, not claims that physical alignment has finished.

Read existing selected and continuation-binding facts without new forecasts, candidate scans,
hypotheses, work limits, RNG draws or decision changes. A rejected or later attempted candidate
must not overwrite selected facts; no-plan must not leave a stale selection. Bent-plant agreement
already verified by binding may be copied. Plain plants without existing agreement evidence keep
cell, range and expected detonation unknown even when their requested fuse is known. Preserve
those known request facts in the partial bomb DTO without choosing one rival hypothesis.
Expose read-only DTO values,
not mutable model internals.

Copy the result through the server Search adapter into the existing bounded last-80 evaluator
records and cumulative counters. Format and serialize outside controller timing. Preserve ordinary
input history, admissions, physical trajectories, replay, current raw counters and honest cost
coverage. Do not feed evaluator state or outcomes back into controllers.

## Acceptance

Use authored regressions for a selected candidate different from the last attempted candidate;
canonical versus early-chain timing; observed recovery provenance; renewal acceptance/refusal;
root/turn/stop-tail boundaries; and no-plan/unknown facts. Verify unchanged proposals and work
counts, exact action/physical/replay equivalence, debug/release tests, strict feature lint,
formatting, source-size and independent review. Keep modules at most 400 lines.

## Scope boundary

This slice does not classify universal stalls or unavoidable deaths. Admission-associated finite
wait witnesses, conservative cycle metrics, frozen-tape rescue witnesses, isolated resource
measurement and held-out promotion require their separate contracts. Work status belongs only in
[BACKLOG](../../BACKLOG.md#single-player).
