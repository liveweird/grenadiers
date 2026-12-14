# Rechecking the South–East turn in the real Map 29 match

The [combat-turn probe](cpu-map29-combat-turn-2026-12-14.md)
found a safe modeled exit from `(7, 6)`. This trial evaluates
the South–East route at execution 9349 and rechecks the remaining
route using fresh observations, ordinary model branches and the
remaining decision budget. Each accepted command still holds
for three updates.

The first checked decision keeps the ordinary South input.
At 9352 Search continues South where the control reverses North.
It clears the original tile with its full footprint at 9358 and
starts the East turn at 9361. All eight checked commands use at
most 43,198 total work in one decision. Across those decisions,
rechecking the route adds 57,340 work units and retains the
ordinary model's terminal score and win count. The planned turn
trades immediate movement toward Hard70 for room to leave the lane.

At 9373 the ordinary controller requests a Stop and the route
hook does not run. The trial hands control back at 9376 when it
detects the gap. Ordinary East moves finish crossing into
`(8, 7)` at 9381. That last tile entry is a downstream effect of
the eight checked commands and the subsequent ordinary choices.
Search later plants from `(8, 7)` at update 9406 while Hard70 is
at `(7, 6)`. Hard70 is in `(8, 5)` when the bomb detonates.

| Arm | Running updates | Result | Stationary updates | Controller work | Fingerprint |
| --- | ---: | --- | ---: | ---: | --- |
| Qualified route | 10,800 | Draw | 134 | 79,818,431 | `ded37781d2b5582f` |
| Rechecked South–East | 10,800 | Draw | 134 | 86,920,950 | `4598dfb3041b234b` |

Both seed labels reproduce these results. The route makes
observable progress out of the corridor. The outcome and whole
match non-exempt stationary count stay the same. Keep the
development control. A follow-up can test offensive decisions
after Search clears the lane.

## Reproduction

Apply the [rechecked-route fixture](fixtures/retained-search-map29-combat-route.patch)
after the [combat-turn fixture](cpu-map29-combat-turn-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_map29_combat_route_native --ignored --nocapture`.
The selector pins both seed pairs, previously admitted inputs,
the turn work, full-footprint exit and normal queue/replay checks.
It also pins the ordinary Stop and the trial's cadence-gap exit.
All 215 core CPU experiment tests pass. The fixture changes or
adds eight files and preserves 2,898. Local evidence is under
`target/cpu-map29-combat-route/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-core-map29-combat-route-final` | `466d1b79128c0d363484768402569dcdaa29aa9f48d99fc8674315c2fa726544` |
| `grenadiers-server-map29-combat-route-final` | `521b220f7f9ea05d65c0c57bad87ad7d1619c31c1820abab266264c35dae3b1f` |
| `source-proof.json` | `47d4f81e76388e30683cc6e82e084e0d74e452dc066bceb920efb361331ceef1` |
| `build-final.jsonl` | `a3420af3e5d711080979c7060a563783587a511a47fe034030488ddd231b3f17` |
| `final.stdout` | `82482401c0b33babf2c2f09f39f26d748f9c9db2e4f0caae0bd4d5f852b75778` |
| `core-final.stdout` | `08f042e30c6246f18b429b858938533cedd9182aae2e5b643f7627ee5a6df025` |
