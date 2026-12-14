# Prioritizing later fuses when escape time is short

The [Map 23 loss trace](cpu-map23-future-fuse-loss-2026-12-14.md)
showed that the ordinary policy had 57 updates after the
retained escape retired to leave its first incoming blast.
The [Map 37 recovery](cpu-map37-future-fuse-native-2026-12-14.md)
had 12 updates. The narrow guard compares that slack against
three updates of decision cadence plus the nominal time to
clear the aligned blast strip with the full actor footprint.
The full forecast still decides whether the current escape
or a replacement completes.

| Policy | Wins | Draws | Losses | Points out of 96 | Non-exempt stationary rate |
| --- | ---: | ---: | ---: | ---: | ---: |
| Broad later-fuse guard | 20 | 74 | 2 | 57 | 1.236% |
| Urgency guard | 20 | 76 | 0 | 58 | 1.210% |
| Plant-first control | 22 | 74 | 0 | 59 | 0.932% |
| Authentic Hard70 | 30 | 56 | 10 | 58 | 0.087% |

The narrow guard restores both Map 23 control draws with
fingerprint `b08a4322c751cf59` and reproduces both Map 37
recoveries with fingerprint `9c9da97689a0c0e2`. No other
match outcome changes against either the broad guard or its
frontier control. The paired score difference against Hard70
is zero with a map-clustered 95% interval of ±5.27 points.

The guard filters 664 candidate bomb sightings, runs 18
extended proofs and makes eight replacements. Its charged
guard work falls from 1,927,992 to 1,062,450 units and the
full 96-case controller work rises from 6.018 to 6.044
billion units across the changed matches. Both guard arms
report zero budget exhaustions. Compare the narrow guard
with plant-first on the same fixtures.

## Reproduction

Apply the [urgency fixture](fixtures/retained-search-future-fuse-urgency.patch)
after the [broad guard fixture](cpu-future-fuse-guard-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_future_fuse_urgency_development --ignored --nocapture --test-threads=8`.
All eight native shards, 217 core CPU experiment tests and
the broad Map 23 regression pass. The fixture changes four
files and preserves 2,920. Local evidence is under
`target/cpu-future-fuse-urgency/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-core-future-fuse-urgency-verified` | `a0d7dc7a502380ddac0317ed0c02bc3fa44f6cada8cc2f05c720fedc6b161e78` |
| `grenadiers-server-future-fuse-urgency-verified` | `dab75e06a8c10f0cefbfaa160a72b7e94b8754cb8957913b097d680faf5c5f3c` |
| `source-proof.json` | `77c11fc77c22d47a308615a694bb0d83b265e3d5e357112930bfd6fb5538ffbc` |
| `build-verified.jsonl` | `7259777f591436df9b18515d406b00e46f35399e0c408555b7aeb4cbd2f5cb51` |
| `development-verified.log` | `6ff96ba48dfa112d789c5124a6f111ee3a3a81a1c1fc199a1eabc7d28a6d1b01` |
| `development-summary.json` | `699f6c8a8b47bf4df0022ec8fb0d402d021ce013343941398d8514e2c803bbe2` |
| `core-verified.log` | `9905811ff9b6435e3e66792862dc963429683795bed7e5ae2d7b22c1a955c059` |
| `broad-map23-verified.log` | `eb2de81fe975d4d556e37eaa9011e8b0013d256b8209818b3343ae79225f8471` |
