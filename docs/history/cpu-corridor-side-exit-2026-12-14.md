# Checking for a side exit before retaining a straight escape

The [structural escape screen](cpu-corridor-escape-screen-2026-12-14.md)
rescues Search on Map 31. It also changes the Map 41 Seat One draw
against Standard62 and raises controller work from 54.3 million to
65.7 million units. The same geometry rule binds once in each match.
This comparison checks whether the ordinary controller already had a
usable escape on Map 41.

## The Map 41 turn

Both policies plant at `(9, 2)` while moving South at update 5926.
The qualified-route control reverses North at 5929. Standard62 moves
East along row 1 and Search turns West at 5956 through the clear exit
at `(8, 1)`. It survives the blast at 6106 from `[6801, 1536]` in
`(6, 1)`. The structural rule keeps South through the same first
changed input, reaches `(9, 5)` and survives at `[9728, 5983]`.
Both replays end in a timeout draw with 15 non-exempt stationary updates.

The additional work comes after the fuse. The captured planner decisions
use 155,268 fewer work units from plant through detonation and 11,570,511
more later. Total controller work rises by 11,392,451 units per match.
Both seed labels reproduce these results.

## The narrower rule

Before binding a straight escape, Search now checks the backward lane
from the bomb to the visible rival, including the rival's tile. A clear
perpendicular floor exit leaves the ordinary plant available without the
extra lease. Soft blocks, oil and walls close a side exit. Search pays
for the bounded terrain and occupancy checks from the same decision
budget. The original structural arm remains the comparison control.

## The measured screen

The narrower rule detects Map 41's side exit in both seed labels and
preserves the qualified control's accepted inputs and physical steps.
It spends 5,336 extra work units per match, bringing the total to
54,298,428. The original structural rule spent 65,685,543 units per
match. Map 31 still takes the modeled East escape at update 5737 and
reproduces the draw.

Across all 96 development cases the narrower rule still scores 56
points and records 11,576 non-exempt stationary updates out of 956,816
controllable updates. It keeps all qualified-route wins. Only the two
Map 31 seed keys change physical trajectory from the qualified control.
Compared with the first structural rule, the more selective arm reduces
total controller work by 22,773,834 units. The plant-first control
still leads at 59 points.

## Reproduction

Apply the [side-exit fixture](fixtures/retained-search-corridor-no-side-exit.patch)
after the [structural escape screen](cpu-corridor-escape-screen-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_map41_seat_one_standard_corridor_escape_neutral_native --ignored --nocapture`
for the original Map 41 work comparison,
`selected_no_side_exit_corridor_escape_focused_native --ignored --nocapture`
for the narrower rule, and
`selected_corridor_escape_development --ignored --nocapture --test-threads=8`
for the matched development cases.

All ten server selectors and 210 core CPU experiment tests passed. The
native comparisons report exact shadow and accepted-input replay with
zero rejections. The fixture changes or adds ten files and preserves
2,885 files. Local evidence is under `target/cpu-corridor-no-side-exit/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-corridor-no-side-exit-pinned` | `2d046dc095a2f11ed9f616d10d77a63f6b623de3eeac2852eb319b9b6bf76721` |
| `source-proof.json` | `897acf4f01e2a12b1c35c1d120764c8fc1b98756c5a66e058c3339adcd9cdeef` |
| `build-pinned.jsonl` | `52c85b6cf0ac44ae851724de59241c6123965eedce854ddd5397ef598dc58576` |
| `pinned.stdout` | `11a476f446ae864c948a5128df8ad9c82fc232487ee92b5edb9294680bb183e8` |
| `core-pinned.stdout` | `daf49d989539bf7b1d02360ed80797da11a1635abbc8f4cac2107c02f5056a4c` |
| `development-summary-pinned.json` | `774e113527e98d827f65a121141f57380f3b7ada2002cdce7bcf7cbc2dc41b83` |
