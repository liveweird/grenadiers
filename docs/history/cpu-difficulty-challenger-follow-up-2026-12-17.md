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
