# Plant-first Search against authentic Hard70

This compares the plant-first Search variant and authentic Hard70 as
focal contenders in the same release executable. Both play the same
development maps, physical seats, simulation seeds and controller seeds
against Hard70, Standard62 and Reactive. They use the existing controlled
league, fair observations, ordinary admission and exact Replay43. The
focal and reference identities remain distinct in each report.

## Playing strength

All 96 pairs reach a natural result. The two seed labels match in outcome
and physical fingerprint in all 48 arena, seat and opponent groups. The
paired interval therefore groups differences by the eight development
maps. A win scores one, a draw scores one half and a loss scores zero.

| Focal policy | Wins | Draws | Losses | Points out of 96 |
| --- | ---: | ---: | ---: | ---: |
| Plant-first Search | 22 | 74 | 0 | 59 |
| Hard70 | 30 | 56 | 10 | 58 |

The paired gain is 1.04 percentage points, with a map-clustered 95%
interval of −5.86 to +7.95 points. The existing promotion threshold
requires at least five percentage points and an interval excluding zero.

| Reference opponent | Search points | Hard70 points | Hard70 wins that Search draws |
| --- | ---: | ---: | ---: |
| Hard70 | 18 | 16 | 6 |
| Standard62 | 20 | 17 | 2 |
| Reactive | 21 | 25 | 12 |

Those 12 Reactive labels represent six physical matchups. Search draws
several of them despite frequent bombing. On map 17, seat One plants
97 bombs to Hard70's 21. On map 37, seat Two plants eight to Hard70's
20. These case counts suggest different pressure problems and give
specific matchups for diagnosis. The aggregate score supplies no causal
explanation for individual wins.

Finite-wait witnesses count 8,920 non-exempt stationary updates in
957,262 Search updates and 752 in 865,444 Hard70 updates. That is
9.32 and 0.87 per thousand respectively. The comparison uses the
available witness coverage and shows a material remaining progress gap.

All 96 Search reports match the saved plant-first run after removing
four elapsed fields. For Hard70, the 64 earlier authentic-opponent
records available in the corrected development snapshot match outcome,
update count and physical fingerprint. This screen measures controlled
playing strength. Worker pace, complete non-exempt stall coverage,
resource acceptance and held-out selection remain separate checks.

## Reproduction

Materialize the [plant-first fixture](cpu-map23-frontier-plant-2026-12-13.md#evaluate-ordinary-plants-before-optional-work)
and apply the [same-binary Hard70 comparison delta](fixtures/retained-search-plant-first-hard70.patch).
It changes one test file and preserves 2,849 files byte for byte.
Build the release server library tests with Rust 1.99.1 and `cpu-experiments`.
Run the eight tests selected by `selected_plant_first_hard70_match_map_`
with `--ignored --nocapture --test-threads=8`. Local evidence is in
`target/cpu-plant-first-hard70/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-plant-first-hard70` | `4c7763f39718e986c72ae0e47e63138bf35a5dc40650539d8873f861745a0ce8` |
| `source-proof.json` | `27c7d551bb97905dd38c7806ef804197cde4b071e2bad93b35cfcd3f95e2ca3e` |
| `hard70-match-build.jsonl` | `df842ec06e7081e9eda0843dc7e764fed194f71c7b3dc338ebe58570b11ac559` |
| `plant-first-hard70-96-pairs.log` | `45353337077758f75332563a73948e8bbb84598171f47b5a1e31d6bfcbb3ee81` |
| `hard70-comparison-summary.json` | `0686e7e7047761bb3202306e63fa279f30be4b2fb82eccfbc478becc8b37417d` |
