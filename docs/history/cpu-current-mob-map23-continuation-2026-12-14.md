# Hard70 continuation around the lower junctions in Map 23

The [Map 23 approach audit](cpu-current-mob-map23-approach-2026-12-14.md)
finds a certified East renewal before Seat Four reverses into a pursuit
lane. These controlled trials request that movement and later turns at
captured planning bases. Every admitted command still passes through the
ordinary worker, complete pulse proof and roster owner.

| Arm | Seat Four elimination |
| --- | ---: |
| Normal Hard70 | 956 |
| East at 927 | 1038 |
| East at 927 and 942 | 1042 |
| Earlier East at 816, 831 and 846 | 960 |
| East at 927 and 942, then South at 957 | 1119 |
| East at 927 and 942, then South at 957, 972 and 993 | 1121 |
| Same South sequence and one East at 1029 | 1123 |
| Same South sequence and repeated East at 1023 and 1038 | 1116 |

South carries the actor into column 11, row 11. The best third-turn
trial adds two updates to the repeated South arm. Both late East arms
eventually reverse toward the pursuer. All seven trials still end in
mob contact and a Seat Three win. The selected inputs are diagnostic
examples. Retain the longer pursuit traces when testing plan continuity.

## Reproduction

Apply the [continuation fixture](fixtures/cpu-current-mob-map23-continuation.patch)
after the [approach fixture](fixtures/cpu-current-mob-map23-approach.patch).
Apply the [junction fixture](fixtures/cpu-current-mob-map23-junction.patch)
and then the [lower exit fixture](fixtures/cpu-current-mob-map23-lower-exit.patch)
for the later trials. Build release library tests with Rust 1.100.1 and
`cpu-experiments`. Run the following selectors with `--ignored --nocapture`.

- `selected_current_mob_map23_continuation_trials`
- `selected_current_mob_map23_junction_trials`
- `selected_current_mob_map23_lower_exit_trials`

All three tests pass with exact shadow and accepted-input replay.
The source fixtures reconstruct eleven, one and one changed files respectively.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-current-mob-map23-continuation/native-map23-continuation.log` | `1b0a95260e3991a7c6803db6f9b577511cb09731c562da3d93272f60b4398d20` |
| `cpu-current-mob-map23-junction/native-map23-junction.log` | `efa06f743e02c101ac75d4feef309310978d36ad5b8dce37c7ae6b5808367a5d` |
| `cpu-current-mob-map23-lower-exit/native-map23-lower-exit.log` | `36cc4d9e17e2ba4396a0e52bf98175016ce14370e84850145139dba4bac0d6f5` |
