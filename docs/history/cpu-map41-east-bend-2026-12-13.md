# The East bend at the map 41 soft block

The [later recovery probe](cpu-later-contact-recovery-2026-12-13.md) reached
map 41 Seat One against Hard70 at execution 4123. Search was pressing South
against the soft block in `(11,3)`, with its center in `(11,2)`. The ordinary
recovery search tried a North-to-West bend toward the bomb in `(10,1)`.
This probe checks the other turn, North into `(11,1)` and then East.

In the recorded control, bombs 38 and 39 detonate together at 4228. Their
row 1 flames reach column 12 and retire at 4258. The open tile `(13,1)` is
beyond the recorded blast. The alternate route must reach a safe tile and
survive through the conservative horizon at update 4279 in both movement
orders.

## Modeled result

The route starts North at 4123 and switches East at 4147. Both movement
orders reach `(11776,2599)` after three updates, still in tile `(11,2)`,
leave that tile at 4136, and finish alive at `(14016,1536)` in tile `(13,1)`
at the end of update 4279.
They preserve the original projected terminal result, demolition and
upgrades. The recovery search selects the bend over the two same-tile moves.

The original renewal spends 5,518 work units and the probe adds 34,030, for
39,548 of 65,536. The read-only probe preserves the exact control fingerprint
`ce3eebcb170a6181`, physical steps, ordinary inputs, controller work, shadow
and Replay43. The forecasts cover already observed bombs and rival movement.
The full native trial includes the rival's subsequent bomb decisions.

## Reproduction

Apply the [East bend delta](fixtures/retained-search-map41-east-bend.patch)
after the [later contact stage](cpu-later-contact-recovery-2026-12-13.md#reproduction).
It changes or adds seven files and preserves 2,863. Build the server library
tests with Rust 1.99.1 and `cpu-experiments`. Run
`selected_map41_north_east_bend_probe --ignored --nocapture`. The later-contact,
primary and earlier retained-contact probe selectors also pass. Local evidence
is under `target/cpu-map41-east-bend/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-east-bend-frozen` | `c7e2e1bfc6392fff884f339ee8bdc906e2574065d887ec095788b67b92e862ad` |
| `source-proof.json` | `532e91e93c842d08cea8b3dc572fa44527ff9bd3c3ce5cd57cfafe4cada9d190` |
| `build-pinned.jsonl` | `19e684d7fb935ca023cd1c893f436d6031077f038b8479f647973d5b7e58e011` |
| `bend-final.stdout` | `9ee4d982d2253682b821a52339b1f4f81db544c80032ddb26da9d8befe040930` |
