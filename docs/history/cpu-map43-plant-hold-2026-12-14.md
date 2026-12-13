# Delaying Search's plant on Map 43

In the [qualified-route loss](cpu-remaining-route-losses-2026-12-14.md),
Search in Seat Two plants at `(9, 7)` and heads North. Hard70 later
turns into the same column. Search loses its escape and dies to its
own bomb. This test removes the first plant at update 4060 while
keeping each of two already validated movements in a separate replay.

## The two movements

At update 4060 Search has a validated South renewal from an earlier
observed hazard and a completed North movement in its plant search.
The North plant and the North move both predict a win in all six
branches. The plant ranks higher on modeled demolition and approach.
The trial lets the existing renewal continue South in one replay and
uses the completed North move in the other. The first changed input
drains at 4059 in both. The ordinary queue delivers both moves.

| Policy at 4060 | Next Search bomb | Death update | Result | Replay fingerprint |
| --- | --- | ---: | --- | --- |
| Plant and escape North | 4060 at `(9, 7)` | 4240 | Loss | `f6772ec8301fe6a1` |
| Keep the South renewal | 4066 at `(9, 8)` | 4246 | Loss | `33d99335bd73802e` |
| Move North without planting | 4069 at `(9, 7)` | 4249 | Loss | `69dca15282e02e95` |

Both trials survive the original detonation update. Each then dies to
its own replacement range-four bomb after traveling North. Both seed
labels reproduce each result, and all three replays record 88 non-exempt
stationary updates. A one-decision veto moves the failure in time. The
next experiment needs to check whether a plausible rival turn can
block the forecast refuge before approving subsequent plants in that
lane.

## Reproduction

Apply the [plant alternatives fixture](fixtures/retained-search-map43-plant-hold.patch)
after the [remaining-route diagnostic](cpu-remaining-route-losses-2026-12-14.md#reproduction).
Build the server library tests with Rust 1.99.1 and `cpu-experiments`.
Run `selected_map43_plant_hold_native --ignored --nocapture`. The
selector pins the ordinary plant, the controlled input change, and the
owner, position and timing of each lethal bomb.

Both native selectors passed, including the earlier Map 31 omission
regression. All 202 core CPU experiment tests passed. The fixture
changes or adds five files and preserves 2,881 files. Local evidence
is under `target/cpu-map43-plant-hold/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-map43-plant-hold-pinned` | `7c9bbfc7a8992a953ac7067511212a39a367db3a4c80eb71e2285197f5aa7431` |
| `source-proof.json` | `9a0e2d02d2946afb62f5c580e87191f3df5ad9c69965ca056a49eb11151bea3e` |
| `build-pinned.jsonl` | `44d5454c0f1f0f048ac195722c8db24ec52c2bab128a553e9e2deb424bdc3dcf` |
| `pinned.stdout` | `171d1ce02033a20f6597e738d9e6f640898347c34a888810e2cdaf51a68e0dfd` |
| `core-pinned.stdout` | `465d9d628b28c764983f6eacda65bf6666aacc6be2c2830c7f0552c5b873c744` |
