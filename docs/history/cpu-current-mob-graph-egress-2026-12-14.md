# Hard70 escape guidance for dead-end branches

This opt-in experiment first runs authentic Hard70. When ordinary movement
would enter a dead-end branch and a visible mob is approaching along a
clear lane, it looks for an open junction with two onward exits. At the
junction it prefers the next turn with the most reachable floor outside
the mobs' current lines of approach.

The actor retains two waypoints in accepted decision memory. Each action
still needs an ordinary certified pulse through the full start window,
the stopped suffix, a fresh mob-contact lease, spike and rival clearance,
and movement toward the waypoint. An invalidation revokes active movement
and preserves only the completed branch record. The record defers the
same detour while the mob that originally triggered it remains in play.

## Map 67

The [controlled branch trial](cpu-current-mob-branch-choice-2026-12-14.md)
established a winning route through two junctions. From ordinary public
observations the graph chooses South to `(11,7)` and West to `(9,7)`.
The native owner accepts South at 822, 837 and 852, then West at 867, 882,
897 and 912. An earlier graph prototype repeated the detour and lost Seat
Two at 1763. In the retained version, the bot completes the escape once,
defers two repeated entries, places three bombs and wins. The control
places one bomb and loses Seat Two to the mobs at 1119.

## Four-seat development screen

The first screen uses eight current-default setups with two CPU seed
labels each. The two labels reproduce the same physical results. In the
Map 67 bomb-retreat pair, Seat Two replaces Seat Three as the winner.
The other seven setups retain identical deterministic reports except for
queue work and preserve their terminal witnesses. A CPU wins every round
in both arms. Queue work falls from 176,735,762 to 173,867,746 across
the 16 label pairs. The other Map 67 CPUs still die to mobs in the changed
round, so the result establishes a focal escape without reducing aggregate
mob eliminations in this screen.

## Broader development screen

The established live soak maps add 32 pairs with two simulation roots and
both human scripts. The experiment attempts ten additional moves across
Maps 23, 29 and 31. Every attempt is refused before publication. All 32
pairs retain identical round outcomes, deterministic reports apart from
queue work, and terminal witnesses. A scripted human wins seven rounds
in each arm. Queue work increases from 318,327,014 to 321,318,968.

Map 23 and Map 29 have especially useful controls. Seat Four's rejected
attempts at 864 and 1650 precede exact mob contact at 956 and 1744.
The graph chooses a plausible exit, but an independent pulse proof still
has to authorize movement. Broad acceptance across CPU seats remains an
open development item.

## Reproduction

Apply the [graph egress fixture](fixtures/cpu-current-mob-graph-egress.patch)
after the [branch-turn fixture](fixtures/cpu-current-mob-branch-bend.patch)
and build the release library tests with Rust 1.100.1 and `cpu-experiments`.
Run the `selected_current_mob_graph_egress_map67`,
`selected_current_mob_graph_egress_screen` and
`selected_current_mob_graph_egress_soak` server tests with
`--ignored --nocapture`. All three native tests pass with exact replay.
Five focused core tests and 175 experimental core tests pass. The fixture
changes 13 files and exactly reconstructs the development source tree.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-current-mob-graph-soak/source-proof.json` | `4dc5b308d1522698fe9a46f3d47b304e65630afaf59bcc4bd328e6365072beeb` |
| `cpu-current-mob-graph-soak/native-focal.log` | `5a58c4ac7c5a9f8b547783b0822f04f7c69f8595121695bd2418e4f3f58b5a7b` |
| `cpu-current-mob-graph-soak/native-screen.log` | `796977eb370cb4824882391e5f927793ffe048ac51db4f1d3a1f8df75a6b52ed` |
| `cpu-current-mob-graph-soak/native-soak.log` | `9bf4d18045f7aa4b2c67fa7928bd0d845c3e166ae6996449d1c7eb471136353d` |
