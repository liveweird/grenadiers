# Tracing the Map 37 frontier stall

The [combined Search policy](cpu-combined-escape-guard-2026-12-14.md)
draws Map 37 Seat Two against Reactive in both development seeds.
It places eight bombs and visits ten tiles. Its last bomb placement
is at physical update 1744. At 1796 it enters `(8, 11)` and
stays in that tile for the remaining 9,184 updates. Its closest
approach is 15 tiles at update 1192.

Search selects a Frontier objective at its current tile in 2,883
decisions. A soft block occupies the tile to the west and a hard
wall lies directly north. The south edge is closed. East leads to
open floor, with another soft block immediately north of that
floor. At executions 2260 through 2269 Search alternates South,
North, South and North. Its center moves between `[8704, 11662]`
and `[8704, 11815]` at the first two command checkpoints.

At those two checkpoints four candidates complete and ordinary
work stays below 32,000 units. The admitted inputs are movement
only. This evidence locates the repeated decision and verifies
that the working allowance has room after ordinary selection.
A plant forecast must still prove demolition and an escape. The
next probe compares the ordinary plant roots with a longer
eastward escape from this geometry.

## Reproduction

Apply the [contact fixture](fixtures/retained-search-map37-reactive-contact.patch)
after the [combined escape fixture](cpu-combined-escape-guard-2026-12-14.md#reproduction).
Build the server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_map37_seat_two_reactive_contact_native --ignored --nocapture`.
Both seeds pin timeout draws at 10,800 running updates, fingerprint
`339a128376c058e0`, and the four reversing inputs. Shadow simulation
and Replay43 match exactly. The fixture changes or adds three
files and preserves 2,900. Evidence is under
`target/cpu-map37-reactive-contact/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-map37-contact-pinned` | `9506b53a3b359e532b99ad901cf003a719eaebf26bd434c8e0dff726e49d2637` |
| `source-proof.json` | `8015db96f019645a787832d15d1fc170a965203b7153867cbb0b33c4680a7bd8` |
| `build-pinned.jsonl` | `3a132cc26a60ff49677ef01b3470d0b303280b7db27132a56b8bc35e339ebb64` |
| `pinned.stdout` | `809f2abec4dbbdccdd50d6779c780e4ff93cdca5002472e5c9d0845933329be3` |
