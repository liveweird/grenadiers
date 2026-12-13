# Repeated frontier plants on map 17

The [development contact audit](cpu-reactive-pressure-development-2026-12-13.md)
finds that Search plants 95 of its 97 bombs in four tiles in row 1 as Seat One
against Reactive. This capture inspects ordinary ranking and physical admissions
during two late passes through that corridor. Simulation seed 101 reproduces
the exact timeout trajectory `8f195ef0c6cfa144`.

| First plant update | Plant tile | Direction | Move approach | Plant approach | Follow-up plant |
| ---: | --- | --- | ---: | ---: | --- |
| 10678 | `(5,1)` | West | −1703 | −1165 | 10699 at `(4,1)` |
| 10891 | `(1,1)` | East | −1524 | −1344 | 10909 at `(2,1)` |

At each first plant, the ordinary same-direction Move and Plant score
`[0,2,0,0,179]` through the first five fields. They win the same two
modeled response and movement-order pairs and have the same endpoints
after three updates. Neither models any demolition or collected upgrade.
The Plant wins on final approach. Each follow-up selects a bent plant in
the already occupied sequence, again with zero modeled demolition.

The visible observation immediately preceding 10891 names Frontier
approach `(3,1)` beside visible soft block `(3,2)`. The actor is still
in `(1,1)` when the selected program places its bomb. The native trace
shows no bomb in `(3,1)` in either captured corridor passage. This audit
captures ordinary decisions. It does not show whether delaying a bomb
produces safe demolition.

## Reproduction

Apply the [selector delta](fixtures/retained-search-map17-frontier-cycle.patch)
after the [pressure ranking fixture](cpu-reactive-pressure-audit-2026-12-13.md#reproduction).
It changes one test file and preserves 2,852 files. Build with Rust 1.99.1
and `cpu-experiments`. Run `selected_map17_frontier_plant_cycle --ignored --nocapture`
and the two inactive `pickup_plant_ranking` cases. The native test keeps ordinary
admissions, exact shadow and Replay43. The inactive ranking reports match outside
four elapsed fields. Local evidence is in `target/cpu-map17-frontier-cycle/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-map17-frontier-cycle` | `c0e6d51eca1a52a468870dd386f2af91854d532bc378bb221a535b43a9aa34fc` |
| `source-proof.json` | `eb85e179392819350915ab15ca8092f42a37ff7dca1340bb8e1053fedf08238f` |
| `build-final.jsonl` | `2fbaaa33edae7a39b0029c8564e12f478d6a297594fd83c66b950ce58e510e2d` |
| `selected-map17.stdout` | `b73200b88158f2604159a11bd4a9d1b7cb3b0dbb990eda20b9e4346b7ace57ee` |
| `inactive-pickup.stdout` | `3cf38e2dbaeee136588fd3ef84069be51a58d4f99707ad926f0f345b8df21963` |
