# Hard70 automatic early corridor escape screen

This opt-in experiment first runs authentic Hard70. It can replace a
certified Stop when a visible, unfrozen mob moves toward an open crossing
within a tile's travel plus contact range. Once the actor starts to clear
the crossing, footprint separation determines whether continuing away can
still help. Walls, soft blocks, bombs and oil can close the approaching
lane. The selected perpendicular direction needs at least two open cells.
The worker retains the ordinary 12-update pulse certificate, seven-update
admission window, stopped suffix and spike, rival and mob-contact checks.

In the focused Map 41 replay, public geometry independently selects East
at 837 and 852, the same moves as the [earlier controlled trial](cpu-current-mob-early-egress-2026-12-14.md).
Both enter the simulation through ordinary owner admission. Seat Two
avoids the original mob contact at 898 and is eliminated at 1257.

## Paired development results

Enable the selector for all three Hard70 seats in eight current-default
rounds. Map 41 fixed-idle is the only pair with an accepted experimental
move. All seven other pairs have identical deterministic reports except
queue work and retain identical terminal witnesses.

| Outcome | Ordinary | Experimental |
| --- | ---: | ---: |
| Rounds won by a CPU | 8 | 7 |
| Rounds won by the scripted human | 0 | 1 |
| CPU eliminations with exact mob overlap | 10 | 12 |
| Total queue work | 88,367,881 | 92,290,651 |

The Map 41 change saves one immediate encounter, then all three CPUs die
to mobs and the idle human wins. The selector fails this development
screen as a change to live Hard70. Keep the fixture for analyzing how a
bot resumes play after escaping the first pursuer.

## Reproduction

Apply the [selector fixture](fixtures/cpu-current-mob-early-egress.patch)
after the [early East fixture](fixtures/cpu-current-mob-early-pulse.patch)
and build the release library tests with Rust 1.100.1 and `cpu-experiments`.
Run `selected_current_mob_early_egress_map41` and
`selected_current_mob_early_egress_screen` with `--ignored --nocapture`.
The two native tests pass with exact replay. Four focused core tests and
175 experimental core tests pass. The fixture changes nine source files
and exactly reconstructs the tested tree.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-current-mob-early-egress/source-proof.json` | `c4e98bb4a9b0b0fe5d6aa49f1056f566b3a63505333b7b182162f5282c859307` |
| `cpu-current-mob-early-egress/native-focal-fixed.log` | `fe091bc96b3814fa87fb64932c5b098c8cbe230f16c1cf541eb25eeb01b7a550` |
| `cpu-current-mob-early-egress/native-screen-fixed.log` | `532eda6439110f072c9fffe4407bf39058f957a79472f419bce91dcd6345fd48` |
