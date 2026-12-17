# Map 37 quiet approach to the firing lane

## The reversal and its modeled counter

The paired runs share the frozen Map 37 Seat One interception at update
8683 against Hard70. After the flames clear, Search reaches `(11,6)`.
It alternates North and South in three-update leases. Hard70 stays in
`(12,7)` during the reversal window, with a wall to the north and south
and a soft block to the east. Its sole open outlet is `(11,7)`, the next
tile south of Search. There are no visible bombs or flames at observation
9018.

At execution 9019, the ordinary South root completes both Continue
branches. In Counter/OwnFirst, Hard70 places a hypothetical range-four
bomb at `(12,7)` that detonates at 9199. South settles at `(11776,6975)`.
Part of Search's footprint already overlaps row seven, and the detonation
kills it in that branch. The trial keeps the ordinary North lease. At
9022, the same South root completes when Search starts farther north.
By 9025, South fails again at the corresponding threshold. The baseline
and the straight-move trial both time out with fingerprint
`d95939ed4d05e4ca` and never put Search fully into `(11,7)` after 9019.

## Keeping a checked retreat available

The second arm evaluates a move that goes South for three updates and
then North through update 24. It uses the ordinary model with Continue
and Counter in both collision orders. The native controller keeps South
only while each new quiet observation yields a completed move. It hands
control back if a hazard appears or the proof fails.

All eight South leases from 9019 through 9040 use the completed
South-then-North program. The largest decision spends 47,612 of 65,536
work units. Search fully enters `(11,7)` at 9041. At the next decision,
the ordinary evaluator returns `NoCompletedCandidate`, and the engine
admits Stop. The baseline plants twice later in the round. The approach
arm plants neither bomb and times out with fingerprint `5e30977583404dd4`.

## A longer turn for the attack

The ordinary North plant at the firing lane ends its modeled escape
in the bomb's north ray. The attack arm tests planting in `(11,7)` and
moving North for 39 updates, then West to leave the ray at the row-five
junction. It uses the same ordinary evaluation and proves the escape
before it can select the plant. All four modeled branches win, and the
complete decision spends 33,071 work units. Search places a range-three
bomb at update 9043 and reaches `(10,5)` by detonation at 9223. The bomb
is the sole source of new flames at detonation, eliminates Hard70 in
`(12,7)`, and leaves Search alive. The engine ends the round after 9,043
running updates. The attack and approach-only arms have the same physical
and accepted-input prefixes through observation 9042.

## Geometry-based rule

The opt-in development rule identifies a rival with one open outlet and
Search in the adjacent approach tile. It starts when the ordinary move
would reverse an approach to that outlet. Each next lease checks the same
outlet, the rival's observed position and Search's actual progress. It
keeps the ordinary decision when the work limit prevents evaluation. On
arrival it derives the backward escape and perpendicular turn from the
visible terrain. It requires a completed all-branch win for an extra plant.

The Maps 17 and 41 screen preserved every existing win. Map 17 Seat Two
against Hard70 gained one physical win with two simulation labels. At
execution 6052, the rule changes Search's movement from South to North.
Hard70 places a bomb at `(10,1)` on that same update in both arms. In
the trial, Hard70 stays in its own blast and dies at 6232. Search plants
no additional bomb in the trial. The generic rule changes Map 37 earlier
at update 8143 and leaves that case a draw. It never selects the extra
plant in the 96-case benchmark.

Across all 96 labels, the score rises from 60 to 61. The result changes
from 24 wins and 72 draws to 26 wins and 70 draws. Four labels change
physical fingerprints and the other 92 remain identical. This is a
development comparison with one additional physical win. The generic
attack still needs a native placement and outcome that exercises its
computed escape route. Non-exempt stationary updates per 1,000 evaluated
updates change from 9.45 to 9.49. Total focal planning work falls from
5,896,092,986 to 5,865,206,842 units across the changed trajectories and
the additional geometry checks.

## Reproduction

Start from the [interception follow-up fixture](cpu-interception-follow-up-2026-12-17.md#reproduction)
and apply the [Map 37 firing-lane fixture](fixtures/retained-search-map37-firing-lane.patch)
using `git apply --unidiff-zero`. Run the paired and generic selectors
with Rust 1.99.1 in the resulting source tree.

```sh
cargo test -p grenadiers-server --features cpu-experiments --lib -- \
  selected_map37_firing_lane_native selected_quiet_firing_lane_ \
  --ignored --nocapture --test-threads=8
```

All eleven selectors passed. Local evidence lives under
`target/challenger-map37-firing-lane/`.

| Evidence | SHA-256 |
| --- | --- |
| Replay and development selectors, `final-development.log` | `242e7982cc0117526c04f84d38457d5b50958a2d63128fb0d9b284b675a4f797` |
| Development comparison, `final-comparison.txt` | `43caac2fce8f300b12508a143b565c24e4f799c897b0b8234be13172e45bdf45` |
