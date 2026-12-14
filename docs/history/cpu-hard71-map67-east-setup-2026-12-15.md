# Hard71 East movement before the Map 67 crossing clears

This trial uses the native Map 67 Bomb Retreat replay from
the [reservation audit](cpu-hard71-map67-fixed-refuge-2026-12-15.md#observed-corridor-clearance).
At Seat Two's genuine planning decision at update 807, an opt-in
experimental override tries a movement-only East pulse in the same
budget as the normal decision. The first 12-update pulse passes the ordinary blast, spike,
rival position and mob-contact checks. It certifies starts at updates
808 through 814 and stopped safety through 836. The full selected worker
decision spends 6,526 of its 65,536 units.

The real owner accepts East at 807 and the scheduled Stop at 819. Seat Two advances
from `(12378, 5632)` to `(12992, 5632)`. The first fresh worker at 822
observes Seat Four clear of the horizontal crossing and takes ordinary
West for 12 updates. At that fresh decision both fixed East-first plant
routes still return `Route(NoRoute)`. The five unrestricted plant requests
all produce ordinary blast-safe plant routes, and the mob-contact check
refuses all five.

| Outcome | Released control | East movement trial |
| --- | ---: | ---: |
| Winner | Seat Two | Seat Three |
| Running updates | 1,736 | 1,501 |
| Worker deliveries | 399 | 424 |
| Total logical work | 7,154,901 | 8,378,316 |

Work rises 17.1% over the complete changed round. The one admitted move
advances the setup as intended but yields no certified plant. Both arms
finish without queue failures or pending jobs and preserve their own
exact shadow and Replay44. The changed round outcome rules out promotion
of this setup from the replay.

## Reproduction

Apply the [East setup fixture](fixtures/cpu-hard71-map67-east-setup.patch)
after the [reservation fixture](cpu-hard71-map67-fixed-refuge-2026-12-15.md#verification).
Build the server release library tests with Rust 1.100.1, the lockfile and
`cpu-experiments`. Run `selected_hard71_map67_east_setup --ignored --nocapture`.
The ignored native test is the fixture's only override caller. Its test
assertions cover the replay and queues. The per-move findings come from
checking the reported proof, owner inputs, and public and physical poses.
The log under `target/cpu-hard71-map67-east-setup/`
is `native-east-setup.log` with SHA-256
`fbb2c4c934ab8a17086ff1f29915eb9f4406597dacea29101b2ac88544640a63`.
