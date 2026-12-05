# ADR 0035: Diagnose the frozen reactive opponent's refusal failure

Status: accepted within the approved CPU experiment.

## Context

The frozen `aggressive-reactive-v1` report passes structural checks and preserves the original
128 league episodes, but its 64 additional episodes show roughly 98–99% refused decisions and
no reference wins. Those data do not establish useful aggressive-opponent coverage. Preserve
the v1 source, executable and reports; do not silently tune that identity after measurement.

## Decision

Diagnose the refusal failure using bounded authored ordinary two-player rules10 scenarios and
recipient-filtered observations. Record exact refusal reasons and the first failing transition.
Reproduce the cause before changing production code. Publish changes as a new independent
`aggressive-reactive-v2` identity, frozen before its own comparative run. Do not select fixes by
win rate, use cold held-out maps, raise work limits or disclose private state to a controller.

Retain public-fact-only planning, exact input admission/history, bounded memory and work, explicit
physical placement confirmation, horizon-safe escape priority, earliest-arrival routing and
three-update leases. A transient unsupported observation must not silently poison all later
supported observations. Unknown motion/residual/grace facts remain unknown; re-establishment
needs public evidence rather than invented state. Identify other causes only with concrete
reproduction, not assumptions about the aggregate outcome.

## Acceptance

The sidecar must answer which refusal class occurred and how many decisions it affected. Use
fixed unsupported-scene, strategic, work-exhaustion and other-boundary counters, joined to the
existing case identity and activity counts. Compute them outside policy timing, require their
sum to equal total refusals and omit them from authentic/Search sides; no unbounded labels or
new production telemetry service is needed.

Prove sustained authored activity after the reproduced transition: ordinary movement, useful
demolition/pressure and successful supported bomb escapes across consecutive publications.
Retain stale/world/seat rejection, resource exhaustion, hidden-input twins, chain/alignment and
lease tests. Independent review precedes the clean source freeze. Preserve the original128
recorded actions, schedules and physics; run the new64 with truthful identity, RNG and cost
accounting. Report refusal reasons and activity honestly; a passing replay alone does not
establish a useful opponent. No live AI promotion is authorized by this increment.

Search selection/chain/renewal diagnostics remain the following distinct increment. Status and
priority belong only in [BACKLOG](../../BACKLOG.md#single-player).
