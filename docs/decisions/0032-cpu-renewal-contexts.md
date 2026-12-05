# ADR 0032: Renew experimental escapes across supported bomb births

Status: accepted under the approved CPU experiment.

## Context

[ADR 0031](0031-offline-cpu-challengers.md) requires fair observations, ordinary inputs and
bounded planning. A completed planting rollout can contain two observed bombs and two newborn
bombs. Its next real publication can therefore contain more bombs than initial admission's
two-observed limit. A rival may also still overlap its own newborn bomb. Refusing that already
modeled publication discards the escape and lets the ordinary input lease stop the actor.
An engine regression demonstrates death after this refusal while the validated route survives
against the same rival commands. Current overlap alone does not establish bomb-origin grace.

## Decision

Separate initial scenario admission from renewal of a retained validated escape. Initial
admission retains its two-observed-bomb limit. Renewal may admit up to four observed ordinary
stationary bombs, with no additional hypothetical placements. Four is the existing maximum
combined rollout size, not a larger tactical simulation. Keep the 224-update horizon, interval
limits and shared 65,536-unit decision allowance. Every renewed command needs fresh validation;
never extend an input lease merely because a previous route was accepted.

History may derive one bounded rival-owner birth-grace certificate from consecutive observations
at the declared publication cadence. Require the same world, actor identities and supported
immutable items-disabled rules, complete visible bomb knowledge and no supported displacement
or grace-clearing mechanic. The ordinary, unpaused stationary bomb must have been absent from
the previous observation, have a birth tick within the observed interval, and still overlap
its living owner. Bind its ID, owner, cell, birth, range and timer facts.

The engine grants origin grace on insertion, prunes it on footprint exit and blocks ordinary
reentry. Under the checked interval, a still-overlapping owner therefore retains birth grace.
Carry the certificate only while those facts and overlap persist. Invalidate on exit,
disappearance, changed identity/rules, incomplete visibility, chronology failure or unpaid
history ingestion. A failed transactional ingestion must not make old evidence usable for a new
tick. Never reconstruct grace from an old bomb's overlap after losing the certificate.

Use the same certificate in forecast admission and duel-motion initialization. Preserve unknown
actor facts and existing own-origin admission matching. Recipient overlap of a foreign newborn,
or rival overlap of a newly planted own bomb, needs separate evidence. For this slice reject
plant candidates whose modeled first publication needs either unsupported overlap. This is a
model-support restriction; native bomb placement rules remain unchanged.

Pending turn alignment retains the actor's public actual heading. Use that heading's centerline
when validating a known movement residual; the requested direction can differ until alignment
finishes. For observed recovery, separate the original anchor's provenance from validation
lifetime. Cover all admitted bomb timers and visible flame expiries, keep a candidate past normal
earlier-anchor disappearance, and require fresh paid validation within its stored retirement.
A newly later hazard cannot silently extend that proof. New-plant binding remains exact.

## Acceptance

- Convert the real-engine refusal/death reproduction to require successful renewal and physical
  survival through the same bombs' flames, with the same rival command tape.
- Permit three/four observed bombs only through retained-escape renewal; reject five. Initial
  admission and hypothetical-placement totals remain bounded as before.
- Test birth, retention, exit and blocked reentry against the real engine; reject preexisting
  overlap, missing prior observation, changed ID/owner/cell/timer and unsupported intervals.
- Prove exhausted ingestion/planning cannot authorize unproved movement. Charge retained-history
  scans and new validation work before promotion; preserve transactional failure behavior.
- Run focused core tests in debug/release, strict feature Clippy, repository/source-size checks
  and server challenger regressions. Use the existing frozen development comparison for outcome,
  replay and boundary evidence; do not touch cold held-out maps.

Implementation belongs in `core/src/cpu/experimental/` and `core/src/cpu/forecast/`, with Rust
regressions beside those modules. Follow [CONTRIBUTING](../../CONTRIBUTING.md), including rustfmt,
400-line source limits and no new dependencies. Example focused verification:

```sh
cargo test -p grenadiers-core --features cpu-experiments owned_context_executability
cargo test -p grenadiers-core --release --features cpu-experiments owned_context_executability
cargo fmt --all -- --check
```

## Consequences and boundaries

This closes a known transition within the modeled response set. It does not guarantee every
four-bomb renewal fits the work allowance, or cover later unmodeled rival actions. Longer planting
macros, chain-aware binding, ranking changes and live promotion remain separate work. Keep live
Hard70 unchanged. Only public observations and legitimate own admissions may feed History; no
server State, hidden contents, rival accepted inputs or evaluator counterfactuals are available.
Delivery status stays in [BACKLOG](../../BACKLOG.md#single-player).
