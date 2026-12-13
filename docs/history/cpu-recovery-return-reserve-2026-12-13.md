# Reserving work to check a returning bomb plan

The [general guard screen](cpu-recovery-return-screen-2026-12-13.md) ran
out of work at the third map 41 replacement. The selected plant went
ahead, and that replay finished with 40 stationary updates against 28 in
the original control. This follow-up holds one work unit back before the
optional plant search when the recorded escape is still accepted and both
movement orders show progress.

The optional search starts with the same spent work and a limit one unit
lower for those decisions. Its actual work is added back to the original
budget. The guard charges the unit if it keeps the escape. Other decisions
use the ordinary allowance.

## Native replay results

Each pair uses ordinary input admission and preserves the 10,800-update
timeout draw, exact shadow and Replay43. Stationary updates exclude the
same legitimate waits in both arms. The control column has the guard off.

| Replay against Hard70 | Control stalls | Reserve trial stalls | Direct guard work |
| --- | ---: | ---: | ---: |
| Map 41 Seat One, East bend | 46 | 18 | 25 |
| Map 41 Seat One, Frontier | 28 | 28 | 0 |
| Map 41 Seat One, plant-first | 5 | 5 | 0 |
| Map 17 Seat One, timed West | 99 | 99 | 0 |
| Map 17 Seat Two, Frontier | 106 | 106 | 0 |
| Map 17 Seat One, later repair | 69 | 69 | 54 |

The four zero-work rows keep identical inputs, physical traces and
controller work, with no reservations. The East bend still exits the
contact tile at 4136, then enters `(13, 1)` at 4177. It matches the
[fixed lane hold](cpu-map41-return-omit-2026-12-13.md) at 18 stalls, with
physical fingerprint `6d97ea4bd4308577`. The original Frontier control
exits 138 updates later and stalls 28 times. The East bend trial still
exceeds the stricter plant-first limit of six.

### Map 41 work limit

The guard keeps East at 4159, 4162, 4165 and 4168. The latter two decisions
finish at exactly 65,536 units after charging for the keep. There are four
successful keeps among 18 reservations, and the other 14 finish below the
reduced search limit. The direct work is one 21-block scan and four
single-unit qualifications. Total controller work falls by 4,985,269 units
over the changed match trajectory. The physical steps agree through 4158.

### Map 17 plant handoff

In the repaired replay, the optional search reaches 65,535 and the guard
releases the reserved unit at 2719 because the plant projects a gain. The
same North plant executes at 2719, exits the tile at 2727 and turns East at
2737. The physical trace and admitted inputs are identical, with fingerprint
`de242dfca7d94087`. The guard still charges 54 units for discovery. The
ordinary search spends one fewer unit on the final, unfinished South
candidate, leaving a net difference of 53 controller work units.

## Reproduction

Start from the appropriate archive in the [general guard screen](cpu-recovery-return-screen-2026-12-13.md#reproduction).
Apply the [shared reserve delta](fixtures/retained-search-return-reserve-core.patch)
and the matching replay delta. Build the server library tests with Rust
1.99.1 and `cpu-experiments`.

- Apply the [five-case delta](fixtures/retained-search-return-reserve-screen.patch).
  Run `selected_general_recovery_return_guard_screen --ignored --nocapture`.
  Local evidence is under `target/cpu-return-reserve-screen/`.
- Apply the [handoff delta](fixtures/retained-search-return-reserve-map17.patch).
  Run `selected_recovery_return_reserve_preserves_map17_handoff --ignored --nocapture`.
  Local evidence is under `target/cpu-return-reserve-map17/`.

| Replay | Evidence | SHA-256 |
| --- | --- | --- |
| Five cases | `grenadiers-server-return-reserve-screen-pinned` | `c2c745847a5caf1702c58a5a857dd9a3dc25fa300400907895b6e93b6362b6dc` |
| Five cases | `source-proof.json` | `0fd9b202e1337d0698171c1a3c6eefcf8771474af8c773a14d10b22892cf64ac` |
| Five cases | `build-final.jsonl` | `0c450674a212a3e744f02caf42bf469cc35a095ddfb3527e9b485e38892ba8a8` |
| Five cases | `screen-final.stdout` | `84353ef7fca5a1ae2116e5ff027a3bba8a9814fe582637736c32c6713a6d4387` |
| Handoff | `grenadiers-server-return-reserve-map17-pinned` | `87da72f92f1dda84676a35b30d7dddca03753d0928a0a82542c32c2ba0cafffc` |
| Handoff | `source-proof.json` | `66cd265997e2ba2d4ee9a033f997b7580c3946d55c105ff0e65559ceb4b22bf0` |
| Handoff | `build-pinned.jsonl` | `000dc4c8928e2c5664429d425b7457637ddadd89f225e31e63e12ea87cd7f636` |
| Handoff | `map17-reserve-pinned.stdout` | `7225902cb92de71fb4bd528f04468fe669c04ee54460df0ef7818fecf56d6080` |
