# Hard71 early defensive refuges on Map 67

This trial followed the [defensive plant feasibility screen](cpu-hard71-mob-plant-feasibility-2026-12-14.md)
on released Hard71. It replayed Map 67, root seed 113, with the Bomb Retreat
human script, three Hard CPUs, default mechanics and private Replay44.
Seat Two's real worker at update 807 spent 3,368 of its 65,536 work units.
The probe used the remaining 62,168 units as one shared budget. It tried
both proposed refuges with the normal East-plus-bomb request at update
814 and the unmodified public observation, hazard memory and settled Stop.

| Refuge | Ordinary plant and route proof | Work used |
| --- | --- | ---: |
| Column 13, row 8 | NoRoute | 2,503 |
| Column 13, row 2 | NoRoute | 2,503 |

Both candidates stopped before mob-contact certification. The combined
probe spent 5,006 units and had 57,162 left. These results apply to the
two fixed East-first routes. The ordinary unrestricted plant search at
the same decision still found a bomb-safe escape that failed the
mob-contact check.

## First obstruction

Both proofs reach `(13184, 5632)` after two East holds following the
plant. Seat Four is visible at `(13824, 5900)` in the captured observation.
The routing model holds visible opponents stationary. The footprints
touch when Seat Two reaches `13824 − 640 = 13184`, still 128 units west
of column 13. The remaining five East holds make zero progress. Neither
route attempts its North or South turn before the eight-step limit.
The northern continuation also has a soft block at column 13, row 3.

A wall-aware mob proof would leave this earlier obstruction in place.
The next question is whether a movement-only setup can be certified at
807 and lead to a fresh plant decision after Seat Four clears the corridor.
At the later ordinary worker decision at 822, the existing conservative
mob reach bound already covers every terminal plant refuge.

## Verification

The reporting-only trial preserved the full native operation stream,
final simulation, round report, shadow state and private Replay44. Seat
Two won after 1,736 running updates, as in the released control.
The original audit and the traced audit returned identical results and
work counts. Discarding the new diagnostics yields the same Map 67 JSON
as the prior feasibility screen.

Apply the [fixed-refuge fixture](fixtures/cpu-hard71-map67-fixed-refuge.patch)
after the two [feasibility fixtures](cpu-hard71-mob-plant-feasibility-2026-12-14.md#reproduction)
on source tag `v1.3.83`. Build the core and server release library tests
with Rust 1.100.1, the lockfile and `cpu-experiments`. Run
`selected_hard71_map67_mob_plant_feasibility --ignored --nocapture`.
The traced native log is under `target/cpu-hard71-mob-plant-refuge-trace/`
as `native-refuge-trace.log` with SHA-256
`c1b006f6411cbbba23b9be4c6c50411d3e5b886763ee36a2e2cf5db6f75f344e`.
