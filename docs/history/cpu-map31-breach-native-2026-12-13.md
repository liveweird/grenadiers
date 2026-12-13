# Testing a route toward Reactive on map 31

In the six-match contact audit, plant-first Search drew against Reactive
from Seat One. It planted 91 bombs and stayed at least ten tiles away.
Hard70 won the matched case with 19 bombs and approached within one tile.
The comparison isolates a reachable route as the first thing to test.
[Contact audit](cpu-reactive-pressure-development-2026-12-13.md)

The static breach probe found an open approach at `(1, 3)`, next to the
soft block at `(1, 4)`. It required ten soft blocks and 22 steps on the
full route. A native feasibility probe completed a South move toward that
approach at update 184. The new trial gives the approach to the ordinary
controller as its Frontier target and lets the existing movement, plant
and escape forecasts select each action. [Native approach probe](cpu-map31-frontier-approach-2026-12-13.md)

One arm keeps that first goal until the barrier clears. The other chooses
another route when its current barrier clears or its approach becomes
unreachable. Both run only with a quiet, visible frontier. The existing
reachable-opponent and pickup objectives take priority. Route evaluation
charges the normal planning budget.

## Native result

Both route arms first change an admitted input at 183 and a physical
step at 184. Search removes `(1, 4)` with its own detonation at 376,
240 updates earlier than the control. It first enters the opened tile
at 613 instead of 864. The control eventually opens that same block,
so the useful question is what happens beyond it.

| Policy | First barrier cleared | Bombs placed | Closest separation in arena units | Updates within three tiles | Match result |
| --- | ---: | ---: | ---: | ---: | --- |
| Plant-first control | 616 | 91 | 10,458 | 0 | Timeout draw |
| First barrier only | 376 | 97 | 15,658 | 0 | Timeout draw |
| Recompute after each breach | 376 | 58 | 644 | 304 | Loss after 7,600 updates |

One tile is 1,024 arena units. The recomputing route reaches close range
at physical update 6391 and produces 43 updates on adjacent tiles. Search
clears four successive named barriers before ordinary rival engagement
takes over. The route makes contact, but the tested Search policy loses
the encounter. The full draw remains the development control.

## The loss in the corridor

At update 7600, Search plants at `(7, 7)`. Reactive plants at `(7, 5)` at
7618. Search stops in `(7, 6)`, where the two neighboring columns are
solid walls. Every sampled decision from 7753 to 7780 has no active
continuation and refuses the scene before evaluating a movement root.
Search's bomb detonates on schedule at 7780 and triggers Reactive's bomb
18 updates ahead of its own fuse. Search dies in the corridor. Both seed
labels reproduce the same physical trace. None of the three route arms
produces an unobstructed nominal focal detonation aligned with the living
rival.

## The plant decision at 7600

The focused corridor trial keeps the recomputing route and matches the
original observation and North-plus-Bomb choice at 7600. It uses the best
non-plant proposal that the ordinary search already completed. Both the
original plant and the alternative retain ordinary scoring and safety
checks. Choosing the alternative costs one work unit. The trial leaves
later decisions to the normal planner.

Both seeds admit North without Bomb and confirm that Search leaves no
bomb at `(7, 7)` at update 7600. Search survives the original death tick
at 7780. Reactive's bomb then detonates at 7798 and kills Search, still
in `(7, 6)`. The replay records a loss after 7,618 running updates.
Omitting the plant delays elimination by 18 updates. A follow-up can
test whether Search can take an exit before Reactive closes it and
diagnose the later scene refusals with a concrete escape witness.

## Reproduction

Start from the frozen native feasibility archive and apply the
[native breach delta](fixtures/retained-search-map31-breach-native.patch).
Build the server library tests with Rust 1.99.1 and `cpu-experiments`.
Run `selected_map31_seat_one_reactive --ignored --nocapture --test-threads=2`
for both seed labels. The core library filter `frontier_breach` covers the
static route and its work limit. Local evidence is under
`target/cpu-map31-breach-native/`. [Feasibility archive](cpu-map31-frontier-approach-2026-12-13.md#verification-and-reproduction)

For the corridor trial, apply the additional delta and run
`selected_map31_corridor_plant_causal_native_comparison --ignored --nocapture`.
It checks each seed against its matching recompute arm. Local evidence is
under `target/cpu-map31-corridor-plant/`. [Corridor plant delta](fixtures/retained-search-map31-corridor-plant.patch)

Both seed labels produced the fingerprints below. All three native
server tests, five core route tests, and repository checks passed. Both
patch reconstructions matched the corresponding source proof. The
corridor test asserts the replacement and missing plant. The captured
admission separately confirms North was accepted with no refusal, manual
command, or accepted bomb.

| Policy | Replay fingerprint |
| --- | --- |
| Plant-first control | `4d24da5592552420` |
| First barrier only | `31cca7bbac6c3292` |
| Recompute after each breach | `200bf3fad0e7eb29` |
| Recompute with the plant omitted | `b413e8b2270d1a1b` |

| Local evidence | SHA-256 |
| --- | --- |
| Breach test binary | `4131213be4e3c0cee41fe435b7b02f967265b60963a5cd5394314be54d55dbb0` |
| Breach `source-proof.json` | `afec02a88ae8252eedd2baed188ab8c9431b1c0cf463dfe5795f65b84a6a1d4b` |
| `terminal.stdout` | `fbe7247b6f75d558020869fb75430a9b35a65af0c3dc18f957b0bb44bb948dfb` |
| `core-final.stdout` | `f3bb43f3dcd4b8c44d865947b89c624ebe746d3bad4795230a29b179d9ea5d94` |
| Corridor test binary | `de925ea07f22c46563d4e3e9c9931769e3e5e4701ba95a1b748d66d9ddccb798` |
| Corridor `source-proof.json` | `60efd4b131977d1b7629df94b424ae4334a6b724cfebca556feff28db30d046d` |
| `corridor-pinned.stdout` | `153d804e4e4e016b5505b038d65712feebc5584fbb29c739a846f78eca45be2f` |
