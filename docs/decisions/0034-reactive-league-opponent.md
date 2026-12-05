# ADR 0034: Freeze a reactive aggressive league opponent

Status: accepted under the approved CPU experiment.

## Context

The equal-delivery league compares Search with authentic Hard70 and Standard62. Its older
clock-driven controller is an input-boundary fixture, not a reactive opponent. Add a distinct
perception-driven policy before candidate freeze and cold evaluation, following
[ADR 0031](0031-offline-cpu-challengers.md). Preserve the measured Search policy and original
128 cases while expanding the comparison.

## Policy contract

Freeze identity `aggressive-reactive-v1` before comparative development runs. It is deterministic,
with fixed directional ties and no RNG draws. Its constructor receives only a seat; decisions
receive recipient-filtered `Observation` and bounded legitimate `AcceptedHistory`. Bind the first
world identity and reject mismatches, stale/unsupported views or exhausted work. No Driver,
State, seed, evaluator, hidden contents or future peer commands enter the policy.

Use independent priorities: escape current hazards and finish the movement needed for an admitted
own escape; plant for a current rival blast threat or useful frontier demolition when a complete
nominal escape through known flame expiry exists; otherwise approach attack positions, frontiers
and visible basic upgrades. Account for the rival's public range when choosing lateral pressure.
Replan on obstruction, changed hazards or upgrades. Confirm physical placement from subsequent
public facts; admission alone never creates a bomb or origin grace. Once a safe refuge is reached,
spare capacity may be used for another independently validated plant.

Use one bounded earliest-arrival traversal over known floor and at most one hypothetical own
placement per decision. Preserve 65,536 planning units, 8,192 ingestion units and horizon 224.
Charge scans, expansion, interval checks and retained-memory work before promotion. Memory is
bounded observed facts, own receipts, goals/escape state and progress. Future rival movement,
trapping and approximate conservative route following remain heuristic, not six-branch safety.
Keep unknown facts unknown; no observation rewriting from test State. Support the laboratory's
two-player ordinary timed-bomb/basic-upgrade rules; optional mechanics remain outside its scope.

Share public forecast, geometry, domain types and work accounting. Do not call Search's decision,
History or program selection, or Hard70/survival policy selection. No core visibility changes,
dependencies, resource increases or live profile changes are required.

## Stable internal seams

The policy lives in `cpu_challenger_reactive*.rs` under `server/src/game/rooms/roster_owner/`:

```rust
pub(super) struct ReactiveController { /* bounded private policy state */ }
impl ReactiveController {
    pub(super) fn new(seat: SeatId) -> Self;
    pub(super) fn work_spent(&self) -> u64;
}
// Implements the existing ChallengerController trait, unchanged.
```

Extract existing Search action handling into one concrete `HumanActionBoundary` in
`cpu_challenger_league_input.rs`. It exclusively owns seat, accepted history, manual ID, movement
lease and admission/refusal/Stop accounting. Its `history()` is read-only. `apply()` receives the
ordinary decision and timing plus mutable side metrics, returning movement/bomb acceptance;
`service_lease()` preserves expiry behavior. Search/Reactive wrappers own policy timing/work and
diagnostic capture. Preserve Search's current action order and all refusal paths exactly; add a
small acceptance result if necessary, not a general tournament framework.

## League and artifact compatibility

Add the third reference with optional authentic CPU-profile selection. Preserve original
controller creation/pump order and trace attribution for authentic seats. For two laboratory
policies, capture both recipient views before either decision/admission. All actions remain
ordinary HumanActions, cadence three, mailbox delay one and explicit leases; CPU provenance stays
empty. Reactive has its own identity and a null RNG fingerprint. Report its actual timing scope
without inventing intrinsic worker delays or authentic continuation counters.

Append 64 episodes (32 paired cases) after the original 128, keeping old keys, seeds, relative
order and labels: 96 episodes per contender, 192 total. Use a genuine three-way reference key.
Measurement schema version 2 records frozen policy identity/file hashes and immutable binary,
with per-opponent outcomes/paired differences alongside the combined comparison. Preserve honest
censoring, duplicate-trajectory grouping and cost coverage. Remove only the resolved missing-
reactive-opponent limitation. No held-out maps 160–191 and no policy tuning after seeing results;
strategy changes require a new policy identity.

## Acceptance and ownership

- Policy fixtures must react differently at the same tick when bombs, rival position/range or
  demolition opportunities change. Prove actual pressure planting, demolition, spare capacity,
  failed placement, physical escape, assisted turns, speed upgrades, chains, stale observations,
  charged exhaustion and hidden-state-equivalent decisions using authored cases before freeze.
- Both seat rotations use ordinary admission/lease expiry with exact shadow and Replay43.
  Existing 128 cases retain deterministic action/schedule/physical evidence; wall-clock fields
  are excluded from equivalence. The frozen 192-case run has complete per-reference accounting.
- Run focused server feature tests in debug/release, strict workspace feature Clippy, rustfmt,
  repository/source-size and applicable default-image checks. Examples:
  `cargo test -p grenadiers-server --locked --features cpu-experiments --lib cpu_challenger`
  and the same command with `--release`. Use the shared absolute Cargo target.

Policy writer owns only new `cpu_challenger_reactive*.rs` files/tests. Integration writer owns
module registration, `cpu_challenger_league*.rs`, common boundary and league wrappers. Coordinator
owns measurement scripts/tests, docs, version, Git and release. Keep source modules at most 400
lines and follow [CONTRIBUTING](../../CONTRIBUTING.md), including explicit worktree/branch checks.

## Consequences

This adds independent pressure and evaluation coverage, with no required win rate. Non-exempt
stall/avoidable-death metrics and Search's chosen-plant/chain/renewal/phase diagnostics are a
separate increment. Isolated complete resource measurement follows separately. Neither the new
opponent nor an aggregate development result authorizes promotion. Status lives in
[BACKLOG](../../BACKLOG.md#single-player).
