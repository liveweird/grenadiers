# Screening straight escapes from a shared blast lane

The [fixed East trial](cpu-straight-plant-escape-2026-12-14.md) turned
the Map 31 loss against Standard62 into a draw by retaining a completed
escape after its plant. This screen replaces that fixed match location
with a rule derived from the current observation and rollout results.

## The geometry rule

The rule applies to a straight plant in a duel where Search can reach
the rival and observes no bombs or flames. Search derives the proposed
bomb's tile and range from the existing branches. The rival must be
behind the bomb on the same row or column within blast range. All four
branches must agree on one endpoint ahead of the bomb beyond that
range. The existing binder also requires the same bomb cell, range and
detonation in each branch, with no speed change during the escape.

Search charges the branch checks before running them. If it cannot bind
the program, the original completed plant remains available. Activation
still requires the admitted plant and the observed bomb. Each later
movement lease goes through the normal continuation safety check.

## Focused replay results

| Matchup | Qualified route | Geometry rule |
| --- | --- | --- |
| Map 31 Seat Two vs. Standard62 | Loss `a8c6c0f4312cce90` | Draw `6b6a6e96b91adb6e` |
| Map 29 Seat One vs. Reactive | Win `413fecd6f0132214` | Same replay |
| Map 31 Seat One vs. Reactive | Win `1a3c24a0d1e07dca` | Same replay |
| Map 43 Seat Two vs. Standard62 | Win `f918693b110a71bd` | Same replay |
| Map 43 Seat Two vs. Hard70 | Loss `f6772ec8301fe6a1` | Same replay |

On Map 31 the rule binds once at the original 5734 plant. It observes
Standard62 in `(8, 1)`, the proposed bomb in `(10, 1)` with range two,
and the projected refuge in `(13, 1)`. It reproduces the exact fixed
East replay. The accepted inputs and physical steps of the other four
matchups are identical to their controls under both seed labels.

## Full development comparison

The structural arm runs the same 96 development cases. It attempts
12,858 checks, charges 102,864 work units and binds four candidates in
four case keys. Only four physical replays change. The two Map 31 keys
turn into draws. The two Map 41 Seat One keys against Standard62 remain
timeout draws with 15 non-exempt stationary updates per match. The
Map 41 binding changes the path and raises controller work per replay
from 54.3 million to 65.7 million units.

| Policy | Wins | Draws | Losses | Points out of 96 | Non-exempt stationary rate |
| --- | ---: | ---: | ---: | ---: | ---: |
| Qualified route | 18 | 74 | 4 | 55 | 1.222% |
| Qualified route with straight escape retention | 18 | 76 | 2 | 56 | 1.210% |
| Earlier plant-first archive | 22 | 74 | 0 | 59 | 0.932% |
| Earlier Hard70 archive | 30 | 56 | 10 | 58 | 0.087% |

The arm removes one distinct loss and keeps all qualified-route wins.
It still trails the plant-first control on score and stationary rate.
Carry it forward for route comparisons. Check the extra Map 41 work and
the remaining Map 43 loss before evaluating promotion.

## Reproduction

Apply the [structural escape fixture](fixtures/retained-search-corridor-escape-screen.patch)
after the [fixed East stage](cpu-straight-plant-escape-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_structural_corridor_escape_focused_native --ignored --nocapture`
for the paired trajectory checks and
`selected_corridor_escape_development --ignored --nocapture --test-threads=8`
for the development cases.

All nine server selectors and 206 core CPU experiment tests passed. The
native cases report exact shadow and accepted-input replay, empty queues
and zero rejections. The fixture changes or adds seven files and
preserves 2,884 files. Local evidence is under
`target/cpu-corridor-escape-screen/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-corridor-escape-pinned` | `d1c8878062a25a44feb8dad099808f91145a673c98380cf3a5efcee87004dcac` |
| `source-proof.json` | `a5fea84775085e2399dfda7b03eaddbc5cabcdde1c54907f6f1540177c1a4220` |
| `build-pinned.jsonl` | `020a29531dc7b1fa96b149168fb8130076c0d9f8a4098284062bc40983e0629b` |
| `pinned.stdout` | `73c4d0009c9f1c9eac9d85f9ece1ab709e49f1fca0f627d8022542b815400bbb` |
| `core-pinned.stdout` | `348073bea2f2bb54449b59fb7222d1496f625cdb20339d276a19c633634586c3` |
| `development-summary.json` | `98d3474b1dedc2762deb00fb0d35557f10aca74ddb6eea1006c8b1b39ae3a8b6` |
