# Hard70 graph escape pulse refusals

This read-only audit replays eight distinct rejected egress requests from
the [32-pair graph screen](cpu-current-mob-graph-egress-2026-12-14.md). It
reuses the real worker observation, hazard history and confirmed Stop.
Each basis tests CertifiedOnly holds of 12, 6, 3 and 1 update and a
three-update pulse with stationary bomb assumptions. Every probe uses
the ordinary admission window and stopped suffix. Probe calculation runs
outside the live work budget and submits no inputs. The measured native
reports and terminal witnesses are identical with the audit enabled.

| Case and basis | Ordinary graph request | Shorter probe result |
| --- | --- | --- |
| Map 23, Seat Four, 864 | West fails swept mob contact | Holds 1 and 3 still fail stopped mob contact |
| Map 29, Seat Four, 1650 | East fails stopped mob contact | Certified hold 6 aligns and moves east. Holds 1 and 3 align the actor only |
| Map 31 fixed-idle, Seat Four, five bases | South fails before the first allowed start | Every strict hold fails at the same stage. Conditional hold 3 fails stopped mob contact |
| Map 31 bomb-retreat, Seat Three, 3015 | West fails before the first allowed start | Conditional hold 3 certifies westward progress |

In Map 29 the six-update request reaches `(9791, 9728)` from the same
stopped basis, while the three-update request ends at `(9728, 9637)`.
The Map 31 conditional request ends at `(11730, 7680)`. These are
movement proofs. Full-round evidence determines whether the moves
escape pursuit or just delay the same outcome.

## Native short-hold trials

Each shorter request passes through the ordinary worker and owner. In
Map 29, Seat Four moves 63 units east after turning. The next egress
proof fails and the actor returns to the original column. The same two
mobs eliminate it at 1745, one update after the control. Seat Three wins
both rounds. In Map 31, Seat Three takes the conditional West pulse. By
3024 the actor has returned to the same position as its control. Both
rounds eliminate it at 3079 and Seat Four wins.

Neither shorter pulse completes the graph episode. Both controls had
accepted Stops on the approach before making the movement that triggered
the graph. Trace those earlier stopped junction decisions to test a
route while more room is available.

## Reproduction

Apply the [refusal fixture](fixtures/cpu-current-mob-graph-refusals.patch)
after the [graph egress fixture](fixtures/cpu-current-mob-graph-egress.patch).
Build the release library tests with Rust 1.100.1 and `cpu-experiments`.
Run `selected_current_mob_graph_egress_refusals --ignored --nocapture`.
Apply the [short-hold fixture](fixtures/cpu-current-mob-graph-shorthold.patch)
on top and run `selected_current_mob_graph_short_holds --ignored --nocapture`.
Both native tests and six focused core tests pass. The fixtures change four
and five files respectively and exactly reconstruct the tested trees.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-current-mob-graph-refusals/source-proof.json` | `7ccc8279c1baa1bac44c9017d2cb46c7f08667295f3add1b9c9c9b7de15336d8` |
| `cpu-current-mob-graph-refusals/native-refusals.log` | `fd8b5eed5901310719e628b042a5ec902425da689fd7a4b3689886bd833db842` |
| `cpu-current-mob-graph-shorthold/source-proof.json` | `21c9158e6dbf6731d5512def2f30c88972179597163c255b0f1a4ad6389a8fb8` |
| `cpu-current-mob-graph-shorthold/native-short-hold.log` | `73220efde96d7220d5f2124c77cb93302442986502bd5b5f8c5071b715810834` |
