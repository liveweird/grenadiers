# Causes of the map-11 pickup movement outcomes

The pickup-movement development matrix exchanged two outcomes in the Search
seat-Two, simulation-101 cases on map 11: the Reactive match changed from a
timeout to a Seat Two win, while the Standard62 match changed from a Seat Two
win to a timeout. This audit replayed the four native arms and captured the
first accepted decision difference, the immediate physical trajectory and the
decisive terminal hazards.

## First accepted differences

The Reactive arms first differ at observed physical tick 2616, execution tick
2617, from the same pose `(13824,7795)`, heading South, with no visible bomb or
flame. Control admits South plus Bomb from the South plant root. Treatment
admits the same South movement from the South move root. It accepts a bomb
input at observed tick 2625, then places the bomb at physical tick 2626.
Both actors have identical positions through the captured tick 2628.

The Standard62 arms first differ at observed physical tick 1923, execution
tick 1924, from the same pose `(13824,8664)`, heading South, again with no
visible bomb or flame. Control admits North plus Bomb from the North plant
root. Treatment admits North from the North move root. Their
positions remain identical through captured tick 1935.

These equivalences cover the captured opening windows. Once the bomb streams
differ, each rival reacts to its own match history. The evidence supports
the terminal blast attribution within each observed match.

## Exact terminal causes

In the new Reactive treatment win, focal Seat Two bombs 70 and 71, at `(12,1)`
and `(11,1)`, chain-detonate at physical tick 8773. Their flames cover row-one
cells 9 through 13, plus `(11,2)` and `(11,3)`, and eliminate rival actor 1 at
`(9,1)`. The round ends `Winner(Two)` at that tick.

In the original Standard62 control win, rival actor 1 remains at `(7,3)` when
its own bomb 66 detonates at `(7,4)` on physical tick 7108. Its vertical blast
covers `(7,2)` through `(7,5)` and eliminates actor 1. Focal actor 2 is safely
at `(9,3)`, and the round ends `Winner(Two)`.

The native engine counts 180 setup ticks before the running phase. Physical
ticks 8773 and 7108 correspond to league counts 8593 and 6928.
The first-decision ticks use the native clock and the same offset.

## Reproduction

Starting from Git commit `606cae9c2edea940b260d541197559b386d262a5`,
apply the retained Search fixture chain through
`retained-search-pickup-move.patch`, then apply the
[outcome-audit patch](fixtures/retained-search-pickup-move-outcomes.patch)
with zero fuzz. The freeze proof reconstructs 2 changed or added source files
and 2,854 unchanged files exactly.

Build the server library tests in release mode with Rust 1.99.1 and the
`cpu-experiments` feature. Run the ignored exact selector ending in
`pickup_move_outcome_audit::selected_pickup_move_map11_outcome_audit`.
The four fingerprints are `cd538b88e80de304`, `02bd85078c6094c0`,
`64b3ee2cd65ca867` and `7885329937e4a09b`; every arm preserves exact shadow,
Replay43, an empty pending queue and zero outstanding controllers.

| Evidence | SHA-256 |
| --- | --- |
| Archive patch | `759a6d02966e973374199e4024d32f0710e62db07c7d8b1f524c54918a434fb3` |
| Freeze proof | `9ad04ec4680148a1e7e950f8c642c16011bc649216d749930228e757e9f9b887` |
| Immutable server executable | `04bab97b41d03cc5d0b52199d7ae574e6dce5cc667763cde4e27fd7b7d8d0bc8` |
| Focused release log | `1dda4e09207dec0e2f8e8b2925f66aa20337e43c0cfd3c6a12ea5a5e904a17af` |
| Compact outcome summary | `94d40c366f8efcfe186237a378ccf2ebeb8252ae682dadad9e353ca23ec1d884` |
| First-divergence trajectories | `f151a96a5158bda4ae1f9f31d20bd61ddd0db5230821f37ac5d676dce8395056` |
