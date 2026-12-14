# Hard70 earlier corridor escape

Two current-default four-seat controls retain exact native input replay.
Their worker traces link the planned actions to accepted movement and
post-step position. The terrain projection records the hard walls, visible
soft blocks and lairs present when capture begins.

## Map 41

Seat Two holds `(9684, 3584)` along row 3 from at least update 837.
Its last two Stop plans use bases 855 and 858. The worker at 861 plans
North for 12 updates and the owner accepts it at 861. The actor turns at
862 and can move only north or south once it leaves the row 3 turn band.
A soft block at `(9,1)` and hard walls either side of `(9,2)` close the
northern branch. Row 3 is open east through column 13. The ordinary bot
dies to mob contact at 898.

The controlled trial asks the normal worker to certify East at stopped
bases in a fixed interval. It uses ordinary hazard, spike-pit and contact
proofs and sends successful plans through the real owner. The trial
requires positive movement for each selected pulse.

| Trial | Certified bases | Seat Two eliminated | Round winner |
| --- | --- | ---: | --- |
| Ordinary | | 898 | Three |
| Early East, 12 updates | 837, 852 | 1257 | One |
| Early East, 3 updates | 837, 843, 849, 855 | 1257 | One |
| Later East, 12 updates | None | 898 | Three |
| Later East, 3 updates | 849, 855 | 876 | Three |

Both early arms cross into column 10, remain there through the original
contact update, and return to normal movement at 900. With the full holds,
the actor is 1,184 units east of the pursuit column at 898. This is a
successful escape from that pursuit, followed by a later elimination.
The original CPU winner also changes, so the trial does not establish a
competitive gain. Queue work increases from 4.21 million units in the
control to 7.99 million in the early full-hold round. The later short
arm demonstrates that an admitted step chosen too late can make the
outcome worse.

## Map 67

Seat Two is already north of the branch entrance at 960. It takes ten
one-update South pulses while two mobs advance, then reverses North at
993. Soft blocks at `(10,3)` and `(13,3)` leave
only a short lateral pocket along that row. Finding a viable alternate
route requires tracing the approach before 960.

## Reproduction

Build two separate source trees with Rust 1.100.1, release library tests
and the `cpu-experiments` feature. Apply the [control trace fixture](fixtures/cpu-current-mob-pre-turn-control.patch)
after the [worker audit ancestry](cpu-current-mob-stop-basis-2026-12-14.md#reproduction)
and run `selected_current_mob_pre_turn_routes --ignored --nocapture`.
Apply the [early East fixture](fixtures/cpu-current-mob-early-pulse.patch)
after the [lateral trial ancestry](cpu-current-mob-escape-trials-2026-12-14.md#reproduction)
and run `selected_current_mob_early_east --ignored --nocapture`.
Both tests pass. The control fixture changes five files and the East
fixture changes one. Both reproduce their exact checked source trees.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-current-mob-pre-turn-control/source-proof.json` | `c6bf83355de573d8c98b8ee2411e1c33e2c3e8b9629218337a038480c8e5d450` |
| `cpu-current-mob-pre-turn-control/native-control.log` | `89a66510ae7e7324ea601c675ceb285c49f3c54dec2d865c5fe170a4b2604315` |
| `cpu-current-mob-early-pulse/source-proof.json` | `8169d30ac62dc0d1a5ac78caeb666207dbb3e41f8ceeda99b4b1a96a20105be3` |
| `cpu-current-mob-early-pulse/native-early.log` | `ecd6e56b5868fed806b6970ab28f0487620ff8c8e35e023f95633cd4d9f14846` |
