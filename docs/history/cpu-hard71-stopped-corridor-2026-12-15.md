# Hard71 stopped-corridor entry and visible pursuit

The [controlled Map 41 trial](cpu-hard71-map41-south-setup-2026-12-15.md)
gave Seat Two a certified approach to row 7 and two sustained East holds.
This opt-in experiment asks whether released Hard71 can find the same
escape using public geometry. It searches for a straight way out of a
stopped corridor if an unfrozen mob approaches on a clear cardinal ray.
The candidate retains the ordinary movement proof and owner checks.

At Map 41 basis 795, Seat Two is at `(9728, 6913)` in column 9, row 6.
The South route to the row 7 junction is open. The closest forward-facing
mob is at `(9088, 5632)`, heading East on row 5. The other mob is on the
same row at `(7040, 5632)` and also faces East. At this update neither
mob is on a clear cardinal ray aimed at Seat Two, so the entry check
stops before constructing the graph. The clear-ray condition first
selects South at 822, after the approaching mob has turned. The next
decision at 825 does not admit East. Seat Two still dies.

| Replay | Result | Control work | Candidate work |
| --- | --- | ---: | ---: |
| Map 41 Bomb Retreat | Same Seat Three win at 696 updates | 5,347,713 | 5,486,215 |
| Map 67 Bomb Retreat | Same Seat Two win at 1,736 updates | 7,154,901 | 7,240,518 |
| Map 79 quiet | Exact operations and final state | | |

The first Map 41 divergence is Seat Two's South move at 822. The first
Map 67 divergence is Seat Four's South move at 1029. The Map 67 physical
final state and reports are exact. Both changed trajectories keep their
own exact shadow and Replay44. The later Map 41 trigger and extra Map 67
input give no reason to enable the candidate.

## Earlier approach around one open turn

The second opt-in rule treats a clear intersection behind the
actor as a possible pursuit route. A mob must already be moving toward
the intersection, the two public rays must be open, and the actor's
heading must point away. The whole approach uses the existing distance
limit and the forward junction must be reachable within one hold plus
turn tolerance. Ordinary blast, movement and contact certification
remain required.

This detects the closer Map 41 mob before its turn down column 9. Seat Two
takes South at 795 and the graph selects West at 810 and again at 825.
It therefore reproduces the early approach from the controlled run and
selects its own lateral exit. Seat Three still wins, after 896 updates
instead of 696. Seat Two sends an accepted input at 963. The baseline's
last accepted Seat Two input is at 849. These action times describe the
last observed control activity. Full-round logical work rises from
5,347,713 to 7,129,303, or approximately 7,683 to 7,957 units per update.

Map 67 preserves every accepted operation and the final simulation, with
98 additional work units. Quiet Map 79 preserves every operation and
the final state. The focused result motivates a broader paired screen.

## Reproduction

Apply the [clear-ray fixture](fixtures/cpu-hard71-stopped-corridor.patch)
to source tag `v1.3.83`. Build the server release library tests with Rust
1.100.1, the lockfile and `cpu-experiments`. Run
`selected_hard71_stopped_corridor_ --ignored --nocapture --test-threads=1`.
The three selectors pass. The fixture uses a process-wide experimental
switch scoped to one test at a time.

The `target/cpu-hard71-stopped-corridor/native-stopped-corridor.log`
SHA-256 is `1b321636d1fbe82f8d3fb48f2892d4279dbe072633de668c843c445244aa6426`.

Apply the [one-turn fixture](fixtures/cpu-hard71-one-turn-corridor.patch)
after the clear-ray fixture and run the same three selectors serially.
All three pass. The `target/cpu-hard71-one-turn-corridor/native-one-turn-corridor.log`
SHA-256 is `22d38002146557f89e9e188122605e7e6003869a7bf0e1bfb98e6f9d465a252a`.
