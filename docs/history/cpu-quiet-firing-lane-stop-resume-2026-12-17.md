# Resuming a quiet firing-lane approach after Stop

## Native Map 37 replay

The [earlier quiet-lane retry](cpu-quiet-firing-lane-retry-2026-12-17.md)
rearms after a visible hazard clears or when the firing opportunity changes.
In the natural Map 37 Seat One round against Hard70, neither event rearmed
the approach. Search took South at 8143, 8146 and 8149, accepted the
fallback Stop at 8152 after `UnconfirmedStop`, then took the ordinary East
move at 8155.

The opt-in trial preserves that first Stop. The active approach can resume
once after one confirmed three-update pause. The recipient and rival must
remain at their Stop snapshot positions with the same sole terrain outlet.
The current observation must support an exact stopped basis and the input
tape must contain the specified Stop without a bomb or competing admission.
The trial still requires a projected ordinary fallback and a newly proved
move toward the outlet. It charges the added checks to the ordinary
decision budget.

Both actors share the same accepted commands for execution before 8155.
The physical updates match through 8154. The trial resumes South at 8155, crosses fully into
`(11,7)` at 8169 and places a range-three bomb at 8170. It derives a North
escape with a West turn at 8209. The fresh movement at 8155 uses 48,089
of 65,536 work units. The plant at 8170 uses 35,230 units and completes
all four modeled branches.
Hard70 changes its accepted inputs after the resumed movement while Search
executes the retained escape. The bomb is the sole detonation source at
8350, eliminates Hard70 and leaves Search alive at `(10,5)`. The control
times out. Their physical fingerprints are `c1a307ed4fcd00ff` and
`360a710afd9bae71`. No evaluator window or earlier injected bomb is used.

## Development comparison

Maps 17 and 41 preserve all 24 paired physical fingerprints, including
the eight existing wins. Across all 96 labels, the score rises from
61 to 62 points (63.54% to 64.58%). The results change from 26 wins and
70 draws to 28 wins and 68 draws. Both changed labels reproduce the same
physical Map 37 win. The other 94 cases preserve their physical
fingerprints and charged planning work. All cases terminate naturally,
with exact shadow execution and exact accepted-input replay.

Focal planning work falls from 5,865,361,770 to 5,809,691,650 units
because the two changed rounds end earlier. Non-exempt stationary updates
change from 9.49 to 9.54 per 1,000 evaluated updates. The trial remains
a development comparison. No held-out cases were used.

## Reproduction

Start from the [quiet firing-lane retry fixture](cpu-quiet-firing-lane-retry-2026-12-17.md#reproduction).
Apply the [Stop recovery fixture](fixtures/retained-search-quiet-lane-stop-resume.patch)
with `git apply --unidiff-zero`. Run with Rust 1.99.1 in the resulting
source tree.

```sh
cargo test -p grenadiers-core --features cpu-experiments --lib retry_stop_basis
cargo test -p grenadiers-server --features cpu-experiments --lib \
  selected_lane_stop_resume_ -- --ignored --nocapture --test-threads=8
```

One focused history test and nine native selectors passed. Local logs
and the comparison live under `target/challenger-lane-stop-resume/`.

| Evidence | SHA-256 |
| --- | --- |
| Native replays and development screen, `verified.log` | `2525a9c941d189362dbd3f9a64cfacdc87fd344e8086b8a12fb6fb3fb960b315` |
| Development comparison, `comparison.txt` | `2967b84527465a52476c01224e97534279db304828046988317f53df77fda646` |
| History test, `history-check.log` | `71f556dfb7940fd66f78a7adbe8fc8f754cbe57861b293b8210657ab60914b07` |
