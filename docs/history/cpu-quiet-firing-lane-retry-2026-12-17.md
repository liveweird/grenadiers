# Retrying a quiet firing-lane approach

## The first approach

The [previous trial](cpu-map37-firing-lane-2026-12-17.md#geometry-based-rule)
started the geometry-based approach on Map 37 at execution 8143. It
selected three movements, then stopped for the rest of the round. The
replay with the permanent-stop rule is the comparison for the retry.
Search takes South leases at 8143, 8146 and 8149. At 8152 the planner
reports `UnconfirmedStop` and admits Stop. The ordinary East move at
8155 follows a gap in the approach's three-update cadence. The attempt
ends as `NonContiguous` at that decision.

The retry uses the same ordinary movement and plant proof. After falling
back, it can start a fresh approach when a visible bomb or flame has
cleared, or when it derives a different rival cell or sole open outlet.
A fresh approach still needs the ordinary reversal, actual progress and
the bound on successive leases. Any extra plant still needs a completed
all-branch win.

## Native computed attack

Both arms start from the [previously verified interception replay](cpu-map37-firing-lane-2026-12-17.md).
They share the earlier bomb at 8683 and have identical physical steps and
accepted inputs through observation 9018. The evaluator enables the quiet
firing-lane rule from 9019 through 9300 in the trial. The trial derives the
outlet `(11,7)` and computes the North-then-West escape from visible terrain.
It accepts eight re-proved moves and places the range-three bomb at 9043.
The plant completes all four ordinary branches in 33,921 work units.
The bomb is the sole detonation source at 9223, eliminates Hard70, and
leaves Search alive in `(10,5)`. The paired control draws. With the window
limited to 9019 alone, the trial accepts one move and ends as `OutsideWindow`.

The window isolates the previously verified opening. The unconstrained
Map 37 retry still ends after one approach and draws with fingerprint
`c1a307ed4fcd00ff`.

## Development comparison

All 24 Maps 17 and 41 labels preserved their physical fingerprints and
outcomes. Across all 96 labels, every fingerprint matched the incumbent
quiet firing-lane rule. The score stayed at 61 with 26 wins and 70 draws.
No natural case started a second approach or selected the extra plant.
Total focal planning work increased by 154,928 units. The retry remains
in development history.

Focused state-machine tests exercise a visible hazard clearing, a changed
outlet context, and consumption of the hazard signal. The permanent-stop
control rejects both ways of starting a second attempt.

## Reproduction

Start from the [Map 37 firing-lane fixture](cpu-map37-firing-lane-2026-12-17.md#reproduction)
and apply the [quiet firing-lane retry fixture](fixtures/retained-search-quiet-lane-retry.patch)
using `git apply --unidiff-zero`. Run the following selectors with Rust
1.99.1 in the resulting source tree.

```sh
cargo test -p grenadiers-server --features cpu-experiments --lib \
  selected_quiet_lane_retry_ -- --ignored --nocapture --test-threads=8
cargo test -p grenadiers-core --features cpu-experiments --lib \
  quiet_firing_lane_retry_tests
```

Two state-machine tests and ten native selectors passed. Local evidence
lives under `target/challenger-lane-retry/`.

| Evidence | SHA-256 |
| --- | --- |
| Final checks, `verified.log` | `a5b94095a105f8ad8c3a0de8bb7babbdff0f522a31e1af6259bee9893fc00082` |
| Development comparison, `verified-comparison.txt` | `dfaf6291a6b401d5d4bddef3b2f63bdfb5dd915886bc8a762422c0eecf3511c4` |
