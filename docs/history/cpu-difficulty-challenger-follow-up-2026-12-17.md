# Solo difficulty and development replay follow-up

## Solo opening in the browser

The v1.3.86 release image ran in two isolated Compose projects. Chromium started
Solo through the game UI on Standard and Hard. Each pair used the same saved
round seed and initially matching arena, lairs and pits. All 22 optional items,
storm, lairs and pits were enabled. The human seat stayed still so both CPUs
faced the same opening. The browser sampled the first 900 running updates
(15 seconds) and opened the CPU intent panel for each match.

| Arena seed fixture | Difficulty | First CPU bomb | CPU bombs | CPU pickups | CPU tiles visited | Longest sampled pause |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `arena-v3-cpu-pickup` | Standard | 25 | 3 | 2 | 6 | 165 |
| `arena-v3-cpu-pickup` | Hard | 25 | 3 | 2 | 6 | 165 |
| `arena-v3-lairs` | Standard | 25 | 4 | 1 | 10 | 165 |
| `arena-v3-lairs` | Hard | 25 | 4 | 1 | 10 | 165 |

Both CPUs survived the sample on both layouts and had the same sampled travel
distance within each pair. The longest unchanged sampled position spanned
updates 72–237 in all four runs. Sampling every three updates can miss movement
between snapshots. The pause alone gives no evidence of a blocked route or
failed planner. The CPU intent endpoint returned live data for both levels.
These brief, idle-opponent samples leave combat pressure and human difficulty
validation open.

On the lair fixture, a follow-up used the keyboard to plant at `(2,1)` and
retreat into the west passage. Both sides survived through update 900 in both
matches. Each CPU placed four bombs and collected one pickup. Its first bomb
detonated at update 205 and fire was visible at the origin through the sample
at 234. The human bomb landed at update 40 on Hard and 58 on Standard. That
timing difference limits comparisons of the subsequent movement and intent.

## Frozen challenger cases

The Map 23 plant-first development partition still reproduces its results with
exact shadow and accepted-input replay. On Map 23 Seat One versus Reactive,
the frontier-lane treatment keeps South and omits the control bomb at drain
tick 2961. The input history matches through tick 2960. The treatment turns the
timeout draw into a win at tick 9139. Reactive dies to its own later bomb.
The same generic rule loses the protected Map 41 Seat Two win versus Reactive
and turns the corresponding Hard70 draw into a loss. [Native outcomes](cpu-frontier-lane-outcomes-2026-12-13.md)

The Map 37 completed-turn trial again wins Seat Two versus Reactive at
6,826 updates and retains the prior Seat One win versus Standard62 at 9,796.
The earlier direct trial showed how the plant escapes to the east and clears
the soft block to the west. The completed-turn gate still trades the Map 17
Seat Two win versus Standard62 for a draw, so the control remains plant-first.
Separately, the later-fuse trial recovered the Map 37 Seat One losses versus
Hard70 to draws. [Paid plant](cpu-map37-paid-frontier-plant-2026-12-14.md) ·
[Completed turn](cpu-frontier-completed-turn-2026-12-14.md) ·
[Later fuse](cpu-map37-future-fuse-native-2026-12-14.md)

The repeated runs used the existing frozen development executables and
selectors documented with the original comparisons. Both are useful controls
for future changes that can retain the Map 17 and Map 41 results within existing
work limits. [Development comparison](cpu-plant-first-hard70-2026-12-13.md)

## Post-flame frontier trial

The Map 37 Reactive arm had a flame on the eastward escape tile at the
preceding observation. The regressed Map 17 and Map 37 Standard62 arms had
flames elsewhere. The trial reused the completed-turn check and required
consecutive observations in the same actor tile, with a flame on the adjacent
exit in the first observation and a clear exit in the second. It charged for
the public flame scan and kept the existing planting and escape checks.
At the winning plant's decision, all four modeled branches completed and
bound a checked continuation. Paid work had reached 40,559 units at the end
of the candidate proof. The 65,536-unit decision cap remained in place.

The 96-case development comparison against plant-first with the urgent-fuse
guard gained one physical win. The two seed labels for Map 37 Seat Two versus
Reactive share a fingerprint. Both changed from a timeout at 10,800 updates to
a win at 6,826. The other 94 cases retained their outcome, duration and
physical fingerprint, including the Map 17 and Map 41 control outcomes. All
96 kept exact shadow and accepted-input replay.

| Metric across the 96 labels | Control | Post-flame trial |
| --- | ---: | ---: |
| Wins / draws / losses | 22 / 74 / 0 | 24 / 72 / 0 |
| Total focal planning work | 6,049,466,286 | 5,896,092,986 |
| Witnessed non-exempt stationary updates per 1,000 controllable updates | 9.36 | 9.45 |

The 94 cases with identical physical trajectories incurred 1,326,832
additional focal work units in total. The overall reduction includes the two
shorter Map 37 episodes and their changed trajectories. The trial scores
60 out of 96, up from 59 for the development control. It remains a challenger
comparison under the existing promotion criteria.

### Reproduction

Apply the [post-flame fixture](fixtures/retained-search-post-flame-frontier.patch)
with `git apply --unidiff-zero` after the
[completed-turn fixture](cpu-frontier-completed-turn-2026-12-14.md#reproduction).
Run these checks in the resulting source tree. The 96-case comparison used
the server's debug test profile and the saved urgent-fuse control output.

```sh
cargo test -p grenadiers-core --features cpu-experiments --lib frontier_completed_turn
cargo test -p grenadiers-server --features cpu-experiments --lib selected_frontier_post_flame_pilot -- --ignored --nocapture
cargo test -p grenadiers-server --features cpu-experiments --lib selected_post_flame_frontier_plant_first_urgency_map_ -- --ignored --nocapture --test-threads=8
```

The eight map tests cover 96 labels. Local evidence is under
`target/challenger-map37-dec17/`.

| Evidence | SHA-256 |
| --- | --- |
| Archived fixture | `181d58df14ee0e2f1d8ce2e8fe54c5b71aca13e324ba16833211ec1e4a5567f3` |
| Development run | `706ab30126b9263972c707aabb5332f9871042aa1b8fa8b880f9d3bcd1ae83ea` |
| Development comparison | `651fe73a87c49ddced04854f62a07ea087ae705aebad75739ca275d860572f84` |
