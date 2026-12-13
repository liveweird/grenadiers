# Board-derived junction recovery in Search

The fixed Map 31 experiment replaces a retained South escape with West
at the last open junction. This development candidate derives the turn
from an ordinary observation and checks it against the fixed replay.
[Fixed corridor experiment](cpu-map31-corridor-exit-2026-12-13.md)

## When Search considers a turn

Search first validates its current straight escape from one visible
opponent bomb. The candidate looks for a short dead end straight ahead,
a rival on one side of the junction, and an open side route away from
that rival. It checks that turn alignment leaves room for lateral
movement in the first three-update command. The target is the center
area of the neighboring tile, with a second open tile beyond it.

The turn keeps the same bomb and retirement time. Its duration comes
from the observed position, movement speed, turn tolerance and command
cadence. Both modeled movement orders must leave Search's full footprint
inside the chosen tile at retirement. The proof uses up to 8,192 work
units within the ordinary decision allowance. Later commands must pass
the ordinary renewal check. Search preserves the accepted turn until
the movement phase ends, then resumes ordinary choices.

The experiment uses the original plant-first draw and recomputing-route
loss as focused controls. The matched screen compares the recomputing
route with and without junction recovery in the six Reactive matchups
where Hard70 previously won and plant-first Search drew. Each pair uses
the same map, seat and simulation seed. [Six-match contact audit](cpu-reactive-pressure-development-2026-12-13.md)

## Map 31 and the matched Reactive cases

On Map 31, the board-derived rule chooses West at execution 7558. Search
clears the junction at update 7575 and wins at 7774, reproducing the
fixed trial's physical fingerprint `1a3c24a0d1e07dca` for both seed labels.
The proof uses 4,524 work units. Search renews six more West leases and
waits in the refuge through the original hazard's retirement at 7591.

The six matched map and seat pairs cover 12 seed labels. The recomputing
route records two losses and ten draws. Adding junction recovery changes
the two Map 31 labels to wins. The other ten pairs preserve the complete
physical and accepted-command traces. The two Map 31 seed labels produce
one distinct winning trajectory.

| Map 31 Seat One policy | Fingerprint | Result | Search work | Non-exempt stationary updates |
| --- | --- | --- | ---: | ---: |
| Plant-first | `4d24da5592552420` | Draw | 39,614,435 | 35 |
| Recomputing route | `200bf3fad0e7eb29` | Loss | 30,056,524 | 37 |
| Recomputing route with junction recovery | `1a3c24a0d1e07dca` | Win | 29,830,989 | 36 |

The new proof accounts for 4,524 work units and the board inspection for
45 more. Continuing the selected West direction skips optional searches
during the movement phase. The table measures total controller work,
including the decisions after the two replays diverge.

## Full development comparison

The eight-map screen pairs both seats and seed labels against Hard70,
Standard62 and Reactive. It completes all 96 pairs. Only the two Map 31
Reactive labels change inputs or physical trajectory when the junction
rule is enabled. Four Standard62 labels on maps 37 and 43 spend 68–96
units checking terrain without attempting a turn. Their commands,
physical trajectories and outcomes match the controls. Both attempted
turns complete their proofs. No case exercises a rejected proof after
spending planning work, which could reduce the budget for later optional
searches.

| Policy | Wins | Draws | Losses | Points out of 96 |
| --- | ---: | ---: | ---: | ---: |
| Recomputing route | 14 | 74 | 8 | 51 |
| Recomputing route with junction recovery | 16 | 74 | 6 | 53 |
| Earlier plant-first archive | 22 | 74 | 0 | 59 |
| Earlier Hard70 archive | 30 | 56 | 10 | 58 |

The archived baselines use the same map, seat, simulation seed and
opponent keys. The six remaining losses occur with either recomputing
policy. They are the paired seed labels for Map 29 Seat One versus
Reactive, Map 31 Seat Two versus Standard62, and Map 43 Seat Two versus
Hard70. Keep plant-first as the development control. The route that
made contact on Map 31 still needs a narrower selection rule before it
can replace ordinary navigation. [Earlier matched baselines](cpu-plant-first-hard70-2026-12-13.md)

## Reproduction

Apply the [junction recovery fixture](fixtures/retained-search-junction-recovery-development.patch)
after the [fixed corridor exit stage](cpu-map31-corridor-exit-2026-12-13.md#reproduction).
The reconstruction changes or adds ten files and preserves 2,869 files.
Build the server library tests with Rust 1.99.1 and `cpu-experiments`.

- `selected_map31_junction_recovery_native_triplet --ignored --nocapture`
  pins the original controls, the turn's admissions and clearance, and the win.
- `selected_junction_screen --ignored --nocapture --test-threads=4`
  runs the six matched Reactive case selectors.
- `selected_junction_development --ignored --nocapture --test-threads=8`
  runs the eight development map selectors.

All 15 server selectors and 201 core CPU experiment tests passed. The
native comparisons recorded exact shadow and accepted-input replay with
zero action rejections. Repository checks passed. Local evidence is under
`target/cpu-map31-junction/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-junction-pinned` | `b2081f04b4ded6d06da8e7f83b6df133338c870a7fde48565ffe000e83f467a1` |
| `source-proof.json` | `3af242dd901ed9c896ef8fa16178c4c731b79c1540a48f2c85fe241098bcbd5d` |
| `build-pinned.jsonl` | `2b38cd0d9a94c2953b956cfb5cabeaecc4dc21acfba157089df2ccb3a529f498` |
| `focused-pinned.stdout` | `c34f2478636ebf2295133b01e04e6002d1b1c01ce34b2d5fd42e271e47353744` |
| `screen-pinned.stdout` | `574d1967a5e745074435f3d2d14b3b3e8b20f3583d4a640521c293eb3e4f435c` |
| `development.stdout` | `2cbd4b3aa501f5db47e0e3a11bf2f7b679d1e2711705ad6ba8e10b744b59fb8d` |
| `core-experimental.stdout` | `182a6d271a5696bfc1989b2de3c787bfe24f8c3098a3090f92f2c92a67040098` |
