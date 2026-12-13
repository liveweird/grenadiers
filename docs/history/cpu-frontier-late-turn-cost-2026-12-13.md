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

## Combined with guarded chain recovery

Both arms enable the [guarded recovery](cpu-map41-late-chain-2026-12-13.md#the-guarded-recovery-across-96-development-cases).
One enables early rejection. In the same binary, all 96 pairs agree
outside elapsed fields and the expected difference in Search work. The
unoptimized reports also reproduce their saved guarded recovery reports.
Both arms reach 22 wins and 74 draws, including the two map-41 wins.

Early rejection still removes 112,573,732 of the 118,015,144 optional
planning units. All 82 later-turn selections and both chain recoveries
are preserved. The recoveries charge 61,876 units in each arm. The
recorded savings concern logical work in the optional plant evaluation.

Materialize the archive through the guarded recovery and apply the
[combined delta](fixtures/retained-search-structural-chain-cost.patch).
It reproduces six changes or additions and 2,831 unchanged files. Use
the same release build and the ignored test for each seed above ending
in `chain_recovery_development_tests::selected_structural_chain_cost_map_<seed>`.
All 192 runs use ordinary admission, exact shadow and Replay43. The
exact map-41 replay and all 188 experimental Core tests pass. Local
evidence is in `target/cpu-structural-chain-cost/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `cfa1af82e48d4cd1a525afddca68e0e71ab074949b98f5c98fd3f7774211a9b2` |
| Source proof | `6e2cc6f4a2ee4811853a130a358e794b5a7616c31ac64e2d7941e38ec0397a72` |
| Raw reports | `3bd4fdf222d458b560261ada0e2f5043fe62cbc8061e695038d69a75298a3fea` |
| Assessment | `6385ae1248b7ccf537e635eb8ea268c77bdb403b578c7c1c8504584cae8b8361` |

## Elapsed time in the map-37 Hard70 match

The paired sample uses map 37, Search seat One against Hard70, simulation
seed 101 and controller seeds 47 and 31. Both arms enable chain recovery.
They share one release executable and reproduce the same 10,800-update
timeout with fingerprint `ca7cae5020aea2c1`. Each arm runs six times in a
fresh macOS arm64 process. Pair order alternates. All 12 reports reproduce
their corresponding development report outside elapsed fields.

| Quantity | Original median | Early rejection median |
| --- | ---: | ---: |
| Whole-process wall time | 961.52 ms | 915.09 ms |
| Search observation intake and planning | 424.74 ms | 375.66 ms |
| Whole-process peak resident bytes | 33,562,624 | 33,898,496 |
| Search charged work | 139,047,542 | 126,760,356 |

The paired median saving is 46.92 ms for the whole process and 47.69 ms
for the Search phase. The Search phase is faster in all six pairs and
the whole process in five. The peak resident ranges overlap. The Search
phase measures this laboratory controller's decision-local work. Whole
process measurements include both controllers, the simulation, replay,
reporting and teardown. This fixed match supplies elapsed evidence for
the optimization. [Resource acceptance](../game/cpu-resource-assessment.md)
remains a separate decision.

Apply the [resource sample delta](fixtures/retained-search-structural-chain-resource.patch)
after the combined delta. It changes one test file and leaves 2,836
files intact. The resource selectors end in
`chain_recovery_development_tests::selected_structural_chain_resource_<arm>_map_37`,
with `structural` and `structural_cost` for the two arms. Run each with
`--exact --ignored --nocapture --test-threads=1` in a fresh process.
The paired capture and child logs are in `target/cpu-structural-chain-resource/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `50625fee3346658e6913158c530dcd7ef6ad88d543c865253c3e6d57ae7669e2` |
| Source proof | `f1b34c2c22e901241b46e79ebd7af50f5a3dc1e6194cff2674f6392f4e649456` |
| Capture script | `44052bbec6173999f2cdafb2edd58434631d8fff51314d350232743d9442d2cf` |
| Measurements | `bae1ece77335d04302552ccf784a3d9a15c933f40e26acf70e7658e469b4ff2f` |
| Independent assessment | `58c2febc3b5654359884c278e8ce241d0cca494064fb275b7fbbd2c975ca4766` |
