# Recovery checks at two later soft-block contacts

After the [successful map 17 native trial](cpu-timed-west-contact-native-2026-12-13.md),
the same recovery search was evaluated at the two
[recorded control contacts](cpu-timed-contact-later-controls-2026-12-13.md).
Each probe starts after three stationary updates under an accepted escape
command. A candidate qualifies if it finishes in another tile in both
movement orders, preserves projected outcome, demolition and upgrades, and
survives at least through the original retirement.

| Matchup against Hard70 | Decision | Original command | Original retirement | First exit in control |
| --- | ---: | --- | ---: | ---: |
| Map 17 Seat Two | 4099 | North into `(5,9)` | 4249 | 4359 |
| Map 41 Seat One | 4123 | South into `(11,3)` | 4258 | 4274 |

The probe keeps the recovery forecast through the later of the original
retirement and the nominal visible-hazard horizon. Both original escapes
forecast chain reactions. The nominal timers therefore extend the recovery
test beyond the original predicted retirement.

| Matchup | Recovery horizon | Combined work of 65,536 | Completed routes with a tile exit |
| --- | ---: | ---: | ---: |
| Map 17 Seat Two | 4267 | 43,076 | 0 |
| Map 41 Seat One | 4279 | 33,630 | 0 |

At both contacts, East and West survive in both movement orders and finish
in the starting tile. Those commands back the actor away from contact by
179 units on map 17 and 153 on map 41 in the first three updates. This probe
does not check whether that in-tile movement enables a later plan. The
original direction stays blocked. Moving directly away from the block makes
initial progress and fails the own-first survival rollout. No searched bend
completes in either case. An immediate Stop also stays in the original tile.

The probe preserves the exact control fingerprints `649e98570df82c28` and
`ce3eebcb170a6181`, with unchanged physical steps, ordinary inputs, controller
work, timeout draws and 106 and 28 stationary updates respectively. Shadow
and Replay43 are exact. These results bound the evidence for the [earlier
native improvement](cpu-timed-west-contact-native-2026-12-13.md) to its tested
contact. The existing search finds no eligible move for native adoption in
either follow-up replay.

Each root gets at most one perpendicular continuation. At the map 41
contact, the existing search generates North-to-West first, toward the bomb
in `(10,1)`. It leaves the open East turn into `(12,1)` outside the tested
candidate set.

## Reproduction

Apply the [later recovery delta](fixtures/retained-search-later-contact-recovery.patch)
after the [fixed recovery model](cpu-timed-west-contact-recovery-2026-12-13.md#reproduction).
It changes or adds four files and preserves 2,864. Build the server library
tests with Rust 1.99.1 and `cpu-experiments`. Run
`selected_later_contact_recovery_probes --ignored --nocapture`. The primary
`selected_timed_west_contact_recovery_probe` and the earlier
`selected_retained_contact_recovery_probe` also pass. Local evidence is under
`target/cpu-later-contacts-recovery/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-recovery-frozen` | `ba800835b7abc20c2054327d94eff3c15b81d2d4758ddd8bd802287bec119a3e` |
| `source-proof.json` | `a59797dc9e8dfaf6d16d5058157d87099e8e245b6c8bb45c6128d834b97ad92e` |
| `build-final.jsonl` | `35586c9d03ad92454412f07943228ac1fa7c183c349764fea07ba7af9f157e37` |
| `later-final.stdout` | `fc272f16a6adbbc4a6a993cbe857beb39118c67dd5adbadb59d3a3864ffb05cb` |
| `primary-final.stdout` | `23224934fd4ea8caab238165aae0f8dd9a28d8ae172f64fdecb5108b7b916b4a` |
| `legacy-final.stdout` | `883f943cc085ffb135eaec91bd46b1b8a10eb438e951467d50a3e9f60ecb50b3` |
