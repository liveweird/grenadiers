# Frontier lane preference development screen

The [fixed map 17 witness](cpu-map17-frontier-lane-2026-12-13.md) delayed
planting and let ordinary Search destroy a named block from its adjacent lane.
This opt-in experiment generalizes the move preference to a quiet, visible
Frontier decision. It uses only completed ordinary roots, after arbitration.

The alternative is a same-direction Move with the same first five score fields,
the same ordered branch wins and three-update endpoints, and zero modeled
demolition and upgrades in every branch of both programs. The Frontier approach
must be on an open straight corridor in that direction and adjacent to a
visible block the current bomb position could not reach. The checks use the
remaining planning allowance. Existing continuations and occupied boards use
ordinary Search.

## Result

| Focal policy | Wins | Draws | Losses | Points out of 96 |
| --- | ---: | ---: | ---: | ---: |
| Plant-first Search | 22 | 74 | 0 | 59 |
| Frontier lane preference | 26 | 68 | 2 | 60 |
| Authentic Hard70 | 30 | 56 | 10 | 58 |

The experiment makes 202 substitutions and changes 16 physical matchups.
Search gains wins against Reactive on map 23 Seat One and against Standard62
and Hard70 on map 31 Seats One and Two respectively. Map 41 Seat Two loses
its Reactive win and turns its Hard70 draw into a loss. Each change repeats
under both seed labels. The paired gain against Hard70 is 2.08 percentage
points, with a map-clustered 95% interval of −4.09 to +8.26 points.

Non-exempt stationary updates fall from 8,920 in 957,262 updates to 8,586 in
933,796. In three paired matchups against Hard70, each lasting 10,800 updates,
stationary counts rise by more than 20%. Map 17 Seats One and Two rise from
54 to 82 and 84 to 106 respectively. Map 41 Seat One rises from 5 to 28.
Keep the plant-first control. This candidate falls below the playing-strength
threshold and fails the paired progress check.

## Verification and reproduction

Apply the [screen delta](fixtures/retained-search-frontier-lane-development.patch)
after the [pickup preference fixture](cpu-pickup-move-development-2026-12-13.md#reproduction).
It changes or adds nine files and preserves 2,847 files. Build with Rust 1.99.1
and `cpu-experiments`.

- Core selector `frontier_lane_preference` covers four geometry and budget cases.
- Server selectors `selected_frontier_lane_development_map_` and
  `selected_plant_first_hard70_match_map_` cover the active and inactive leagues.
- The two `selected_pickup_move_map` cases match the earlier opt-in Pickup
  results outside four elapsed fields.

All 192 inactive Search and Hard70 reports match the archived league outside
four elapsed fields. All 96 active matches use ordinary admission and exact
shadow and Replay43. Local evidence is in `target/cpu-frontier-lane-development/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-frontier-lane-canonical` | `cd5aa2c16e75b62c6719b576d66e70280ea75ffa42e51a246ae1d0b2366ff822` |
| `source-proof.json` | `7b1f1c9a603418153b9cf03d914a7a5e58278524b38064a2fa501d11608dbd02` |
| `build-canonical.jsonl` | `309d75a1e1c305827510dcef6277864071bf7900a5f0cba24bdcf32b4fec2f90` |
| `core-final.stdout` | `442273262d48c04c42634284b6295affa4a88892258ccd2d43b92029accf01ed` |
| `frontier-lane-active-final.log` | `fd4e94e2320dc9b705b93ece1b00a819b51603f7a3b1beb78020829ac3b3cfdc` |
| `frontier-lane-inactive-final.log` | `203885ebd54ca6b38ac06b6d7b26c2e05b982dff8d7e24a2bbea893f4daf810e` |
| `frontier-lane-summary.json` | `3e34005f4e8e74e2beda3e2e905648ca734ae05fa5a09a970dca2e27ddafc6b2` |
| `pickup-compatibility.log` | `5cc49f8ffab1d486b5b00494850ef8aa717559c6fe54d41c301d911423aea299` |
