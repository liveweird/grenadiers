# Hard70 graph escape from a stopped junction

This opt-in experiment lets a bot choose the [two-waypoint graph escape](cpu-current-mob-graph-egress-2026-12-14.md)
while ordinary Hard70 plans to Stop. The actor must occupy an open junction
in the walkable graph, with an adjacent dead-end branch and a visible mob
approaching along a clear lane. Each departure still requires the ordinary
CertifiedOnly pulse, full admission window, stopped suffix and contact,
spike and rival checks.

| Native case | Earlier accepted moves | Elimination | Result |
| --- | --- | --- | --- |
| Map 41, Seat Two | East for 12 updates at 834 and 849 | 1257 instead of 898 | The idle human wins after the other CPUs are eliminated |
| Map 29, Seat Four | East for 12 updates at 1641 and 1656 | 1736 instead of 1744 | Seat Three wins both arms |
| Map 31, Seat Three | None | 3079 in both arms | Seat Four wins both arms |

Map 41 reproduces the later elimination from the
[first geometry trigger](cpu-current-mob-early-egress-screen-2026-12-14.md).
The actor clears the original pursuit lane without completing the next
waypoint. In Map 29 the actor also leaves its original lane, then both
mobs catch it along row 9. None of the three runs completes a graph escape.

The Map 29 outcome leaves a concrete question for the approach trace.
Check whether the bot can certify and execute the entire turn through an
open junction while both pursuers are still farther away.

## Reproduction

Apply the [stopped-junction fixture](fixtures/cpu-current-mob-graph-stop-egress.patch)
after the [graph egress fixture](fixtures/cpu-current-mob-graph-egress.patch).
Build the release library tests with Rust 1.100.1 and `cpu-experiments`.
Run `selected_current_mob_graph_stopped_egress --ignored --nocapture`.
The three exact native replays and six focused core tests pass. The fixture
changes seven files and exactly reconstructs its development source tree.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-current-mob-graph-stop-egress/source-proof.json` | `38c64006d0e3e66b87b89ac1061ccb082348018684d9f7f496e8fe25d9d2fec0` |
| `cpu-current-mob-graph-stop-egress/native-stopped.log` | `547ae9f2f2f5c6eb23f91125ea62cd60db5001381dd8224ba7eb786acce3b26b` |
