# ADR 0038: Expand projected movement at bounded junctions

Status: accepted within the approved CPU experiment.

## Context

A frozen map-37 loss rejects all straight roots when a hypothetical counter-bomb crosses a
row boundary. An ordinary fixed-input East-then-North tape survives the real blast. This proves
physical representability for that tape, not robust policy avoidability. Existing movement
roots cannot express the longer non-plant turn; preserve the successful baseline and expand
only its supported no-candidate case.

## Decision

Add projected non-plant approach-and-turn programs. Use them only when supported baseline
planning has no completed returnable candidate and shared budget remains. Do not retry failed
active renewal, unsupported history or exhausted work. No persistent continuation is created;
admit only the ordinary three-update movement prefix and replan on each publication.

For each fixed root direction, require transverse centering and examine the current cell center
plus at most three forward cells. Stop at a blocked corridor cell. At the nearest admissible
junction, consider both open perpendicular directions and the floor/ceiling cadence-three
times around native center arrival. Deduplicate; allow switch zero only within native turn
tolerance, and positive switches at most 60. Require the projected turn position to remain
associated with that junction and within turn tolerance. Never snap position or invent residual.

At most four variants per root, sixteen total. The second leg lasts 60 updates, then Stop;
disable late re-engagement. At switch zero the initial direction is the turn, and the conceptual
root is unused: deduplicate equivalent zero-switch programs across roots. Keep each distinct
initial direction eligible, retaining its first completed variant, and compare using existing
scoring. Positive switches retain per-root grouping. Reuse shared caches, hypotheses,
movement priorities, placement,
damage and progress validation. Charge scans, generation and evaluation to the existing
65,536 allowance; retain forecast horizon 224 and supported-mechanics/bomb caps.

The new program must not settle before its movement ends. Preserve a predicted rival-death
value but validate own survival through offset 222, so early terminal value cannot hide later
hazards. On exhaustion retain only completed candidates. Diagnostics identify projected movement,
root/turn/switch/end and actual initial phase, with no bomb anchor or retained-wait exemption.

## Acceptance and consequences

Test a general two-cell junction, rotations/mirrors, speeds/residuals, current-center switch
zero, cadence floor/ceiling, blocked corridors and bounds. Check real off-center assisted turns,
three-update prefix agreement and progress in every required branch, late second-leg execution,
hazards after rival death, exact budget boundaries and closed-loop progress. Preserve successful
baseline choices, chain escape
regressions, privacy, ordinary admission and exact accepted-input replay.

Nearest-junction-only remains incomplete. Source and binary freezes distinguish this iteration;
keep prior variants and frozen reference policies. Development outcomes and held-out promotion
are separate. Status belongs only in [BACKLOG](../../BACKLOG.md#single-player).
