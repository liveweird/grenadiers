# Interception pressure in frozen development replays

## Screening by detonation time

The [close-attack comparison](cpu-close-attack-development-2026-12-17.md)
showed that a rival within range at placement can leave before detonation.
This screen used the same post-flame challenger on eight development maps,
both seats and three reference controllers, with simulation label 101.
All 48 controls reproduced their saved physical fingerprints, results and
durations, with exact shadow and accepted-input replay.

In the 36 timeout draws, 24,140 directional move proposals omitted Bomb
and met the observation and placement filters. Of those, 608 matched the
control rival's footprint at nominal detonation using the placement-time
blast geometry. In 47, the observation was quiet, the rival was outside the
blast at placement, Search was outside it at nominal detonation in the
control, and the control had no subsequent plant at that origin before
detonation. In 29 of those, the future rival tile had at most two terrain
exits in the placement view. Counts include repeated observations in the
same encounter. The later rival position is evaluator evidence. Search
never sees it when deciding.

## Matched native trials

At 12 screened updates, the diagnostic evaluated the ordinary roots and
found four completed plants with the control's initial movement. Each
retained a North-then-West escape and passed both collision orders under
Continue and Counter. Full selection used at most 42,035 of 65,536 units.
The native trial preserves both players' accepted prefix and adds only
Bomb alongside the existing North input at the intervention. The plant
uses the native queue and engine.

| Case | Plant update and tile | Rival tile at detonation, control | Rival tile at detonation, trial |
| --- | --- | --- | --- |
| Map 29 Seat Two vs Standard62 | 9907, `(5,4)` | `(5,2)` | `(7,2)` |
| Map 37 Seat One vs Hard70 | 8683, `(11,6)` | `(11,8)` | `(12,7)` |
| Same Map 37 case | 8710, `(11,6)` | `(11,9)` | `(12,7)` |
| Same Map 37 case | 8740, `(11,6)` | `(11,9)` | `(12,7)` |

The added bomb was the only source of new flames at detonation in each
trial. Its actual flames covered the control rival's footprint and missed
the trial rival. In each pair, the rival's first accepted input difference
came after placement and before any further plant in either arm. Rival
positions diverged before detonation. Search survived through flame expiry,
and both players lived to the 10,800-update timeout in every arm. The
three Map 37 pairs test timings of the same encounter.

## Rule based on the visible exit

On Map 37, the rival is in `(12,7)`. Its sole open cardinal exit, `(11,7)`,
is in the candidate's blast. The opt-in rule uses only the current
observation. It selects a completed same-movement plant when the rival
has exactly one open cardinal outlet, that outlet is in the blast, and
the rival's current footprint is outside the blast. It charges the terrain
and blast checks to the ordinary decision allowance. Map 29 has two
open exits at placement and falls outside this rule.

The Maps 17 and 41 screen preserved all 24 trajectories. Across all 96
development labels, both controllers scored 60 points with 24 wins and
72 draws. The rule changed one physical trajectory (both labels for Map 37
Seat One vs Hard70). The other 94 cases kept their fingerprints, including
the [post-flame Map 37 win](cpu-difficulty-challenger-follow-up-2026-12-17.md#post-flame-frontier-trial).
The changed case recorded 12 planner selections, starting at update
7639. Its first selection placed a bomb at `(11,4)` in the matched native
replay. At detonation 7819, the flames reached the outlet `(11,7)`.
The rival stayed in `(12,7)` in both arms, clear of the flames, and Search
survived through expiry at 7849. The first selection changed the rival's
movement within its tile before detonation without intercepting the
control route.

Search placed 32 bombs overall, up from 25, and spent 4,990 updates
stationary, up from 3,985. Its measured non-exempt stationary updates
stayed at 88. The rule spent 631,648 units on geometry checks across
96 labels. Total focal planning work fell from 5,896,092,986 to
5,867,255,418 units with the changed trajectory. The rule remains a
development comparison.

## Reproduction

Start from the [close-attack fixture](cpu-close-attack-development-2026-12-17.md#reproduction)
and apply the [interception fixture](fixtures/retained-search-interception-development.patch)
with `git apply --unidiff-zero`. Run these selectors with Rust 1.99.1 in
the resulting source tree. The protected map gate can be run separately
with the two `selected_interception_pressure_map_17` and
`selected_interception_pressure_map_41` filters.

```sh
cargo test -p grenadiers-server --features cpu-experiments --lib \
  selected_interception_ -- --ignored --nocapture --test-threads=8
```

Local output lives under `target/challenger-interception/`.

| Evidence | SHA-256 |
| --- | --- |
| Development selectors and prior Map 17 check, `final.log` | `1f40019c532466401920439d9b09d41ec4adec85b44a56aa0dea5263c645f090` |
| Matched native rerun, `matched-final.log` | `01d0926e506816b925f408f6f5a912baf23444a6e9dc0f1b756df11778f05c25` |
| Development comparison, `final-comparison.txt` | `7d2164074f15a78e9396715b88bebe8214875fcd4ed2c605d1f4b20d321d2b31` |
