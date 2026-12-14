# Preserving movement reconstruction across history eviction

The [Map 29 West trial](cpu-map29-aligned-west-native-2026-12-14.md)
falls back to Stop at 9427 when its 32-record history evicts
the first admission after the last confirmed Stop. The opt-in
checkpoint advances the exact fractional movement remainder from
confirmed observations and accepted inputs. The record limit
stays at 32. Recovery requires the current observation, matching
actor and speed, a supported movement profile and a valid input
lease. History scans and movement updates use the existing
work allowances.

At observation 9426 the checkpoint reconstructs a residual of
12. Ordinary Search then admits South at 9427. Both seed labels
reach the timeout draw `480b5363a9683d19`, compared with the
control draw `c40b3c4ebe52be1f`. Both arms count 134 non-exempt
stationary updates. Each trial uses the recovered residual at
232 decisions after the cutoff.

| Policy | Wins | Draws | Losses | Points out of 96 | Non-exempt stationary rate |
| --- | ---: | ---: | ---: | ---: | ---: |
| Plant-first control | 22 | 74 | 0 | 59 | 0.932% |
| Plant-first with checkpoint | 20 | 72 | 4 | 56 | 1.045% |
| Authentic Hard70 | 30 | 56 | 10 | 58 | 0.087% |

The broad arm recovers 50,088 truncated decisions and changes
84 physical trajectories. Ten paired cases improve and 12
regress. Controller work rises from 6.045 to 6.349 billion units.
Keep the plant-first comparison and trace the new Map 11 and
Map 29 losses against Reactive before narrowing admission.

## Reproduction

Apply the [checkpoint fixture](fixtures/retained-search-residual-checkpoint.patch)
after the [Map 29 native West fixture](cpu-map29-aligned-west-native-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_map29_residual_checkpoint_native_trial --ignored --nocapture`
and `selected_residual_checkpoint_development --ignored --nocapture --test-threads=8`.
All four exact native replays, eight development shards and 237
core CPU experiment tests pass. The fixture changes or adds nine
files and preserves 2,918. Local evidence is under
`target/cpu-residual-checkpoint/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-core-residual-checkpoint-pinned` | `fd0223d6c57a013784474f06b9b704065b572dc83b1de7333c79bacb81e386b2` |
| `grenadiers-server-residual-checkpoint-pinned` | `702239f83f5db7bf12d09a492b09d5cb699a9e32924b5c371a7769638ef489f3` |
| `source-proof.json` | `73b1456de9818d2a7608483f19fd45a4c88386c64b35411ebf8d8c6a66298fc4` |
| `build-pinned.jsonl` | `8cd9cfed5e506f20fe54df8c41794b35ff8c658da16ec67161150de2e4b2b781` |
| `core-pinned.log` | `267071152dbaef7e1c696a816bc43192b000e16219cdcbe6bc0a66a1429e595a` |
| `native-pinned.log` | `3cee06fefbc120a01f36f78cb4d565eeb16b4ca14a280e2671655a89acad1c69` |
| `development-pinned.log` | `e68334c79776d962107eb80b0c32e779ae9a2a4801fabb2ecb9cea86f27360bc` |
| `development-summary-pinned.json` | `7c420a68c56d08ede1ec5f230b4a12b4bece603c096e4a6b782b7f847b0b405d` |
