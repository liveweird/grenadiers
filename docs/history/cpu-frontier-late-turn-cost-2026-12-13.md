# Early demolition rejection in the later-turn filter

The [structural filter](cpu-frontier-late-turn-filters-2026-12-13.md)
requires at least two marginal block destructions in every branch of an
optional later-turn plant. The scenario forecast already computes that
number before the rollout. This opt-in variant uses the existing value
to reject the plant as soon as any branch falls short. The completed
ordinary decision remains available and the allowance stays at 65,536
units per decision.

| Optional planning across the 96 matches | Original filter | Early rejection |
| --- | ---: | ---: |
| Charged work | 118,015,144 | 5,441,412 |
| Later-turn selections | 82 | 82 |

The 13,634 early rejections save 112,573,732 units, or 95.39% of this
extension's work. Twenty-six cases use less Search work and 70 use the
same amount. All 96 full reports agree outside timing and focal work.
That includes physical fingerprints, results, publication schedules and
accepted-input statistics. The savings measure the charged work model.
The [resource acceptance checks](../game/cpu-resource-assessment.md)
cover separate runtime evidence.

## Reproduction

Materialize the archive through the [structural filter](cpu-frontier-late-turn-filters-2026-12-13.md#reproduction)
and apply the [early rejection delta](fixtures/retained-search-frontier-late-turn-cost.patch).
The delta reproduces seven changes or additions and 2,826 unchanged files.
Use the same offline release server build and run each ignored test ending
in `frontier_late_turn_cost_tests::selected_late_cost_map_<seed>` with
`--exact --ignored --nocapture --test-threads=1`. Seeds are 11, 17, 23,
29, 31, 37, 41 and 43. All eight partitions and the original exact
later-turn regression pass in the same binary. Independent static review
verified the branch threshold and scope. Local evidence is in
`target/cpu-frontier-late-turn-cost/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `65607cd98b858f105a3dce15e065718b9a379ac6076a29335392b47360fe919f` |
| Source proof | `ba87ca842fe90de0062afb10356a64dc93f3daf74b03517e21caa0092fb01e74` |
| Raw reports | `0df67eef47c1df8540f746eea3e85e25b33794c593d944f6bfb5dfe0eb292c90` |
| Assessment | `b1dea864a2c8b2cabc467a8b87869db09f30e95a3577623120cee5cf0154e370` |
