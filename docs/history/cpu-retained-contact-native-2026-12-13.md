# Native recovery on map 17 after soft-block contact

The [fixed probe](cpu-retained-contact-probe-2026-12-13.md) found a North
continuation after the accepted East command at execution 1843 failed to move
Search. This native experiment applies just that replacement in the same
map 17 Seat One match against Hard70. Both arms use the archived Frontier lane
preference that produced the original stall.

The native prefixes match through the observation at tick 1842. The two
checked movement orders preserve the original branch outcomes. Ordinary
admission accepts the North command and its first two renewals. The bot
recenters from `(6848,1536)` to `(6656,1536)` and reaches the border at
`(6656,1344)`. It stays in tile `(6,1)` through bomb 13's detonation at
1975 and flame retirement at 2005. It survives and first changes tile at
2016, after a subsequent West command and plant.

| Result | Control | North trial |
| --- | --- | --- |
| Fingerprint | `feb05f019e19248b` | `40bd3df51c48d8c7` |
| Round result | Timeout draw | Timeout draw |
| Non-exempt stationary updates | 82 | 94 |
| Shadow and Replay43 | Exact | Exact |

The replacement uses 34,601 of 65,536 work units, including the original
7,954-unit renewal. The native result rejects North as a stall repair.

## What the existing recovery search can complete

A separate read-only capture records the root and bend checks at the same
observation. It preserves the original control trace, inputs, work,
fingerprint and exact replay.

| Root | Observed model result |
| --- | --- |
| North | Both orders complete in the original tile, ending at `(6656,1344)`. |
| East | The first three updates leave the pose unchanged. The bend's first tile is blocked. |
| South | Both orders complete in the original tile, ending at `(6656,1728)`. |
| West | The own-first rollout dies at 1975 in `(4,1)`. The ordinary bend finds no perpendicular floor at its first turn site. |

The existing recovery options yield no certified exit from the current tile at
this decision. Keep the plant-first control. An alternative needs to account
for the blast timing before pursuing a route out of this corridor.

## Reproduction

Both archive deltas start from the
[fixed probe fixture](cpu-retained-contact-probe-2026-12-13.md#verification-and-reproduction).
Build each with Rust 1.99.1 and `cpu-experiments`.

- The [native delta](fixtures/retained-search-retained-contact-native.patch)
  changes or adds eight source files and preserves 2,852. The two passing
  selectors are `selected_retained_contact_native_application` and the inactive
  `selected_retained_contact_recovery_probe`. Local evidence is under
  `target/cpu-retained-contact-native/`.
- The [root evidence delta](fixtures/retained-search-retained-contact-options.patch)
  changes five files and preserves 2,853. The two passing selectors are
  `selected_retained_contact_recovery_probe` and the prior
  `selected_map_17_lateral_candidates`. The latter preserves both archived
  candidate records outside elapsed fields. Local evidence is under
  `target/cpu-retained-contact-options/`.

| Native evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-retained-contact-native-final` | `1cc8c897c1332fff46207ee8aa8cfef588024339cd70dd83095a14006d1b63f2` |
| `native-focused.log` | `981380e50044dcb27a8d8c7ea14a3341cce644d75b37a63a10a916080f1f3c4b` |
| `inactive-focused.log` | `07afa76cc309d308d942ec4537e2baed9d6a5704303e8a8652fb2dce9d1f83c5` |
| `source-proof.json` | `7705293ba72a355b5bcb5401d2903cd8b1250d2a76e5d73455c146b70e60c62c` |

| Root evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-retained-contact-options-final` | `9a8b5e4fbd79ea8a457d2e64180a895175b6f11a86493456422d62c64c7bcff0` |
| `build-final.jsonl` | `94112cc9fc6869a8864f5c050f271f24545bda1e645c048d5e8f5e8a57a5e3d9` |
| `final.stdout` | `10e7020ba0e66deaec2a0f6df655ae410ab24cdc01502c7d9ea288a13baec008` |
| `inactive.stdout` | `052bd136c8aa2f124d99aa62f1ac507e44239ed2c8a83370614fd82068a56534` |
| `source-proof.json` | `b6f1f20c4441e4cc20601aac5d8a66c4ff582f277e10c085493ff7431734e777` |
