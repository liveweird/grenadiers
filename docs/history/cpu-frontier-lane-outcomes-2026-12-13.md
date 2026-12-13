# Frontier lane native outcomes

This follow-up captures native inputs, poses, hazards and terminal events for
three changed matchups from the
[Frontier lane screen](cpu-frontier-lane-development-2026-12-13.md).
All three use simulation seed 101.

## First divergence and outcomes

In every case the captured physical steps, including both actor poses, are equal
through the first different drain tick. The focal input history is identical
through the prior drain tick. The first difference is omission of the control
bomb. Directional movement is unchanged. The test asserts that preference
execution is exactly one tick later. All arms retain ordinary admission, zero
rejected actions, exact shadow and Replay43.

| Matchup | First input divergence | Control | Treatment |
| --- | --- | --- | --- |
| Map 41 Seat Two vs Hard70 | West and control bomb at drain 2523, preference 2524 | `c30c3ff5b56a1d73`, timeout draw | `a1146b9825dd4ef8`, Seat Two eliminated 4030 |
| Map 41 Seat Two vs Reactive | North and control bomb at drain 978, preference 979 | `4bb37a0d724d89b7`, Seat Two wins 7525 | `996273694a7bec2a`, timeout draw |
| Map 23 Seat One vs Reactive | South and control bomb at drain 2961, preference 2962 | `1031abb4466aabb7`, timeout draw | `33d41935d8cc5cb5`, Seat One wins 9139 |

The treatment makes 3, 21 and 4 substitutions and charges 90, 807 and 218
geometry units respectively. Focal admitted/detonated bombs change from 74/72 to
22/22, 52/52 to 77/77, and 80/78 to 65/64. Every admitted movement/bomb count is
ordinary and every arm has zero rejected actions.

## Terminal hazards

The compact evidence includes the preceding native hazard row, the
actual flame on every eliminated actor cell and every same-tick detonation. Each
preceding row has no flames. In each case only one Standard detonation aligns
with the death tile and is within range.

- Against Hard70 on map 41, treatment Seat Two dies at `(3, 7)` on tick 4030. Bomb 31,
  owned by Seat Two, detonates at `(3, 8)` with range 2. It is the sole same-tick
  aligned source. Tick 4029 has no flames.
- Against Reactive on map 41, control Seat One dies at `(7, 2)` on tick 7525. A chain
  detonates bombs 66, 67 and 68. Only bomb 68, owned by Seat One at `(7, 3)` with
  range 2, aligns with the death cell. Tick 7524 has no flames.
- Against Reactive on map 23, treatment Seat Two dies at `(9, 9)` on tick 9139. Bomb 73,
  owned by Seat Two at `(10, 9)` with range 2, is the sole same-tick aligned
  source. Tick 9138 has no flames.

All three eliminations come from the victim's own bomb, 1,506, 6,546 and
6,177 ticks after the first preference. The native outcomes include all the
intervening decisions by both policies.

## Verification and reproduction

Apply the [zero-context outcome delta](fixtures/retained-search-frontier-lane-outcomes.patch)
after the frontier-lane-development stage. Build Rust 1.99.1 with
`cpu-experiments` and run ignored selector
`selected_frontier_lane_native_outcomes`. The earlier focused Frontier lane
selectors remain unchanged. Local immutable evidence is under
`target/cpu-frontier-lane-outcomes/`.

| Evidence | SHA-256 |
| --- | --- |
| Release server libtest | `735be0dc9703402bf3a7c49681fe2eb6795cf8686d01e350793f5493b51471a4` |
| `evidence/outcomes-corrected.stdout` | `a22c3dd2d570f253b87c5aebce446ede7b44f1ada71d42aae8c9d2559ee19f95` |
| `build-corrected.json` | `f46926333f11b336f2852decc8613788fefc7033f473df8a62601032904331d5` |
| Source proof | `461f27d8806ad592632612cccf04853ceb70f9c9e2b30646f6b9bb3380bdd776` |
| Frozen delta | `e6771408a067babc7779528aeded603c48c873321b991c99184c841f6b5576a2` |
