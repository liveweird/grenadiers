# Holding the map 41 escape past the returning plant

The [return audit](cpu-map41-east-bend-return-2026-12-13.md) found that
Search replaces an accepted East escape with a West-to-South plant at
4159. Every branch of that plant predicts a return to the same contact.
This native comparison first skips that one plant while retaining the
ordinary East renewal around observed bomb 38.

## One renewal delays the plant

The decision at 4159 admits East without a bomb. At 4162, the next
ordinary renewal chooses another West-to-South plant in `(12,1)`. It
turns South at 4177, ends the directional plan at 4222, and joins the same
chain at 4228. All six forecast branches again score at `(11776,2752)`.

The new contact produces 21 stationary updates from 4201 through 4221,
compared with 24 from 4195 through 4218 in the original East bend trial.
The full-match total falls from 46 to 43 against 28 in the original
control. The match still times out at 10,800 and remains exact in shadow
and Replay43. The one-decision veto fails the paired progress check.

## Keeping East through the next tile

The second arm only skips the same zero-utility West-to-South replacement
while the accepted bomb 38 East continuation is active in tile `(12,1)`.
It can cover at most seven decisions from 4159 through 4177. The conditions
match at 4159, 4162, 4165 and 4168. Ordinary East renewals carry the actor
into `(13,1)` at 4177. Search starts a new observed recovery South at 4195.
The two originally observed bombs still detonate at 4228. The actor survives
and no new bomb is placed through 4279.

| Native result | Original control | East bend alone | One omission | Hold through tile exit |
| --- | --- | --- | --- | --- |
| Physical fingerprint | `ce3eebcb170a6181` | `91a676a93e3df79f` | `b1fce9d8c1f6ee53` | `6d97ea4bd4308577` |
| First exit from `(11,2)` | 4274 | 4136 | 4136 | 4136 |
| Stationary updates | 28 | 46 | 43 | 18 |
| Match outcome | Timeout draw | Timeout draw | Timeout draw | Timeout draw |

All four replays end at 10,800 updates with ordinary admission and exact
shadow and Replay43. The tile-exit hold clears the original 28-stall
comparison. It still exceeds the limit of six from the earlier plant-first
control. Its third veto follows a decision using all 65,536 work units.
This establishes a fixed-case improvement. Broader suitability requires
checking the cost and performance across other maps.

## Reproduction

Apply the [return repair delta](fixtures/retained-search-map41-return-omit.patch)
after the [native East bend trial](cpu-map41-east-bend-native-2026-12-13.md#reproduction).
It changes or adds five files and preserves 2,867. Build the server library
tests with Rust 1.99.1 and `cpu-experiments`. Run
`selected_map41_return --ignored --nocapture` for both native variants and
the inactive control. Local evidence is under `target/cpu-map41-return-omit/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-return-hold-frozen` | `aecb46c3a4b79aad1ce73158a09464a332357e0d3bf0fa02345e47644fb064ac` |
| `source-proof.json` | `6c8b8fd3ab08d6d0a888f36ea4774f04344e5af9c785a40edc994d35fb7a88ff` |
| `build-final.jsonl` | `19cc4c65a5dcf4acb4a845ac47885b7978c3dbcb127f1a0d0ca423d13e3eb884` |
| `repair-final.stdout` | `b14f2e6cb13318724c9f0fd2ea9fb02312a3a7a20068c94182aee05206f4d471` |
