# Hard70 deaths and stopped movement in current default rounds

Eight Replay43 development rounds use one scripted human and three Hard70
bots, with all items, the storm, respawning lairs and default spikes. Each
round is the ordinary arm of the [four-seat screen](cpu-hard70-current-passive-refuge-2026-12-14.md).
The audit preserves its result, duration, queue accounting and native replay.

| Terminal evidence | CPU eliminations |
| --- | ---: |
| Exact mob footprint overlap | 10 |
| New flame with same-update bomb detonation | 5 |
| Raised spike at the actor's cell | 1 |

All eight Seat Two eliminations have exact mob footprint overlap. This
includes cross-tile contact. In Map 67 with the bomb-retreat script, two
mobs are both 628 units from the actor along one axis at update 1119,
within the strict 640-unit contact bound. Seat Two held its exact position
from 1101 while the gap fell from 1089 units. It accepted a fresh Stop
every three updates and its public observations showed no movement freeze.
The Map 41 fixed-idle case also accepts repeated Stops while a mob closes
from 1107 units to 621, overlapping at update 898.

Across the 24 per-seat longest stationary spans, 3,897 updates follow an
effective Stop, 49 have a Waiting intent label, and eight have an effective
directional input with no displacement. The longest span is 195 updates.
The direction count alone gives no collision cause. The trace separates
pre-operation input ticks from post-step physical and publication ticks.
The next audit compares actual worker bases and certificate failures in
Map 67 and Map 41 before changing the planner.

## Reproduction

Apply the [native observation fixture](fixtures/cpu-current-default-terminal.patch)
to commit `20a4c6100f916552859a3d9553f63a5d69d6e2be`. Build the server
library tests with Rust 1.100.1 and `cpu-experiments`. Run
`selected_current_default_terminal --ignored --nocapture`. Both shards and
all eight exact native replays pass. The fixture changes or adds six files
and preserves 3,253. Local evidence is under
`target/cpu-current-default-terminal/`.

| Local evidence | SHA-256 |
| --- | --- |
| `source-proof.json` | `e1265e1c9c355d960f16eb3bdd699c9eaf5b1023e1f8e3d7d660b37ee31c403b` |
| `grenadiers-server-current-default-terminal-exact` | `373abfccb7cc9ad91a0e882eb0771ab3f37a449f2bf1f3fdda97f939398776df` |
| `build-exact.jsonl` | `7876f1912a02866f6faf36fa5477b51fa501662c2c2572f3fe4a12b6970cee90` |
| `native-exact.log` | `9b04c7bbca41c78c8433d1cbbc058d70bc2a4b22bbabe6c97e193d6d8d73a5b2` |
