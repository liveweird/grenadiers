# Map-41 rival-stop plant experiment

The [native diagnosis](cpu-map41-survival-2026-12-12.md) traced a mutual
elimination to a fresh bomb whose tile both players still overlapped at
the next observation. Search then refused to act until detonation.
This trial checks the rival's observed footprint and its footprint after
the first modeled movement against the resolved planting tile. Either
overlap rejects that plant. The check applies to straight and turning
plants with a living rival, visible empty bombs and no flames. Eligible
checks charge two work units within the existing 65,536-unit allowance.

## One-decision replay

Search in seat Two on map 41 faced Standard62 with simulation seed 101.
The displacement guard was active in both runs. Physical steps, Search
commands, accepted Search inputs, and publication schedules matched
before the treatment. At observed tick 9819, the same north movement
was admitted. The plant at physical tick 9820, column 13 and row 10, was
rejected because the rival overlapped the tile at both sampled positions.

| Outcome | Displacement guard | With the one-decision plant check |
| --- | --- | --- |
| Round result | Mutual elimination at tick 10000 | Timeout with both alive at tick 10980 |
| Later UnsupportedScene refusals | 60 | 2 |
| Physical fingerprint | `a2bb14dd530fdd28` | `c2004d67e9f4069b` |

## Ordinary development comparison

The same rule ran on every eligible fresh plant in the frozen 96-case
Search cohort. The paired score stayed at 55 out of 96, with 16 wins,
78 draws and two losses in each arm. The two map-41 Standard62 seed
labels changed from mutual elimination to timeout and reproduced the
same new physical fingerprint as the one-decision replay. The remaining
94 fingerprints were unchanged, including the protected map-29 Reactive
win. Each arm had 46 distinct physical fingerprints across 96 rows.

There were no paired score or survival regressions and no case crossed
the 20% relative increase threshold for non-exempt stationary rate.
The aggregate rate stayed near 2.39% (23,676 of 989,960 updates versus
23,682 of 991,920). Aggregate Search work rose by 0.24% across the
longer runs. This comparison is descriptive and leaves worker resource
parity and release eligibility open. The combined experiment's
score gain of 3.125 percentage points over v1.3.55 remains below the
five-point promotion threshold. The live policy remains v1.3.55.

## Verification and reproduction

Materialize the archived source from the
[diagnosis instructions](cpu-map41-survival-2026-12-12.md#verification-and-reproduction)
and apply the [rival-stop delta](fixtures/retained-search-map41-rival-stop.patch).
The delta reproduced five changed files and left 2,808 archive files
unchanged. Build release Core and server tests with Rust 1.99.1 and
`cpu-experiments` following the same offline build convention.

Run the ignored server test ending in
`map41_survival_tests::selected_map_41_rival_stop_plant_replay` for the
one-decision check and the eight tests ending in
`move_progress_development_tests::selected_rival_stop_development_map_<map>`
for maps 11, 17, 23, 29, 31, 37, 41 and 43. Use the full names from
`--list` with `--exact --ignored --nocapture --test-threads=1`. Compare
the reports with the saved displacement guard reports from the
[development comparison](cpu-move-progress-development-2026-12-12.md).
The 175 Core experimental tests and the cohort manifest passed. All
native league reports passed exact shadow and Replay43.

Local evidence is in `target/cpu-map41-rival-stop/`.

| Evidence | SHA-256 |
| --- | --- |
| Frozen scope | `f03f058dd46505699a72da3a71b7069a2b2d9fbdde11adba4408ced2ddd22856` |
| Server executable | `34fa01ea2e6dfe7dfa4ac6b16a138171ccf61d91e00d890b4a6a8f1b3558fc99` |
| Source proof | `50960b4b9800608b0fa5b5e07076b8c29d5bf1a4c649dc09cb28932513f27863` |
| Targeted native replay | `9f43287b9d5b48bac863caf7133729bba017a649481b697a7a7c402e06eb3e9b` |
| Targeted assessment | `3323eec9372d7535f009874849c8fa91cb8aed8de940e4b53d0528738bbffcce` |
| Recomputed development assessment | `2a8148335f5d7cd7e87b08aa84b0e73233c4152cc2a4989e8078cb04bbd5ea6c` |
