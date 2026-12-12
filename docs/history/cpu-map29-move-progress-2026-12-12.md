# Retained Search committed-displacement experiment

The [row-5 diagnosis](cpu-map29-south-stall-2026-12-12.md) found that a
blocked East command outranked feasible moves. The candidate requires
every existing rollout branch of a straight move to change position
during the three committed updates. It applies only to fresh planning
with known empty bombs and no flames. It reuses the existing rollouts and
work allowance. Retained escapes, their planting checks and explicit
waits use their existing paths.

## Result at the known stall

The [south replay](cpu-map29-south-replay-2026-12-12.md) and candidate match
in captured native steps and schedule through tick 8775. At execution tick 8776,
the guard rejects East and West for zero displacement. North and South
keep their scores. Search takes North and moves 51 units on that update,
654 updates earlier than in the saved replay. Both runs reach a timeout
draw with Search alive. Non-exempt stationary time falls from 936 to 317
updates out of 10,800. The physical fingerprint changes from
`0f01abee90134c18` to `0efc3ffd2a204659`.

## Matched development cases

The ordinary comparison tests the guard from the start on retained
v1.3.55 Search. Both sides of the comparison omit the earlier experimental
side-exit refinement. The eight predeclared cases use maps 17, 29, 37 and
43 against Hard70 and Aggressive Reactive on fixed seats and seeds. Each
control report reproduces the saved retained report after excluding the
four elapsed-time fields.

| Case with a changed trajectory | Outcome, both runs | Retained stationary / controllable | Candidate stationary / controllable |
| --- | --- | ---: | ---: |
| 29 vs. Reactive | Search win | 353 / 9,922 | 274 / 8,950 |
| 37 vs. Hard70 | Timeout draw | 973 / 10,800 | 289 / 10,800 |
| 43 vs. Hard70 | Timeout draw | 1,208 / 10,800 | 77 / 10,800 |

Five other fingerprints match, including the ordinary map-29 loss to
Hard70. All eight outcomes match, for a paired score of 4.0 out of 8 on
each side. Overall stationary time falls from 3,470 / 83,549 (4.15%) to
1,576 / 82,577 (1.91%). Focal controller work totals fall from 876,360,201
to 864,076,318 units, with an increase of 881,958
units on map 43 against Hard70.

The [full development comparison](cpu-move-progress-development-2026-12-12.md)
measures the frozen guard across all 96 matchups, including survival changes
that leave the paired score unchanged.

## Verification and reproduction

Apply the [side-exit fixture](fixtures/retained-search-side-exit.patch),
[decision observer](fixtures/retained-search-side-exit-decision.patch),
[pickup observer](fixtures/retained-search-map29-pickup-provenance.patch),
[south replay](fixtures/retained-search-map29-south-replay.patch),
[stall observer](fixtures/retained-search-map29-south-stall.patch) and
[displacement candidate](fixtures/retained-search-map29-move-progress.patch)
in that order to a fresh archive of
`606cae9c2edea940b260d541197559b386d262a5`. The candidate delta reproduced
eight changed files and left 2,801 files unchanged.

Build release Core and server tests with `cpu-experiments` and Rust 1.99.1
under the [offline build convention](cpu-earlier-movement-2026-12-06.md#reproduction).
Run the ignored tests below with `--exact --ignored --nocapture --test-threads=1`
using the module prefix
`game::rooms::roster_owner::cpu_challenger::league::move_progress_tests::`.

- `selected_map_29_move_progress_from_stall`
- `selected_move_progress_retained_controls`
- `selected_move_progress_retained_candidates`

All native runs terminated naturally with ordinary roster inputs, exact
shadow and Replay43, and drained queues. The frozen eight-case manifest
and 171 experimental Core tests passed. Local evidence is in
`target/cpu-map29-move-progress/`.

| Evidence | SHA-256 |
| --- | --- |
| Frozen comparison scope | `6b8cb5d41531b9657b8784c44790d48cceee55837bd757e0c624b72f91f58d1b` |
| Server executable | `3c37fc17a105a4e2df4421f900f8b951669dc8b0e44724c97ee54e6eb7e03041` |
| South assessment | `f0426393b98436d3125ab803ce5424a5bf25200aa3f830a28bd254876805f1af` |
| Eight-case assessment | `495ba8a4fb7bb48da96ccaafc8ecca4e273e80f85096614d5b7c8bf427b5f01b` |
