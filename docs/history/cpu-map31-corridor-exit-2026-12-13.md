# Why Search stopped in the Map 31 corridor

This replay follows Search in Seat One against Reactive. It keeps both
prior trajectories as controls. In the first, Search plants at `(7, 7)`
at update 7600 and dies when both bombs detonate at 7780. In the second,
Search makes the same initial North move without planting and dies to
Reactive's bomb at 7798. [Prior corridor comparison](cpu-map31-breach-native-2026-12-13.md)

## The forecast refusal

Search was at `[7680, 6225]` in `(7, 6)` during the final
sampled refusals of the first replay. Its footprint reached 239 units
into `(7, 5)`. Reactive's bomb 73 occupied that tile. The game grants
temporary clearance to every actor whose footprint overlaps a bomb at
placement. Search's forecast accepts existing overlap only under its
certificates for a bomb's owner. Search was the overlapping actor and
Reactive owned the bomb. The forecast rejected the scene before scoring
any movement roots.

Search's bomb 72 also remained on the board at `(7, 7)`. An observed own
bomb closes the separate ordinary recovery path for an unsupported base
forecast. A late change to overlap handling alone still has to contend
with the two bombs and hard walls on either side of `(7, 6)`.

The recorded refusals start at execution 7621, the first Search decision
after Reactive plants. All 54 consecutive decisions through 7780 hit
the occupied-bomb overlap check and return `InvalidObservedHazards` from
the base forecast. Both actors overlap the bomb in the first five
observations. After Reactive leaves, Search's overlap alone still
triggers the refusal.

In the omitted-plant replay, Search stops at `[7680, 6930]` from execution
7606, 12 updates before Reactive plants. The first refusal follows 5,933
model updates and leaves zero completed candidates. Soft blocks at `(6, 7)`,
`(8, 7)`, and `(7, 8)` close off the southern end. When Reactive plants, the base
forecast also refuses five observations in which Reactive overlaps its own
bomb. Search has no bomb in this replay, so the separate recovery path can
still look for a usable move.

## The earlier junction

The shared prefix places Search in row 5 at update 7549. A recovery
from bomb 71 at `(9, 6)` keeps renewing South. At execution 7558,
Search starts within 85 units of the row center and has an open West path.
It accepts South again, enters row 6 at update 7569, and reaches the
southern dead end before turning North. West at 7558 tests the junction
while it is still reachable and the old recovery remains active.

Testing West after all ordinary searches returned `WorkExhausted` before
the first additional model update in both seed labels. The ordinary decision
had consumed the full 65,536-unit budget. The final trial
checks West after validating the existing South continuation and before
optional searches. It keeps bomb 71 as the hazard anchor and uses the
normal per-decision work limit and ordinary movement admission.

## Native result

The model validates West in both movement orders through update 7591,
spending 4,524 work units on 71 model updates. The input queue delivers
West at 7557 for execution 7558. Turn alignment uses the first update,
so the first differing physical step is 7559. At 7575 Search's full
footprint clears column 7 into `(6, 5)`. It stands at `[6690, 5632]`
when the old hazard retires at 7591. Ordinary admission confirms all seven
West commands and the subsequent Stop commands through retirement.

Ordinary Search plants at `(6, 5)` at 7594 and `(5, 5)` at 7612 as it
moves west. The first bomb triggers the second at 7774. Reactive dies
in `(7, 5)` while Search survives in `(2, 5)`. The two seed labels produce
identical physical trajectories.

| Policy | Running updates | Result | Replay fingerprint |
| --- | ---: | --- | --- |
| Recomputing route | 7,600 | Loss | `200bf3fad0e7eb29` |
| Omit plant at 7600 | 7,618 | Loss | `b413e8b2270d1a1b` |
| West at 7558 | 7,594 | Win | `1a3c24a0d1e07dca` |

In the West trial, Search uses 30,204,009 work units across the match,
about 0.5% above the recomputing route control. Its non-exempt stationary
updates drop from 37 to 36. This is a fixed-decision replay of one case.
A policy for new matches still needs to recognize the junction and choose
an earlier turn from observable geometry, threats, and completed moves.

## Reproduction

Apply the [corridor exit delta](fixtures/retained-search-map31-corridor-exit.patch)
after the [omitted-plant stage](cpu-map31-breach-native-2026-12-13.md#reproduction).
Build the server library tests with Rust 1.99.1 and `cpu-experiments`.
Run `selected_map31_corridor_exit --ignored --nocapture --test-threads=2`.
The diagnostic selector reconstructs both control trajectories and their
ordinary admissions. The West selector checks the input prefix, the
admitted turn, the physical clearance and the match outcome for both seed
labels. [Archived experiment contract](../game/cpu-challenger.md)

Both native selectors passed with exact shadow and accepted-input replay.
The patch reconstructs 14 changed or added files and 2,859 unchanged files.
Repository checks passed. Local evidence is under
`target/cpu-map31-corridor-exit/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-map31-corridor-exit-pinned` | `dddd8cfadaeec78219e1f62e0b67ae139dd8769d0a53161d22ddd466649d0eff` |
| `source-proof.json` | `80605c4767b341a85da28bf1d6db4a34fcf08ea6543ab55a574d4534f8860c10` |
| `build-pinned.jsonl` | `bc7a5d52f163b246d65f8bd07f20e9149018cbe7da6f239a24c0960fff88c72b` |
| `pinned.stdout` | `8dcb2b0773509f3e48f9b4c8b18e4b326637205ba9f4d84998e6eca906ed876b` |
| `west.stdout` from the budget-exhausted trial | `9415f68a975037c2a7e92163e28a61c0448967cbb1076cca12fe0ab66b2c71cd` |
