# Hard70 branch-entry decisions before mob contact

## Map 41 route feasibility

The [earlier corridor trial](cpu-current-mob-early-egress-2026-12-14.md)
shows that ordinary East pulses can escape the original pursuit. A shadow
check tests a longer commitment to the row 3 junction at `(11,3)` from
real worker bases 837, 855, 858 and 861. It replays three final-leg lengths
at each base. All 12 hints fail in route replay with `NoRoute`, before
terminal destination or contact checks can establish a complete route.
This finding applies to those explicit hints and the observed scene.

The same native controls certify an ordinary 12-update East pulse at
bases 837, 840 and 843. Each moves from `(9684, 3584)` to `(10298, 3584)`
across the full seven-update start window. The route-and-forecast work
for each pulse is at most 6,599 units. No input from either shadow check
enters the round.

## Map 67 branch entry

Seat Two returns from column 12 along row 5 and has a fresh stopped basis
at update 822. Mob 11 is heading East along the same row, 1,985 units away.
The worker chooses North and the actor first crosses into `(11,4)` at 833.
An attempted East retreat along row 3 later reaches column 12 before
encountering the soft block in column 13. The actor returns to column 11
and eventually dies at 1119 after retreating farther north.

Five controlled alternatives keep the ordinary proof and owner admission.
All actual deaths have mob footprint overlap. Seat Three wins every round.

| Trial | Certified bases | Seat Two eliminated |
| --- | --- | ---: |
| Ordinary | | 1119 |
| One East pulse | 822 | 957 |
| East, repeating from 807 | 807, 822, 837 | 957 |
| East, repeating from 822 | 822, 837, 852, 867 | 957 |
| One South pulse | 822 | 969 |
| South, repeating from 822 | 822, 837, 852, 867 | 1116 |

The repeated South arm reaches the open row 7 corridor before continuing
South. A second trial uses the same three certified South pulses and turns
along row 7 at the next stopped basis, update 867. Every arm survives the
original contact update. A single West turn leads to mob contact at 1195.
Repeated East reaches 1196. The sustained West arm admits pulses at 867,
882, 897 and 912, then returns to ordinary play. Seat Two wins and survives,
placing three bombs over the round. The control places one and loses Seat
Two at 1119. Total queue work drops from 9.01 million to 7.04 million
in a shorter round. Peak per-request work stays within
65,536 units in both arms. These scheduled pulses are a controlled witness.
The planner still needs a rule to discover the route in live play.

## Reproduction

Build the trees with Rust 1.100.1, release library tests and `cpu-experiments`.
Apply the [finite-route fixture](fixtures/cpu-current-mob-finite-route.patch)
after the [control trace fixture](fixtures/cpu-current-mob-pre-turn-control.patch)
and run `selected_current_mob_pre_turn_routes --ignored --nocapture`.
Apply the [branch-choice fixture](fixtures/cpu-current-mob-branch-choice.patch)
after the [early East fixture](fixtures/cpu-current-mob-early-pulse.patch)
and run `selected_current_mob_branch_choice --ignored --nocapture`.
Apply the [branch-turn fixture](fixtures/cpu-current-mob-branch-bend.patch)
after the branch-choice fixture. Run `selected_current_mob_branch_bend --ignored --nocapture`.
The test pins the seven actual inputs and winning
result. All three native replay tests pass. The finite route tree also
passes five focused core tests and 174 experimental core tests.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-current-mob-pre-turn/source-proof.json` | `a5f08bb7d784dcb99bd827070eb12c6e8f9d162bdb2bc7f2e5cae679e041e536` |
| `cpu-current-mob-pre-turn/native-finite-final.log` | `2907e47aba518800517b4f02347e0e47f25b853cfcbb95e3bed97ab8bbe104e4` |
| `cpu-current-mob-branch-choice/source-proof.json` | `2ab7ac878852e3939e119dd3b8a422d414b4f4562463a0ed982fffaddfd7b963` |
| `cpu-current-mob-branch-choice/native-branch.log` | `e689d77816593f50c3de3377ca0674fe554aa7c1ed51d76815258b73ff0c2b34` |
| `cpu-current-mob-branch-bend/source-proof.json` | `36a9a49529d5de7f09b79130adf65c75547a2faa87bf74b26d1c79b295067371` |
| `cpu-current-mob-branch-bend/native-bend-pinned.log` | `53dc9b88c82d00efa3053d2b8fdca319550d0e3c5dd9037ec99ec67cae0f507e` |
