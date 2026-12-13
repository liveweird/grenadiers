# Return to the soft block after the map 41 East bend

The [native East bend trial](cpu-map41-east-bend-native-2026-12-13.md)
leaves tile `(11,2)` at update 4136, then adds a 24-update South stall at
the original position. This audit follows ordinary decisions from the East
turn at 4147 to the new contact and through the end of the stall at 4218.

The trial places bomb 40 in `(12,1)` at 4159. It detonates in the chain with
bombs 38 and 39 at 4228, well ahead of its nominal detonation at 4339.

## The plant replaces the earlier recovery

At 4156, the bot renews East under the escape anchored to observed bomb 38.
At 4159, Search accepts that renewal and then replaces it with a new plant.
The new plan moves West, turns South at 4171 and ends directional movement
at 4219. Ordinary history binds the plan to bomb 40 by the 4162 execution.

The new route reaches the old contact at `(11776,2752)` at 4194. The
actor's southern footprint reaches the edge of soft block `(11,3)`. The
tile remains a soft block without a bomb or rival, and there are no active
flames during the stall. Accepted renewals retain South through 4218 with
no fresh roots evaluated at the sampled cadences. The scheduled Stop tail
takes over at 4219.

## The forecasts already predict the return

The West-to-South plant is the only completed candidate at 4159. All six
branches finish at `(11776,2752)` with zero demolition and upgrades. The
East-to-South plant reaches `(13824,2981)` in both Continue branches, but
the Counter own-first branch rejects it on modeled damage at update 4339.
The full decision uses 61,710 of 65,536 work units.

The original East renewal had already passed its observed-hazard check.
That makes keeping it at 4159 a bounded native comparison. This audit
preserves the original plant, ordinary inputs, exact shadow and Replay43.

## Reproduction

Apply the [return audit delta](fixtures/retained-search-map41-east-bend-return.patch)
after the [native East bend trial](cpu-map41-east-bend-native-2026-12-13.md#reproduction).
It changes or adds three files and preserves 2,868. Build the server library
tests with Rust 1.99.1 and `cpu-experiments`. Run
`selected_map41_east_bend_return_audit --ignored --nocapture`. The original
native application and inactive tests also pass with these observers. Local
evidence is under `target/cpu-map41-east-bend-return/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-return-audit-frozen` | `56c5f444c416c010961365a0137d170a36c5234a63c34182782fb033db3397b6` |
| `source-proof.json` | `5ba652e4c71c88ec113264f4a2572b1fabb34646a9cd4a7e548ed28b5a5ea1f2` |
| `build-final.jsonl` | `99147a9a257348501257216d6547db3854c13fb56bcf82f4a2f33079bf7d384a` |
| `return-final.stdout` | `2728392a88a36e3b6f24c3b2bd5c3678ae31c9141a5e550cf9de4e7489f2d37e` |
