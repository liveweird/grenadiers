# Finite straight-plant refuge pilot

The [map-17 closed-loop replay](cpu-frontier-map17-regressions-2026-12-13.md#closed-loop-replay-with-a-bound-refuge)
shows that Search can retain the original South move and bomb while
binding a hold after the finite escape. The pilot offers that binding
for any already selected straight plant in a visibly clear scene. It
re-evaluates the actual move-and-Stop program within the existing work
allowance and requires the complete admitted proposal to match.

## Matched outcomes

The six map-17/map-23 rows include the frontier experiment. The
protected map-29/map-41 rows use the stronger displacement and rival-stop
candidate. All use simulation seed 101 and the existing focal and
reference seeds. Each treatment is compared with its original arm.

| Match | Original → pilot | Directional stationary updates |
| --- | --- | ---: |
| Map 17, seat One vs Hard70 | Loss → loss | 128 / 7,234 → 68 / 8,362 |
| Map 17, seat Two vs Hard70 | Timeout → loss | 229 / 10,800 → 104 / 8,200 |
| Map 17, seat One vs Reactive | Timeout → timeout | 117 → 75 |
| Map 17, seat Two vs Reactive | Timeout → timeout | 131 → 56 |
| Map 23, seat One vs Hard70 | Timeout → timeout | 146 → 173 |
| Map 23, seat One vs Standard62 | Timeout → win | 159 / 10,800 → 89 / 8,461 |
| Map 29, seat One vs Reactive | Win → win | 274 / 8,950 → 255 / 8,950 |
| Map 41, seat Two vs Standard62 | Timeout → timeout | 421 → 411 |

Unmarked denominators are 10,800 updates in each arm. The score stays
4 out of 8 against the matched controls. The stronger combined candidate
scores 5 on the same eight matches. The new map-17 loss fails the paired
score and survival gates. The pilot produces 96 bound proposals from
103 evaluated programs and seven budget fallbacks, using 770,318 extra
charged units across the eight rounds. The single-decision escape remains
a reproducible safety improvement on its specific trajectory.

## Reproduction

Materialize the archived [closed-loop probe](cpu-frontier-map17-regressions-2026-12-13.md#closed-loop-replay-with-a-bound-refuge)
then apply the [development pilot delta](fixtures/retained-search-straight-refuge-development.patch).
It reproduces six changed or added files and leaves 2,825 unchanged.
Use the pinned Rust 1.99.1 offline release build and run
`game::rooms::roster_owner::cpu_challenger::league::straight_refuge_development_tests::selected_straight_refuge_development_pilot`
with `--exact --ignored --nocapture --test-threads=1`.

All eight matches terminate normally with exact shadow and Replay43,
ordinary admission and drained queues. The original bound map-17 replay
and 187 experimental Core tests pass. Local evidence is in
`target/cpu-straight-refuge-development/`.

| Evidence | SHA-256 |
| --- | --- |
| Frozen scope | `9a1a25f4bac8a34b2b7f89eea5f6d4dfeb8ce083ecb492ac89f22f4640b90a48` |
| Server executable | `dcb52713edb79c7ca33aeb9e8ef6ad2432f907945ca71aa6ceccc2d9976eb2a0` |
| Source proof | `7e55475b1b3d07c1906379fbd370680d133e009ecf7313bd8a7b602b9969069a` |
| Pilot log | `7440b91d502c49cc9130c50eb24dcca5d8ed24662703247e1701c875fe78a606` |
| Pilot assessment | `37028c12b998c40b5e5a56b58a0dfd1e81318b9498f8b26494baca75f87408f8` |
