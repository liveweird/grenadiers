# Hard71 proactive defense bomb feasibility

Hard71 already models mobs as hazards. Its strategic targets and plant
value cover pickups, blocks and rival players. This reporting-only trial
checks an earlier opportunity to place a defensive bomb before proposing
a new target or changing utility scores.

The native Map 67 Bomb Retreat episode uses the released Hard71, seed 113,
one scripted human and three CPUs, and default items and hazards. At Seat
Two's captured planning bases 792, 807 and 822, the probe uses the same
public observations, retained hazard history and settled Stop as the
real worker. Each optional attempt checks the normal proposed placement,
visible mob overlap with today's blast geometry, the ordinary plant
and escape proof, and its normal mob-contact authorization. The current
blast overlap answers whether a mob is in range now. The mob chooses
its own movement until detonation.

The observer discards all optional certificates. Its work is measured
separately and compared with the real decision's remaining allowance.
The paired hard control must retain exact accepted inputs, terminal
state, shadow simulation and private Replay44.

## Map 67 results

Each row tests four cardinal first movements for a normal bomb with range
2. All twelve obtain an ordinary plant and escape certificate with
sufficient remaining work to reach the mob-contact check. The contact
check refuses every route.

| Worker basis | Bomb tile | Mob in current blast | Work spent through the contact refusal |
| ---: | --- | --- | ---: |
| 792 | Column 12, row 5 | None | 32,947–34,466 |
| 807 | Column 12, row 5 | None | 9,602–14,525 |
| 822 | Column 11, row 5 | Mob 11 | 13,676–14,032 |

Seat Two still wins the unmodified round after 1,736 running updates.
Both episodes match every accepted operation and final state. The basis
822 plant reaches the mob's observed position and spends far less than
the available 51,215 units. Its first authorization blocker is the
contact check after the plant route, so usefulness scoring alone would
leave these tested candidates unavailable.

## Three-map screen

The follow-up adds stopped planting to the four cardinal first inputs and
checks authentic Hard71 observations on Maps 41 and 29. All 40 attempts
produce an ordinary plant and escape certificate. All 40 fail the
subsequent contact check. Each proof has its own diagnostic work budget.
The recorded cost of a candidate fits the corresponding real worker's
remaining allowance in 39 of 40 attempts.

| Map and seat | Worker bases | Pursuing mob within current blast geometry |
| --- | --- | --- |
| 67, Seat Two | 792, 807, 822 | At 822 |
| 41, Seat Two | 837, 846 | At both bases |
| 29, Seat Four | 1641, 1644, 1647 | At all three bases |

Map 67 retains the Seat Two win. Maps 41 and 29 retain their Seat Three
wins. Each diagnostic pair preserves the complete accepted-input stream,
final simulation, shadow and private Replay44.

## Terminal refuge bound

The ordinary moving plant permits one movement update in the first step
and at most seven more 12-update steps. At the observed base speed,
even allowing 52 units per update puts the terminal position within 4,420
Manhattan units of Seat Two's origin `(11764, 5632)`. The 15×13 board
further limits its coordinates.

For mob 11 at `(9779, 5632)`, the largest possible terminal distance to
contact is at most 5,127 units after expanding by the shared 639-unit
contact footprint in each axis. A terminal point at least 639 units away
on both axes has a bound of `1985 + 4420 - 2 × 639`. For points closer on
one axis, horizontal distance is capped by the board at 4,942 units
after expansion, and vertical distance is capped by actor movement at
3,781 units after expansion.

The plant detonates at 1009 and its contact proof runs through 1038.
Mob 11's wall-agnostic travel bound at 1038 is 5,530 units. That single
source covers every terminal position in the generous movement bound.

The same calculation uses both observed mob origins independently at each
of the eight captured bases. The rightmost column is the smaller of the
two maximum distances to contact. Every candidate has the same 5,530-unit
mob travel bound at the last certified update.

| Map | Basis | Smallest maximum distance to contact |
| --- | ---: | ---: |
| 67 | 792 | 7,123 |
| 67 | 807 | 6,125 |
| 67 | 822 | 5,127 |
| 41 | 837 | 4,754 |
| 41 | 846 | 4,524 |
| 29 | 1641 | 4,456 |
| 29 | 1644 | 4,379 |
| 29 | 1647 | 4,302 |

At all six sampled bases where a mob is in the current blast shape, one
source covers every possible terminal refuge under this contact model.
The two earlier Map 67 bases leave room in the bound. Basis 807 has the
closer pursuers and gives a concrete test for an alternate refuge as a
defensive setup. Any fixed refuge still needs the ordinary plant, motion
and contact certificates.

## Reproduction

Apply the [Map 67 feasibility fixture](fixtures/cpu-hard71-mob-plant-feasibility.patch)
to source tag `v1.3.83`. Build release library tests with Rust 1.100.1
and `cpu-experiments`. Run
`selected_hard71_map67_mob_plant_feasibility --ignored --nocapture`.
Apply the [three-map fixture](fixtures/cpu-hard71-mob-plant-screen.patch)
next. Repeat the Map 67 selector and run
`selected_hard71_map41_map29_mob_plant_screen --ignored --nocapture`.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-hard71-mob-plant-feasibility/source-proof.json` | `c6a9f9a9a7832282a534b183ad4b0a34538261b77255a5e720ad6097d2c18050` |
| `cpu-hard71-mob-plant-feasibility/native-mob-plant-feasibility.log` | `f44ef8ed23877720d46c824fe7d4830ca6beabd969b5c08abff85e384e07e9d4` |
| `cpu-hard71-mob-plant-screen/native-mob-plant-map67-all-moves.log` | `1120c2a9ad62588b753357c4fec12e04231e35d22441ab8337a1ead15ba46e4f` |
| `cpu-hard71-mob-plant-screen/native-mob-plant-screen-final.log` | `ea26bb603cc5e4128e4b976d78a38630b82f5cbc4c02d91840712a95c52edfce` |
