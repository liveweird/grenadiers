# Matched Solo difficulty against a scripted player

The [earlier browser comparison](cpu-difficulty-challenger-follow-up-2026-12-17.md#solo-opening-in-the-browser)
compared brief openings against an idle human. This native screen runs
complete two-seat rounds against a fixed active script. Every case uses
Replay47, the current Easy68, Standard62 and Hard74 profiles, all optional
items, storm, lairs and spike pits. The real room driver admits the
commands, with the planning queue pumped deterministically in the test.

The script repeats a 260-update cycle. It moves one tile east of the
starting corner, places a bomb, goes back past the corner and waits south
of the blast until the fire expires. The fixed loop stays near the spawn
and gives each CPU the same survival scenario. The commands depend only
on running time while the human seat lives. Each arena starts with
identical physical state across the three profiles. The accepted human
commands match through the earliest terminal update in each group. Each
CPU plans and admits movement in all 18 rounds, with exact shadow
execution and replay.

## Results

The arenas were 41 and 53 on 11×9, 31 and 67 on 13×11, and 11 and 23 on
15×13. They all used simulation root 113 and CPU seed label 71.

| CPU profile | Wins | Median round updates | Bombs placed | Pickups | Tile transitions |
| --- | ---: | ---: | ---: | ---: | ---: |
| Easy68 | 0 / 6 | 779.5 | 7 | 2 | 132 |
| Standard62 | 0 / 6 | 1,515 | 16 | 7 | 260 |
| Hard74 | 0 / 6 | 846 | 16 | 3 | 135 |

Hard placed its first bomb before Standard on all six arenas. Hard
survived longer in one pair, matched Standard in one and was eliminated
earlier in four. On 15×13 Map 23, Hard survived 747 updates and Standard
survived 3,502. Both started from the same world and received the same
human commands through Hard's elimination.

Sixteen CPU eliminations end with a mob nearby, from 615 to 638 fixed-point
units along the widest axis, with no overlapping active flame or raised
spike in the terminal snapshot. The other two, both on Standard, end
with overlapping fire and a same-tick detonation. The event stream
identifies who was eliminated. The nearby hazards give leads for
mob-defense replays. Difficulty for human players and network play
still need playtesting.

## Reproduction

Run the following using Rust 1.100.1.

```sh
cargo test --release --locked -p grenadiers-server --lib -- \
  live_solo_comparison --include-ignored --nocapture
```

The matched opening check also runs in the ordinary library test suite.

Ten release-profile selectors passed, including the three Solo matrix
tests, the opening check and the existing 72-case Hard74 comparison.
The four Solo selectors also passed with direct planner activity and
movement assertions. Local evidence lives under
`target/cpu-live-solo-matched/`.

| Evidence | SHA-256 |
| --- | --- |
| Final Solo matrix and opening, `solo-final.log` | `0643b8c497bddf53c2a0a8345a517ad3f2ce134e81f4f6964665a235d719070a` |
| Solo and historical regression checks, `verified.log` | `63e9bdaf747610679e2d3b0d4f41dd69f9e1fbedd306411f7c2d72ba517a28a1` |
| Matched case comparison, `comparison.txt` | `097cb9f0e5a145eee5a1e66fd0eb42faf9f04162892cec70931a556d5151e512` |
