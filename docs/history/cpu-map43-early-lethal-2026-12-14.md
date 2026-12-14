# Stopping a plant after a lethal movement forecast

After the [cached turn guard](cpu-map43-rival-turn-guard-2026-12-14.md)
vetoed four unsafe plants, Search in Map 43 Seat Two still died to its
next bomb. The rival could reverse from West to East and turn into
Search's North escape lane. These trials test that reversal using the
visible junction and measure how much proof the decision can afford.

## The reversal and available work

The reversal is considered only when the rival is moving perpendicular
to the escape lane and is within one tile of the junction center.
The existing turn timing and movement forecast establish whether
the rival can approach and turn from its observed position and speed.
At update 4096 the model reproduces an unsafe own-first movement order.
Checking both orders exhausts the half-budget allowance after 6,204
work units, so the ordinary plant proceeds.

When Search already has a validated foreign-bomb renewal, the next
arm uses the remaining decision work, capped at 12,288 units, for the
two-order proof. The accepted renewal provides a movement fallback if
the plant is vetoed. Search vetoes the plants at 4096 and 4099. At 4102,
the first order again proves death and the second exhausts its allowance
nine updates before reaching the detonation. The original plant remains
admissible and kills Search at 4282.

## An earlier veto

The final arm stops the extra proof after an explicit own death in
the first modeled movement order, provided Search already has that
validated fallback. This treats one legal movement order as a lethal
counterexample. The skipped order spends no work and confers no safety
evidence. The regular plant evaluator still completes its ordinary
branches before the turn guard runs.

At 4102 this check uses 5,538 work units and keeps Search's South
renewal. Another plant at 4105 remains admissible when the extra check
is inconclusive. Search survives and the match draws. Both seed labels
reproduce the same ending and the two protected matches retain their
prior native wins.

| Policy | Vetoed plants | Terminal update | Result | Replay fingerprint |
| --- | ---: | ---: | --- | --- |
| Cached turn check | 4 | 4276 | Loss | `0e92af3ed1f7fda9` |
| Include the reversal, keep the half reserve | 4 | 4276 | Loss | `0e92af3ed1f7fda9` |
| Include the reversal with validated fallback | 6 | 4282 | Loss | `9ba1f363b36df60d` |
| Veto on first proved death with validated fallback | 7 | 10980 | Draw | `d63e4dbb0e3b3477` |

## Reproduction

After the [cached turn guard](cpu-map43-rival-turn-guard-2026-12-14.md#reproduction),
apply the [reversal fixture](fixtures/retained-search-map43-rival-turn-reverse.patch),
the [fallback allowance fixture](fixtures/retained-search-map43-rival-turn-fallback.patch),
and the [early veto fixture](fixtures/retained-search-map43-rival-turn-early-lethal.patch),
in that order. Build the core and server library tests with Rust 1.99.1
and `cpu-experiments`. Run
`rival_turn_plant_guard_native --ignored --nocapture --test-threads=5`
for the exact controls and the early-veto arm.

All five native selectors and 203 core CPU experiment tests passed.
The native comparisons had exact replay and zero rejected inputs.
The three fixtures change or add five, five and four files. Evidence
lives under `target/cpu-rival-turn-reverse/`,
`target/cpu-rival-turn-fallback/` and `target/cpu-rival-turn-early-lethal/`.

| Local evidence | SHA-256 |
| --- | --- |
| Reverse source proof | `4d484d1f5f71a0feb4f0cf275dcd04668604e1c8d2f8a7ae280f05f03edba1f6` |
| Fallback source proof | `27b016ea971df7afda3b5df6f292431f55020e45eaf68d8cbf9eb2873ceb6a2e` |
| Fallback native output | `5cab42a6f7eea831b732908802fae1cbc7a5fe47a7e62c119fac1097e84b3810` |
| Early veto source proof | `5e9990804da7965364014d58d5fb5a2223eb70e24d10afa5c06eabdb566f78c3` |
| Early veto server binary | `33ee7d61626794dba324bf293693805b72274e3b614864d5aa2f31ed789cb4c2` |
| Early veto build | `a270c480a9094f386ebba47f341da47233fbf6078c9e44484a9475a874dd3c39` |
| Early veto native output | `1987feddfe4cd25412ae9eaa64e293080e709ef2b2ce4ad37da68a709ad1d9ac` |
| Early veto core tests | `8b285ebf9660e0a2597e66546f243eb60f109240b3adb51fcab5a0c09be3cfa8` |
