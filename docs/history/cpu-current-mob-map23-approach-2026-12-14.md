# Hard70 reverses into a pursuit lane in Map 23

The [shorter-pulse audit](cpu-current-mob-graph-refusals-2026-12-14.md)
finds a rejected West turn for Seat Four at update 864. This audit captures
the preceding and following worker decisions in the same native round.
Two bots die in exact mob contact, Seat Two at 796 and Seat Four at 956.
Seat Four has no equipment or protection in the captured observations.

| Worker basis | Seat Four action and position |
| --- | --- |
| 816 | Turns North from `(9728, 9776)` into column 9. |
| 861–864 | Turns back South as a mob approaches. West holds of 12, 6 and 3 fail at both bases. |
| 912 | Leases East from `(9728, 9775)`, reaching `(10295, 9728)`. |
| 927 | Reverses West with the pursuer closing along column 9. |
| 942 | Stops at `(9681, 9728)`. The mob reaches this position 14 updates later. |

An ordinary East pulse of 12 updates certifies at 816, 912 and 927. At
927 it moves another 614 units east with the full admission window and
stopped suffix. All three East holds reject at 942 after the reversal.
The continuous East route from 927 reaches `(11779, 9728)` in all start
lanes. Its longer horizon fails the teleporter guard. Test one ordinary
renewal and repeated renewals through the owner before changing selection.

The audit submits no commands. Both native runs produce 776 running
updates and a Seat Three win, with exact shadow and replay. The accepted
inputs, physical trace and both terminal events are identical.

## Reproduction

Apply the [Map 23 approach fixture](fixtures/cpu-current-mob-map23-approach.patch)
after the [Map 29 approach fixture](fixtures/cpu-current-mob-map29-approach.patch).
Build the release server library tests with Rust 1.100.1 and
`cpu-experiments`. Run `selected_current_mob_map23_approach --ignored --nocapture`.
The fixture exactly reconstructs its six changed files.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-current-mob-map23-route/source-proof.json` | `46cfa470230e0170938352d2af934a7237d6eccc6ed54a7996792b735d34db3c` |
| `cpu-current-mob-map23-route/native-map23-east.log` | `94fde1418a967f4af41ed9a7a45cef20cc3ce02de52a4b84128dbe8603c76104` |
