# Side-exit preference across the development league

The [map-29 probe](cpu-map29-protected-2026-12-13.md#replay-with-a-preference-for-a-side-exit)
compared completed escapes from the same plant. This opt-in arm applies
that rule at every eligible decision in the frozen 96-case Search cohort.
It keeps the displacement and rival-stop guards, restricts the optional
comparison to one mirrored route within the same budget, and returns the
original completed choice when evaluation fails or the score gate rejects it.

## Outcomes and work

| Policy | Wins | Draws | Losses | Score out of 96 |
| --- | ---: | ---: | ---: | ---: |
| Retained Search v1.3.55 | 10 | 84 | 2 | 52 |
| Displacement and rival-stop guards | 16 | 78 | 2 | 55 |
| Guards and the side-exit preference | 16 | 80 | 0 | 56 |

Both map-29 seat-One Hard70 losses become timeouts with Search alive.
The simulation seeds 101 and 211 share one physical trajectory in each arm.
The other 94 reports match the two-guard control outside elapsed time and
the measured added Search work. This preserves the map-29 Reactive win and
the map-41 Standard62 survival. Each arm has 46 distinct physical fingerprints.
All 96 pairs reached a natural result with exact shadow and Replay43.

Across the 96 matches, 460 geometry inspections complete. Eighteen pass,
18 alternate evaluations complete and two replace the original escape.
Refinement charges 173,438 work units across the cohort, including rejected
attempts. Total Search work rises from 10,712,028,732 to 10,747,212,676 as
the two rescued matches run longer. Non-exempt stationary time remains
23,682 updates and the denominator rises from 991,920 to 995,866.
No case crosses the 20% relative stationary regression threshold.

The score gain over retained Search is 4.17 percentage points, with a
map-clustered 95% interval of 0.00 to 10.42 points. This development
comparison falls short of promotion criteria. The live game uses Hard70.

## Reproduction

Materialize the archive through the
[map-29 one-decision probe](cpu-map29-protected-2026-12-13.md#replay-with-a-preference-for-a-side-exit)
and apply the [development mode delta](fixtures/retained-search-map29-connectivity-development.patch).
The delta reproduces five changes or additions and 2,820 unchanged files.
Use the same offline release server build and run each ignored test ending
in `fresh_connectivity_development_tests::selected_fresh_connectivity_development_map_<seed>`
with `--exact --ignored --nocapture --test-threads=1`. Seeds are 11, 17, 23,
29, 31, 37, 41 and 43. The same executable passes the original map-29
one-decision test. All 186 experimental Core tests pass in the workspace
test profile. Independent static review confirmed the selection and budget
boundaries. Local evidence is in `target/cpu-map29-connectivity-development/`.

| Evidence | SHA-256 |
| --- | --- |
| Frozen comparison scope | `25d7b86503370fe66548f750a6d22237dc6b85049a9b0f55b1b74e00afce6340` |
| Server executable | `041bc4ccfcd3a69143ec4e9642a83eddbab78bfeae666f4368880f327257d52b` |
| Source proof | `2971bf9a9fe8c9bdcb13b3e7aa869952b0d4f32be8ee7ea0faed8ee17eef5743` |
| Raw reports | `44d0e495731a0fba40cee7aa05a62c9605c841638d699d5a5a53c5b3d19cb48f` |
| Assessment | `ffee7b76bff60297488a3b2fff2165cd70b4669f863e7942187d241d4f44dc03` |
