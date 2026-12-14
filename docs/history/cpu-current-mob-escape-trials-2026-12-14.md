# Hard70 short escape trials with pursuing mobs

Two current-default four-seat cases replay the certified movement from the
[escape window probe](cpu-current-mob-window-probe-2026-12-14.md) through
ordinary worker publication, owner admission and native simulation. Neither
trial prevented Seat Two's elimination. Both fixtures are experimental and
the shipped Hard70 policy remains unchanged.

## Map 41 before the teleporter reveal

At update 882, the candidate replaces an unleased Stop with three North
updates. The existing pulse, spike, rival and mob-contact checks certify
first execution during `[883, 886)` with stopped safety through update 898.
The actor moves 153 position units and is still alive at public worker bases
900 and 903. The same mob eliminates it at 904 instead of 898. Seat Three
wins both rounds, which take 2,380 updates in the control and 2,044 in the
candidate. A shorter admission window can restore motion, but this motion
leaves the actor in the same column without an escape.

## Map 67 lateral steps

East and West each admit three updates at basis 1092 with the ordinary
window. The native actor moves 114 position units horizontally in either
direction. Repeated attempts through basis 1107 certify no further step.
Both directions lead to mob contact at 1116, three updates earlier than
the control. Earlier 12-update East and West attempts at 1074, 1077 and
1092 give no certified positional progress and reproduce the control.
Seat Three wins all seven rounds at 2,161 updates.

Inspect the approach, terrain and alternate exits before either bot
commits to a corridor. Evaluate success against terminal mob contact as
well as accepted movement.

## Reproduction

Build two separate source trees using the [worker audit ancestry](cpu-current-mob-stop-basis-2026-12-14.md#reproduction).
Apply the [reveal-window fixture](fixtures/cpu-current-reveal-window.patch)
to one and the [lateral fixture](fixtures/cpu-current-mob-lateral-witness.patch)
to the other. The fixtures reconstruct exactly and each changed source file
is within 400 lines. Use Rust 1.100.1, release library tests and the
`cpu-experiments` feature. Run `selected_current_reveal_window_map41` and
`selected_current_mob_lateral_witness` respectively with `--ignored --nocapture`.
Both pass with exact native replay. The reveal-window tree also passes its
four focused core tests and 171 experimental core tests.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-current-reveal-window/source-proof.json` | `a319622b0f91f5d06c7b412acc4c534f53f95aaf4864256dfc69d9fbf265573c` |
| `cpu-current-reveal-window/native-final.log` | `88455ebe41d5de9e7ceaf77388a822f2d824c35805583b4a49522a61136aa9b6` |
| `cpu-current-mob-lateral-witness/source-proof.json` | `5c60b439ec5adaced6ae6401c0cc4f5e464ae2efde0ef53b51ab9b8e9fd6643c` |
| `cpu-current-mob-lateral-witness/native-full-hold.log` | `835441f3ecb691afb4b02984f7132ac6027f2bd4a37a7ce27dd56dcd9712c8e8` |
