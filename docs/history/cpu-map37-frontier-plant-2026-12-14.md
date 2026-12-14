# Modeling a longer East escape from the Map 37 frontier

The [Map 37 contact audit](cpu-map37-reactive-contact-2026-12-14.md)
found Search shuttling North and South in `(8, 11)` for the
last 9,184 updates. The read-only plant probe checks the two
opposite phases at executions 2260 and 2263. The public bomb
range is three, capacity is two and neither player has a
visible bomb.

The normal East plant stops after 60 updates and takes modeled
blast damage. The first open East tile has no open side turn.
Two board-derived alternatives complete all four opponent and
movement-order branches at both checkpoints.

| Candidate | East duration | North duration | Minimum marginal demolition per branch |
| --- | ---: | ---: | ---: |
| Turn North at the later junction | 60 or 57 updates | 60 updates | 1 block |
| Continue East past the blast range | 81 updates | 0 updates | 1 block |

Both alternatives bind a continuation through the modeled blast.
The isolated scan and two candidate evaluations spend 25,418
and 25,228 units at the two checkpoints. The ordinary planner
has 37,883 and 37,857 units remaining at the respective East
root checks. Those budgets make a paid follow-up plausible.
The probe runs with separate work and caches. It preserves
both native timeout draws, their exact inputs and fingerprints,
and their ordinary controller work.

## Reproduction

Apply the [plant probe fixture](fixtures/retained-search-map37-frontier-plant.patch)
after the [contact fixture](cpu-map37-reactive-contact-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_map37_seat_two_reactive_frontier_plant_native --ignored --nocapture`.
The selector pins both checkpoints in each seed and matches
the unmodified native control. All 211 core CPU experiment tests
passed. The fixture changes or adds 13 files and preserves 2,897.
Local evidence is under `target/cpu-map37-frontier-plant/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-core-map37-frontier-plant-pinned` | `234fc8db76d0918369bc1d2402d4c0397907c6cf80fa057466e2f1d445e124f9` |
| `grenadiers-server-map37-frontier-plant-pinned` | `10a9646823efa12d506d68dfb8205be9006b34f45e66b329e798f67477406596` |
| `source-proof.json` | `951882c2bf05ab70fa46fdfc9fafbfa95cc0521eede8fba2e85ec8fcafd35d9e` |
| `build-pinned.jsonl` | `eb811d2b2e1d1aed659595421b8e9537c569214baf5297370044eedaf53c4d2f` |
| `pinned.stdout` | `9601d7a4f8733d1eb136036804b476b217debecc9943a00dab041c27b2754d30` |
| `core-pinned.stdout` | `3ea7370bc6ab3dfb2eeb47bc632bd71bd3743e3de88a763cbc754b8c8a2f0064` |
