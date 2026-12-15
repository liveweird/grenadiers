# Map 23 reverses after a certified East renewal

The [lower-junction trial](cpu-current-mob-map23-continuation-2026-12-14.md)
followed controlled East, South and East departures with the ordinary
Hard70 planner. Seat Four reversed West at worker basis 1053 from
`(12543,11776)`. Mob 10 was at `(11596,9728)`, heading East. Mob 9
was at `(9728,9548)`, heading South.

At that basis, East holds of 1, 3, 6 and 9 updates pass the ordinary
movement and contact proofs. East 12 and every tested North hold fail.
The nine-update lease certifies start ticks 1054–1061 and remains safe
through 1079. The proof uses 4,716 work units at the decision.

| Tick | Native observation |
| --- | --- |
| 1053 | The owner accepts East. Seat Four starts at `(12543,11776)`. |
| 1062 | Seat Four ends at `(13003,11776)` after moving 460 units east. The owner accepts Stop. |
| 1083 | Seat Four is still stopped at that position. The ordinary planner selects a certified West lease. |
| 1084 | The first West update reaches `(12952,11776)`. |
| 1092 | Seat Four has returned to the starting position. |
| 1145 | Mob 10 makes lethal contact there. Seat Three wins. |

The distance to Mob 10 rises from 2,995 to 3,224 units during East.
It falls to 2,687 while Seat Four stays stopped and to 2,610 after the
first West update. The measured escape increases separation briefly.
The following pause and reversal lose that separation before the bot
dies 22 updates later than the previous trial. The trial measures the
chosen movement and its effect without tracing the planner's score.

## Reproduction

Rebuild the frozen [Map 23 lower-exit source](cpu-current-mob-map23-continuation-2026-12-14.md#reproduction),
apply the [post-exit renewal fixture](fixtures/cpu-current-mob-map23-post-exit-renewal.patch)
and run `selected_current_mob_map23_post_exit_renewal_screen --ignored --nocapture`
with Rust 1.100.1, release library tests and `cpu-experiments`.
The native test asserts exact accepted-input prefix, East and Stop
admission, physical motion, the ordinary reversal and terminal result.
Both arms preserve exact shadow and replay. The nine-update arm uses
6,185,049 work units versus 6,166,943 for the control. Its maximum
decision work is 65,536, with no failed, dropped or outstanding jobs.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-hard72-map23-pursuit/asserted-post-exit-renewal.log` | `4f346a804d8acf3df36f7dd1db97b7515da9f1b6014328bccbf66240cee595be` |
| `cpu-hard72-map23-pursuit/experiment.patch` | `78367b32d54e42f74cf8a9767b9cb644e4b9dd0a57f272a4daab24e2a0570358` |

## First settled decision after East9

The first settled worker decision is at update 1065 with Seat Four at
`(13003,11776)`. North at `(12,10)` and South at `(12,12)` are hard
walls. Continuing East into `(13,11)` would open the North turn through
`(13,10)`.

The full proof rejects all East holds of 7 through 12 updates at the
Teleporter candidate-pair check. Every hold uses start ticks 1066–1073
and a stopped-safety horizon between 1089 and 1094. Proof work rises
from 1,510 to 1,578 units at the refusal. The probe leaves the ordinary
Stop in place and verifies exact accepted inputs, physical steps,
terminal events, shadow and replay against the East9 arm. The observed
opening is insufficient for a certified crossing at this basis.

Apply the [feasibility fixture](fixtures/cpu-current-mob-map23-post-exit-feasibility.patch)
after the post-exit renewal fixture. Run
`selected_current_mob_map23_post_exit_feasibility_probe --ignored --nocapture`
with the same build configuration. The recorded run passed.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-hard72-map23-pursuit/post-exit-feasibility-probe.log` | `b4f13ed94051da76c2cf2af927062f43fff47334281417530a3bdeac97a071d8` |
