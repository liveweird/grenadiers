# ADR 0031: Compare offline CPU challengers before promotion

Status: accepted.

## Context

The utility planner and its safety/admission layers have accumulated fixes, yet observed
passivity and failed escapes remain difficult to distinguish from weak tactics. More scoring
rules alone do not establish stronger play. Search and reinforcement learning are plausible
alternatives, but neither has measured superiority on this game's current rules.

## Decision

Preserve Hard70 as a frozen reference. Build a nondefault `cpu-experiments` laboratory with
separate fair tactical model, ordinary-action benchmark, bounded search and capped local
learning stages. The [experiment contract](../game/cpu-challenger.md) defines supported mechanics,
resource limits, evaluation splits and promotion requirements. Delivery status belongs only in
[BACKLOG.md](../../BACKLOG.md#single-player).

The agent receives recipient-filtered observations and legitimate own history. It never receives
actual State, hidden contents, seeds, future rival commands or evaluator-only counterfactuals.
A partial tactical prediction cannot be represented as a restored authoritative State. Clearly
report unsupported mechanics and risk assumptions instead of silently claiming exact safety.

Keep proposed, admitted and physically realized actions separate. Reuse accepted-input Replay43
without inventing production CPU provenance for an experimental human-seat controller. Initial
asymmetric runs are capability screens; strength claims additionally require equivalent delivery
timing and actual queued-worker integration. Do not copy every conservative strategic veto into
an experimental action mask.

Freeze evaluation maps before tuning. Promote only after a predeclared, statistically supported
league improvement without unresolved material stall/death, privacy, replay or resource
regressions. A failed or inconclusive pilot retains Hard70. Local learning has a two-hour budget;
paid services and cloud compute are outside this experiment.

## Consequences

The laboratory adds test/experiment tooling rather than another live heuristic policy. A small
fair model needs differential physics and uncertainty tests; unsupported common scenes can limit
its usefulness. Training requires reproducible samples and measured bridge/optimizer cost, and
may show no useful learning signal within its cap. Promotion, if earned, receives its own closed
execution/profile boundary, broader mechanics and human acceptance. Before promotion, rollback
is disabling the optional experiment.
