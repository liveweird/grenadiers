# Hard70 East junction exit after the protected Map 29 route

This trial starts from the [aligned three-South-leg control](cpu-current-mob-contact-boundaries-2026-12-14.md#turning-with-less-overshoot)
on the archived Hard70 profile and Replay43. It preserves the exact
accepted operations before Seat Four returns to ordinary planning at
1800. The visible mob pair is pursuing South along column 11. The control
goes West toward a soft block and is eliminated at update 1883.
The opt-in fixture proposes explicit movement routes at selected worker
updates in this replay. The ordinary owner validates and executes them.
The trial measures route feasibility and survival in this fixed match.

At 1800 the test worker certifies the four-leg East route with lengths
12, 11, 12 and 11. The ordinary owner admits East at 1800, 1815, 1829
and 1844 and enforces the stops between moves. Seat Four reaches column
13 at `(13911, 11776)` and takes the ordinary West plan at 1869 after
the proposed North continuation fails. The later mob elimination is
at 1908, a gain of 25 updates. Seat Three wins both rounds and both
preserve their own exact shadow and Replay43. Total logical work falls
from 7,942,149 to 7,364,981 units across the changed round.

## The North destination and Teleporter deadlines

Three 12-update North holds fail the destination alignment check at
the genuine worker decision at 1869. An additional one-update North
hold reaches `(13824, 9970)`, within the row 9 destination tolerance.
That longer route fails the existing Teleporter proof with a horizon
of 1926. The public timed bomb observed at 1869 can detonate after seven
updates, so the existing sealed-scene calculation cannot exclude a
possible reveal beyond update 1906. No North move from this long route
enters ordinary admission.

## Shorter North route before a possible reveal

Two North holds of 12 and 10 updates reach the center band of
column 13, row 10. The route certifies with an exclusive horizon of
1905, before the earliest possible reveal computed from the same public
facts. The owner admits North at 1869 and 1884, and Stop at 1881 and 1894.
Seat Four reaches `(13824, 10737)` at the second Stop. Ordinary planning
resumes at 1908 with that position and the updated scene. The route
hands back a Stop at 1905.

Seat Four is eliminated by mobs at 2608, 725 updates later than the
aligned control and 700 later than the East-only exit. Seat Three still
wins. This route uses a single admissible start in the archived Hard70
trial. Both rounds preserve shadow and Replay43, with no failed or
dropped planning jobs. The longer round spends 11,528,792 logical work
units over 2,428 updates, roughly 4,748 units per update versus 4,664 for
the aligned control. Maximum worker cost remains 65,536 in both arms.

## Seven possible first updates

Keeping the same destination and shortening the second North hold to
five updates certifies the normal seven-start window, updates 1870–1876.
The latest allowed start gives an exclusive horizon of 1906, exactly at
the earliest possible Teleporter reveal. In the native run the owner
accepts North at 1869 and 1884, and Stop at 1881 and 1889. The bot
holds `(13824, 10993)` in row 10 through the first ordinary worker at
1908. Seat Four is again eliminated at 2608 and Seat Three wins.

The wide route uses 5,348 work units for the proof, versus 1,136 for
the single-start route. It finishes with 11,364,657 work over the full
round, or about 4,681 per update. It preserves exact shadow and Replay43.
The earlier protected departure and East exit still use one first-update
lane each. Only the North continuation gained the wider start window.
The native owner uses the earliest start. The six other start updates
are checked by the certificate.

## Reproduction

Apply the [junction fixture](fixtures/cpu-map29-aligned-junction-exit.patch)
after the [aligned-turn fixture](cpu-current-mob-contact-boundaries-2026-12-14.md#reproduction).
Build the server release library tests with Rust 1.100.1, the lockfile and
`cpu-experiments`. Run
`selected_current_mob_map29_aligned_junction_exit_trial --ignored --nocapture`.
The paired native test passes. The log under
`target/cpu-map29-aligned-junction-exit/` is `native-aligned-junction-exit-north-tail1-final.log`
with SHA-256 `be162031c4de987300a37de58c0eb174bf7fe2804f98129a7d8ced43065bf300`.

Apply the [short North fixture](fixtures/cpu-map29-reveal-bounded-north-prefix.patch)
after the junction fixture and repeat the selector. The native test
asserts the two North admissions and the exclusive 1905 horizon. The log
under `target/cpu-map29-reveal-bounded-north-prefix/` is
`native-reveal-bounded-north-prefix-final.log` with SHA-256
`c51f6e852d2e7cc566596442f6c96606757ee3bfecc3c99fdecc886cde86094e`.

Apply the [seven-start North fixture](fixtures/cpu-map29-wide-north-prefix.patch)
after the short North fixture and repeat the selector. The native test
passes, including the paired single-start control. The log under
`target/cpu-map29-wide-north-prefix/` is `native-wide-north-prefix-final.log`
with SHA-256 `530282591426ba7ffa965fe792343413912b6d5971c20a5ee7d0c8bb591b71f0`.
