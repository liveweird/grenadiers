# Retaining Search's straight bomb escape

On Map 31, Seat Two against Standard62, Search computes an East escape
when it plants at update 5734. It then crosses its own bomb going West
and dies. The [terminal fuse audit](cpu-remaining-route-losses-2026-12-14.md)
traces that reversal. This trial retains the original East program at
that exact decision to test whether following it prevents the loss.

## The retained program

The trial uses the same four completed rollout branches and the same
60-update East program. It binds the program only if the branches agree
on the endpoint, the bomb's cell, range and timer, and Search's speed
stays constant. The extra agreement and binding checks cost eight work
units. The existing continuation logic activates the program only after
the input queue accepts the plant and movement and Search observes the
matching bomb. It revalidates the escape at each decision.

The trial and control have identical inputs and physical steps through
the plant. The first changed input drains at 5736 and executes at 5737.
Search keeps East instead of reversing and reaches the modeled position
`[13812, 1536]` in `(13, 1)` at 5793. It remains there when its bomb
detonates at 5914 and at the final retained Stop command at 5944.
Ordinary planning resumes at 5947, after Search observes the cleared
flames. Search is alive at the continuation's retirement bound, 5956.

| Policy | Running updates | Result | Replay fingerprint |
| --- | ---: | --- | --- |
| Qualified route | 5,734 | Loss | `a8c6c0f4312cce90` |
| Retain East at 5734 | 10,800 | Draw | `6b6a6e96b91adb6e` |

Both simulation seed labels give the same paths and results. The fixed
decision establishes that the original East escape works in this
matchup. A broader policy still needs to recognize the geometry and
preserve the development wins and planning limits.

## Reproduction

Apply the [straight escape fixture](fixtures/retained-search-straight-plant-escape.patch)
after the [remaining-route diagnostic](cpu-remaining-route-losses-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_map31_seat_two_straight_plant_escape_native --ignored --nocapture`.
The native selector pins the shared admitted prefix, first divergence,
physical refuge, survival and terminal outcome. The core suite checks
work accounting and scope cleanup.

All four native replays passed with exact shadow and accepted-input
replay and zero rejections. All 204 core CPU experiment tests passed.
The fixture changes or adds seven files and preserves 2,881 files.
Local evidence is under `target/cpu-straight-escape/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-straight-escape-pinned` | `4c40d68deb7a6d91305be1245fd812d8a1b870cd301b00638c1bfdefe4a54a61` |
| `source-proof.json` | `60b5d0d27649d63c1ab34e22eb60a29c9d8301efc9071fc80218efc4287a6d47` |
| `build-pinned.jsonl` | `7a3cb586bbb7f48ffbb06adfaf40af212e58dad596eb4e1f1a8d0a030067dea7` |
| `pinned.stdout` | `9aaba0cee8858e564b2c388b3ef9249a4e768babcc6c09ef55a39e4b7a662f52` |
| `core-pinned.stdout` | `673878dd0e07a0e53c79d3ce542915a4045526183c094993c818836d5b3838c2` |
