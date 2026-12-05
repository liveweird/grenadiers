# ADR 0033: Bind longer experimental escapes to observed chain timing

Status: accepted under the approved CPU experiment.

## Context

The map-37 engine oracle demonstrates a shielding counter-bomb that chains before its requested
fuse. The existing 60-update planting vocabulary cannot reach its refuge, and canonical-only
binding rejects early-chain predictions. [ADR 0032](0032-cpu-renewal-contexts.md) supplies bounded
fresh renewal across public counter-bomb births. Extend the tactical vocabulary and timing proof
together; preserve [ADR 0031](0031-offline-cpu-challengers.md)'s fair-input and promotion boundaries.

## Decision

After existing alternatives fail for an occupied-board planting root, derive at most one longer
straight candidate toward known floor `bomb_range + 1` cells along that root. Require a centered
transverse coordinate and an initial update that remains in the current cell, preserving the
assumed placement origin. Charge corridor scans, derive travel from exact speed/residual, and
round upward to three updates. Require `60 < end_offset <= 180` and a clear, in-bounds corridor.
Reuse the existing two-leg representation with identical directions and a Stop tail. Geometry
only proposes the route; all six response/order rollouts must establish safety.

Store actual predicted own detonation separately from the requested canonical fuse. All six
completed branches must agree on placement, range, unchanged escape speed and actual detonation.
Require actual detonation no later than the requested deadline, movement ending by actual
detonation, and checked flame expiry strictly inside forecast coverage. A nominal rival win
never substitutes for complete own survival. Refuse a chain before public placement activation.
Never accept an unfinished safety suffix merely because the rollout's final offset was reached.

During renewal, match the publicly observed own bomb's identity and canonical timer as before.
Recompute its actual chain time from the fresh admitted scenario using a charged observed-ID
lookup, and require the bound expected time. Unexplained disappearance before that time
invalidates the commitment. At/after expected detonation, a still-present anchor invalidates it;
an absent anchor may enter the validated Stop tail even when unrelated bombs remain. Revalidate
all current hazards through retirement. Absence does not prove flame ownership or skip safety.
Retire early-chain commitments at actual detonation plus flame lifetime; preserve legacy
canonical behavior otherwise.

## Acceptance and boundaries

- Prove the derived 75-update map-37 route physically survives, independently of the existing
  successful 84-update oracle, then prove closed-loop selection and renewal.
- Test six-branch agreement and disagreement, failed/absent placement, changed observed chain
  timing, unrelated bombs after detonation, canonical compatibility and speed changes.
- Exhaustion must preserve a completed fallback. Keep the 65,536-unit allowance, 224-update
  horizon, existing bomb caps, fair observations and ordinary accepted-input replay.
- Keep the candidate reachable when no bend exists; restrict generation to occupied boards so
  fresh-board settle shortcuts cannot skip its movement.
- Run native core/forecast/server challenger debug and release checks, strict feature Clippy,
  rustfmt and repository/source-size gates. Compare frozen development cases; cold held-out maps
  and live Hard70 remain untouched.

Implementation belongs in `core/src/cpu/experimental/` and `core/src/cpu/forecast/`, with nearby
Rust regressions. Follow [CONTRIBUTING](../../CONTRIBUTING.md), including 400-line modules and no
new dependencies. Split binding/candidate responsibilities before extending full modules.
Example commands: `cargo test -p grenadiers-core --features cpu-experiments map37`,
`cargo test -p grenadiers-core --release --features cpu-experiments map37`, and
`cargo fmt --all -- --check`.

## Consequences

This adds a bounded tactical option with explicit timing evidence. It does not add arbitrary
route search, alter scoring, increase resource caps, change requested bomb fuses or authorize
live promotion. Delivery status remains solely in [BACKLOG](../../BACKLOG.md#single-player).
