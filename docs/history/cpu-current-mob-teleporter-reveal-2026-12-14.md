# Earliest Teleporter reveal in the Map 29 pursuit

The [continuous protected route audit](cpu-current-mob-protected-finite-2026-12-14.md)
finds a possible East departure after several short protected moves.
Its old Teleporter guard rejects the route before checking separation
from the mobs. The underlying scene is quiet apart from a distant fuse.

The recipient-public observations at 1701, 1716 and 1725 show both living
actors, complete bomb knowledge and one ordinary timed bomb due at 1876.
Neither actor has a special weapon. There is no visible flame, oil or pickup,
and the configured fuse is 180 updates. Heart grace expires at 1744.

The experimental proof allows hidden drops to stay hidden through a bounded
horizon when the public scene rules out an earlier reveal. It checks every
visible timed fuse and also permits a new shortest-fuse bomb on the very next
update. The earlier explosion plus the flame lifetime bounds the first
possible block pickup reveal. Incomplete bomb knowledge, a hidden living
actor, Remote, Landmine, flame, oil or a public pickup preserve the existing
guard. Known Teleporter swaps and the existing motion, hazard and contact
checks remain part of the proof.

| Worker basis | Exclusive route horizon | Strict proof with the reveal bound |
| --- | ---: | --- |
| 1689 | 1760 | Mob contact |
| 1701 | 1760 | Mob contact |
| 1716 | 1760 | Certified, 7,001 work including the forecast |
| 1725 | 1763 | Certified, 5,867 work including the forecast |

Both passing routes reach column 11, row 9 and check ordinary contact beyond
Heart expiry. The offline probe leaves accepted inputs and the native result
unchanged. Seat Four still dies at 1744 in the protected-pulse run.

## Reproduction

Apply the [public observation fixture](fixtures/cpu-current-mob-teleporter-reveal-public.patch)
after the [finite protected fixture](fixtures/cpu-current-mob-protected-finite.patch).
Then apply the [reveal-bound fixture](fixtures/cpu-current-mob-teleporter-reveal-audit.patch).
Build release library tests with Rust 1.100.1 and `cpu-experiments`.
Run `selected_current_mob_map29_protected_egress --ignored --nocapture`.
The reveal-bound core tests cover the exclusive cutoff and the conservative fallback.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-current-mob-teleporter-reveal-public/native-reveal-public.log` | `a507b2cc332bb4a7de73315021b3814c6242067fa30c54632d58a3c091b58d55` |
| `cpu-current-mob-teleporter-reveal-audit/native-reveal-bound.log` | `d588956a416a9fa423b65fbf535a38a7d51e49e977fb3f611a75d7dc0803ab93` |
