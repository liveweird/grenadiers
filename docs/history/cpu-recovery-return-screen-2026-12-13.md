# Screening a guard against returning to a soft block

The [fixed map 41 trial](cpu-map41-return-omit-2026-12-13.md) preserved an
accepted East escape through four returning plant proposals. This screen
tests a guard based on the visible contact and the already completed
forecasts. It uses no map, execution update, or direction from the fixed
trial as a selection rule.

The compared arms run the same archived controller and opponent from the
same starting state. The guard may keep a validated escape when the new
plant predicts a return to the recorded contact and offers no projected
win, demolition or upgrade. Compare match outcome, real movement, stationary
updates and the work charged by the controller.

## Native screen

| Replay against Hard70 | Guard off stalls | Guard on stalls | Guard work units |
| --- | ---: | ---: | ---: |
| Map 41 Seat One, East bend | 46 | 40 | 23 |
| Map 41 Seat One, Frontier | 28 | 28 | 0 |
| Map 41 Seat One, plant-first | 5 | 5 | 0 |
| Map 17 Seat One, timed West | 99 | 99 | 0 |
| Map 17 Seat Two, Frontier | 106 | 106 | 0 |
| Map 17 Seat One, later repair | 69 | 69 | 54 |

All arms use ordinary input admission and preserve the 10,800-update
timeout draw, exact shadow and Replay43. The four zero-work rows preserve
the physical traces, inputs and controller work. The separate Map 17
repaired comparison also preserves the physical trace. At 2719 the guard
observes a valuable plant and lets it take over the recovery. The North
input, plant, East turn at 2737 and first exit at 2727 are unchanged.

## Why the Map 41 guard falls short

The guard keeps East at 4159 and 4162. At 4165 the same six-branch return
proof qualifies, but ordinary search has used all 65,536 units. The guard
leaves the selected plant in place because it cannot charge the final
qualification unit. This moves the South stall to 4207–4224 at the old
contact position. The trial still exceeds the original 28-stall control and
the earlier plant-first limit of six. Its fingerprint is `0079e24bb931bc23`,
with unchanged physical steps through 4158.

The 23 units are one 21-block scan and two successful qualification
charges. The 116,847 additional controller units over the match include
ordinary planning along the changed trajectory. Keep the existing policy
for broader comparisons.

## Reproduction

Build the server library tests with Rust 1.99.1 and `cpu-experiments` after
applying the fixture stages for the chosen replay.

- Start from the [map 41 hold archive](cpu-map41-return-omit-2026-12-13.md#reproduction).
  Apply the [shared guard delta](fixtures/retained-search-general-return-core.patch)
  and the [five-case screen delta](fixtures/retained-search-general-return-screen.patch).
  Run `selected_general_recovery_return_guard_screen --ignored --nocapture`.
  Local evidence is under `target/cpu-general-return-screen/`.
- Start from the [repaired map 17 archive](cpu-timed-west-contact-native-2026-12-13.md#reproduction).
  Apply the same shared guard delta and the
  [handoff screen delta](fixtures/retained-search-general-return-map17.patch).
  Run `selected_general_return_guard_preserves_map17_handoff --ignored --nocapture`.
  Local evidence is under `target/cpu-general-return-map17/`.

| Replay | Evidence | SHA-256 |
| --- | --- | --- |
| Five cases | `grenadiers-server-general-return-frozen` | `26bb70ca974dbb706cafe43bd7720da03df5158e62d346a524c5095682ba4e48` |
| Five cases | `source-proof.json` | `09ddef91d8781e4ca08395fb2ba03dc0f0e6791e8d02fd545247697d5fbbce29` |
| Five cases | `build-pinned.jsonl` | `b3e8c7f4521a61de253d86de3658b93058e9d3a090098bc188770762e3294a7b` |
| Five cases | `screen-final.stdout` | `3d04c654289369f1c1e8e19f089b5b9e6eeebd3592f930179f7013134c642e9d` |
| Handoff | `grenadiers-server-return-map17-pinned` | `3135efd609f06b2c965ada7d2df748f8b0a28cc8f712a26d9a5ff7ab3da70867` |
| Handoff | `source-proof.json` | `a7b96708d85c0399ba256d61fe83f48f99cc757765051e69c22c9d351a4c4b0e` |
| Handoff | `build-pinned.jsonl` | `7f29d86f89a7a5db401a78a9358d5ad599809f5d078ec747e5dc9f297a48fcdc` |
| Handoff | `map17-pinned.stdout` | `c642b56945edb75a324d1aa48653176553d36dd0b76b21eb801f7a707082ff1c` |
