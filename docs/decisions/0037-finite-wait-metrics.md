# ADR 0037: Classify admission-associated finite waits conservatively

Status: accepted within the approved CPU experiment.

## Context

Raw stationary updates cannot distinguish an authorized bomb-escape wait from blocked movement
or an unexplained Stop. Search now exposes selected-program/renewal facts; authentic controllers
retain committed route, pulse and continuation authorities. Measure documented execution waits,
not whether waiting was tactically optimal or a death unavoidable.

## Evidence contract

Add an experiment-only sidecar, separate from ordinary inputs, replay and policy observations.
A finite wait witness identifies seat, world, command epoch, movement receipt, admission and
validation ticks, inclusive first/last execution updates, and source: Search retained tail,
certified route, certified pulse or continuation grant. A witness requires an actually accepted
Stop and successful authority commit; proposals, Waiting labels and validation alone do not
qualify. Exclude certificate/retirement boundaries conservatively.

Keep one current receipt/witness per seat. Accepted replacement movement clears coverage.
Fences, world/epoch changes, authority invalidation/completion and expiry remove coverage.
Rejected actions create none. Receipt overflow disables classification for that seat without
changing gameplay. Recording remains disabled by default and supports zero-authentic-controller
laboratory pairs. All accepted laboratory movement sources must register, including lease Stops.

Read committed authority bounds without validating or planning again. Route coverage ends before
the next transition/certificate expiry. Continuation coverage also ends before the next input,
grant-renewal boundary and hold expiry; a long certificate cannot extend a three-update grant.
Pulse terminal Stop needs existing validated authority associated with its actual admission;
lease expiry alone is not proof. Active authority must still match the witness.

Search coverage requires accepted Stop, actual successful renewal, selected retained escape and
StopTail command phase, bounded by the admitted hold and retirement. A replacement fresh plant,
refusal, bootstrap, basis recovery or lease Stop is not automatically exempt. No new State or
evaluator outcomes enter any controller.

## Counting

Capture only start actor identity/position/alive and next-update freeze facts before each actual
running step, without cloning full State. Reuse native freeze semantics at the next update tick;
current-tick queries differ at effect expiry. Join the receipt after CPU servicing but before
classification of the resulting step.

- Dead at start: excluded; frozen: excluded and counted separately.
- Alive/unfrozen: controllable denominator, including an update ending in death.
- Matching finite witness: witnessed-wait count and bounded source count.
- Active directional command: known non-wait; exact unchanged position counts non-exempt
  stationary, with current/longest consecutive span.
- Stop without proof, missing receipt or unsupported context: unknown wait; count unchanged
  position separately. Unknown breaks the consecutive non-exempt span.

Report all denominators and unknown coverage. Preserve existing post-update `alive_updates` and
`raw_stationary_updates` exactly. Partial coverage cannot establish the promotion stall gate;
unknown is never silently zero or an exemption. Keep storage constant per seat and report
evaluator costs separately from controller timing/work.

## Acceptance and scope

Authored tests cover rejected Stop, admission followed by failed authority commit, same-tick
replacement/fence, route wait/terminal Stop, pulse terminal Stop, continuation expiry without
renewal, Search renewal replaced by a plant, accepted retained tail, witness expiry, freeze
expiry, death on the counted update and unknown Stop. Metrics on/off preserve admitted inputs,
RNG/work, recorded action counts, physical fingerprints, retained replay and terminal result.

Use thin core read-only getters and experiment-only driver receipts, then league classification
and report validation. No new dependency, policy choice, work ceiling or live-profile change.
Keep modules at most 400 lines. Cycle detection and death intervention forks remain separate.
Status belongs only in [BACKLOG](../../BACKLOG.md#single-player).
