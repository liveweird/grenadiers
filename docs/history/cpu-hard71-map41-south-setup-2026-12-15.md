# Hard71 South escape before Map 41 congestion

This native Map 41 Bomb Retreat trial uses released Hard71, root seed
113, the default hazards and Replay44. It substitutes one ordinary
movement lease at a genuine stopped worker decision for Seat Two.
Each decision shares the existing work cap and keeps the normal blast,
spike, player collision and mob-contact checks. The real owner handles
admission, renewal and the subsequent Stop.

| Planning update | South pulse | Verified result |
| ---: | --- | --- |
| 795 | 12 updates certified and admitted | Reaches row 7 at `(9728, 7527)` and replans at 810. |
| 831 | 3 updates certified and admitted | Exact ordinary operation stream. Holds 4–12 fail stopped mob contact at `(9728, 7040)`. |
| 837 | All holds from 1–12 refused | Exact ordinary operation stream. The projected pose stays at `(9728, 7040)`. |

At 837, the visible Seat Four position `(9168, 7680)` leaves only 560
units of horizontal clearance and exactly 640 vertically. The stationary
player collision projection clips South at the start. Holds of eight
updates or more hit the mob envelope at update 851 while still at that
pose. Shorter holds fail the stopped suffix. At 831 the actor can still
advance 127 units before reaching the same endpoint. The three-update
hold is already present in the released control.

At 795, Seat Four is still farther down the corridor at `(9728, 8854)`.
The certified pulse spends 15,754 units for the complete worker decision
and moves 614 units South. The owner accepts South at 795 and Stop at 807.
The fresh worker at 810 returns ordinary Stop. Seat Three wins both arms.
The earlier move changes the round length from 696 to 816 running updates
and total planning work from 5,347,713 to 5,897,476 units. This single
timing change does not establish a competitive gain.

## Continuing East through the junction

After the certified South setup, the worker certifies an East hold at
810 and the owner accepts it. This reaches `(10189, 7680)` at the Stop
at 822. Ordinary planning then reverses West at 825. A third arm certifies
another full East hold at 825, carries out the Stop at 837 and reaches
`(10803, 7680)` in the adjacent column. The paired runs have identical
operation streams through the prefix before the accepted East action
at 810 or 825, including the preceding operations at that tick.

| Trial | Seat Two eliminated | Running updates | Total work | Winner |
| --- | ---: | ---: | ---: | --- |
| Earlier South only | 870 | 816 | 5,897,476 | Seat Three |
| Earlier South and one East | 876 | 823 | 6,069,399 | Seat Three |
| Earlier South and two East holds | 956 | 896 | 6,489,664 | Seat Three |

Continuing East delays Seat Two's elimination by 80 updates over the
single East hold. This supports a controlled comparison of sustained
certified progress against the immediate reversal. The experiment uses
explicit worker bases in one replay. A general rule still needs a public
geometry trigger and comparisons on other maps.

## Reproduction

Apply the [South setup fixture](fixtures/cpu-hard71-map41-south-setup.patch)
after the [Map 67 East setup fixture](cpu-hard71-map67-east-setup-2026-12-15.md#reproduction).
Build the server release library tests with Rust 1.100.1, the lockfile and
`cpu-experiments`. Run `map67_east_setup_tests::selected_hard71_ --ignored --nocapture`.
Both native tests pass. Each arm retains its exact shadow and Replay44,
and the parsed Map 67 trace matches the previous capture. The Map 41
late trials preserve all native operations and final reports.

The `target/cpu-hard71-map41-south-refusal/native-map41-early-and-refusal.log`
SHA-256 is `a6690ace60b6191856b28df12a40c3feda6fa5c47d8bf0a524d39b28e69ada84`.

Apply the [East continuation fixture](fixtures/cpu-hard71-map41-east-continuation.patch)
after the South setup fixture and run the same selector. All four tests
pass. The three staged rounds preserve exact shadow and Replay44. The
`target/cpu-hard71-map41-east-continuation/native-map41-east-continuation-final.log`
SHA-256 is `2c39096e372dc2fa82025712e9827cc8de8a39808359bd81f048fa8733eb6c7b`.
