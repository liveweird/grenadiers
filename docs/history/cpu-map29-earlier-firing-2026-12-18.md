# Earlier firing positions after the Map 29 dodge

## Matched approach

The [previous Map 29 follow-up](cpu-interception-follow-up-2026-12-17.md)
reached `(7,3)` at 9975 after Standard62 dodged the bomb placed at `(5,4)`
on update 9907. Standard62 stayed centered in column seven at
`(7680,2713)`, facing South. Its first modeled South steps put its footprint
over `(7,3)`. The occupied-scene branches rejected that overlap at
publication. After the first fire expired, the conservative fresh-plant
guard rejected the same overlap at the first modeled step. Search had
spare capacity and the tile was open.

Two evaluator trials replace the verified Stop at 9976 with a newly
proved South leg. Both retain the same accepted commands for both actors
before execution 9976 and identical physical states through 9975. They
keep the old bomb in the hazard forecast, renew the South approach
normally and require a stopped refuge through the original retirement
boundary.

| Destination | First full entry | Native result |
| --- | --- | --- |
| `(7,4)` | 9995 | Stop was proved separately at 9997. At 10120, after the first fire cleared, ordinary search planted a range-three bomb and escaped South then West. |
| `(7,5)` | 10015 | The retained route stopped at its scheduled end, 10018. Search found no completed plant from that tile in the sampled decisions. |

The row-four plant completes all four ordinary branches in 34,206 of
65,536 work units. Its sole detonation occurs at 10300. Search is alive
at `(5,5)` and survives the flames. Standard62 goes north, then turns away
to `(8,1)`, and survives. Both rows time out. The row-four bomb is
placed 750 updates earlier than the matched column-seven control's bomb,
which would detonate after the round ends.

## Evaluating the long escape first

At 10000 the new row-four position was clear of the rival's projected
footprint, but the original bomb was still live. The normal search tried
several unsafe escapes and ran out of work partway through the 84-update
straight South escape. The evaluator trial starts with that same
terrain-derived escape after the accepted Stop. It retains the original
bomb in the forecast and evaluates all six occupied-scene branches. If
the proof fails or is incomplete, the trial keeps the certified Stop.

This ordering completes the proof in 51,913 of 65,536 units and admits
a range-three bomb at `(7,4)` on 10000. Both actors' accepted commands
and physical states match the ordinary row-four arm through the preceding
update. The original bomb detonates on 10087. The added bomb detonates
alone on 10180, with Search alive at `(7,8)` and Standard62 at `(8,1)`.
Search survives both blasts and the round times out. Standard62's
accepted input diverges after placement and it escapes the column again,
even though all six modeled branches predict a win.

The early plant is 120 updates ahead of the ordinary row-four arm and 870
updates ahead of the matched column-seven control. This is a timed
evaluator comparison after a shared paid plant. It establishes a legal
early attack and escape in that replay. A responsive rival can still
evade that attack.

## Reproduction

Start from the [Stop recovery fixture](cpu-quiet-firing-lane-stop-resume-2026-12-17.md#reproduction).
Apply the [earlier Map 29 firing fixture](fixtures/retained-search-map29-earlier-firing.patch)
with `git apply --unidiff-zero`. Run with Rust 1.99.1 in the resulting
source tree.

```sh
cargo test -p grenadiers-server --features cpu-experiments --lib -- \
  selected_map29_earlier_firing selected_interception_follow_up_map29_routes \
  selected_lane_stop_resume_native selected_lane_stop_resume_map_17 \
  selected_lane_stop_resume_map_41 --ignored --nocapture --test-threads=5
```

All five selectors passed. The native Map 37 win reproduced. All 24
Map 17 and Map 41 cases matched the previous physical fingerprints,
outcomes, planning work and finite-wait counts. The Map 29 comparisons
passed exact shadow execution and accepted-input replay. Local evidence
lives under `target/challenger-map29-earlier-firing/`.

| Evidence | SHA-256 |
| --- | --- |
| Native and protected replays, `final.log` | `833aef192ab6aa227b353516d7badee2cdd326554a201f54cb5f6a00dac5030c` |
| Protected comparison, `protected-comparison.txt` | `a2c7d96434f37741a2020d13b3869e7bd229183e640e9880dc9a599ad7c801c6` |
