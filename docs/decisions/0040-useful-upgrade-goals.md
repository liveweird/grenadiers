# ADR 0040: Prefer useful visible upgrades in the offline Search experiment

Status: accepted within the approved CPU experiment.

## Context

The selector currently pursues any geometrically reachable rival before considering visible
pickups. Frozen development results show fewer collected upgrades and weaker conversion against
the reactive opponent than Hard70. These observations motivate an experiment; they do not prove
that pickup priority causes the strength gap.

## Decision

For supported scenes, select the nearest reachable useful visible basic upgrade before falling
back to the reachable rival, then the existing destructible-block frontier. Reuse the existing
policy utility predicate and the recipient's visible actor: capacity and range below their
configured caps, or movement speed below the maximum. Do not duplicate item rules or infer
hidden drops. Preserve existing path-cost and cell tie ordering.

Charge observation scans against the same work allowance before scanning. Keep geometry-based
rival reachability independent of the selected objective. Do not change candidate scoring:
completed winning branches continue to outrank upgrade or approach progress. Existing model
scope, survival checks, candidate completion and work ceilings remain mandatory.

This slice introduces no distance weights, goal memory, map-specific conditions or new public
configuration. It is an offline policy experiment; production Hard70 and frozen references
retain their behavior. Source and executable hashes distinguish candidate revisions.

## Acceptance and interpretation

Test useful versus capped capacity/range/speed, blocked and unreachable drops, deterministic
ties and exhausted work. Exercise real native movement and collection through repeated public
observations and accepted three-update inputs while a rival is reachable. Retain the winning
candidate preference and the distinction between reachability and objective diagnostics.

Freeze committed source and executable, run the existing 192-case development league and
compare all 96 reference-only reports outside the established typed timing fields. Report
pickups, bomb use, outcomes, trajectories and available cost/stationarity diagnostics together.
Keep cold held-out maps untouched. An improvement on known development maps does not establish
promotion; a weaker candidate must not replace the retained best measured variant silently.
Resource and broader stall coverage remain separate promotion requirements.

Current work status belongs only in [BACKLOG](../../BACKLOG.md#single-player).
