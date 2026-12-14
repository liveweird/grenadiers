# Hard70 movement proof during observed damage protection

The [Map 29 approach audit](cpu-current-mob-map29-approach-2026-12-14.md)
shows Seat Four stop for the entire grace period granted by a Heart.
An opt-in proof allows mob contact only while the recipient observation
already shows active Shield or damage grace. Its expiry is exclusive.
The existing contact proof applies from that update onward. The
teleporter, blast, pickup, static geometry and spike trajectory checks
continue to run. The same contact lease checks the captured expiry against
subsequent observations.

The offline comparison submits no commands. It compares East holds of
12, 6 and 3 updates on seven authentic bases with identical forecasts.
Every legacy proof rejects. The experimental proof certifies 14 requests
through their ordinary stopped suffix. The three-update holds only align
the actor with the row. At basis 1689 the 12-update hold progresses
398 units east and 216 units toward the row center. The protection also
supports the six-update hold, which progresses 91 units east.

| Proof horizon | Certified experimental requests |
| --- | ---: |
| Normal stopped suffix | 14 of 21 |
| Through the last protected update, 1743 | 8 of 21 |
| Including the first unprotected update, 1744 | 0 of 21 |

Five flame cells remain visible at bases 1683 and 1686. Both arms reject
there. The first accepted experimental holds occur at 1689 after the
flames clear. At 1716 the 12-update hold would require the first
unprotected update in its suffix, and it rejects.

The native control keeps its exact worker bases, terminal evidence, final
report and accepted movements. This establishes short protected movement
feasibility. A complete escape requires fresh proofs after departure and
survival past the original expiry.

## Reproduction

Apply the [protected-contact fixture](fixtures/cpu-current-mob-protected-contact.patch)
after the [approach fixture](fixtures/cpu-current-mob-map29-approach.patch).
Build the release library tests with Rust 1.100.1 and `cpu-experiments`.
Run `selected_current_mob_map29_approach --ignored --nocapture`.
The native audit and 2,302 core tests pass, with two core tests ignored.
Five focused protection tests cover exclusive expiry, an equipped Heart,
withdrawn protection, the stopped suffix, flame and teleporter rejection.
The repository gate passes and the fixture reconstructs all ten edited files.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-current-mob-protected-contact/source-proof.json` | `560f46d3b9c9eb1b616e651939f67dda34fc99c3bc1025f4b2aec03c0f660bb4` |
| `cpu-current-mob-protected-contact/native-protected-retained.log` | `cff851da10fc30934a2f56a87a56d369e0e8c1b4aa0b24c91d008c57b081b4ae` |
