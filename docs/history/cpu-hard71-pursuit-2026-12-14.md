# Hard71 pursuit departures across three board sizes

Hard71 starts from ordinary Hard70. When an approaching visible mob threatens
the current lane and ordinary movement would enter a dead end, it checks an
alternate path to a junction and an onward turn. The path uses public geometry
and current hazards. Each movement still uses the normal worker, pulse proof
and owner admission. A bounded record prevents repeating the same completed
detour while the contributing mob is still alive.

The three-board paired screen used one scripted human and three Hard CPUs,
with current items and hazards enabled. Accepted operation streams and final
physical state were exact in 68 of 72 pairs. All pairs reached a natural
result with exact shadow and accepted-input replay.

| Board and case | Native effect |
| --- | --- |
| 15×13 Map 67, bomb retreat | Seat Two takes the South then West route and wins instead of Seat Three. Both CPU seed labels reproduce the same physical case. |
| 11×9 Map 31, fixed idle | Seat Four takes the South corridor instead of entering the western dead end. It survives and wins a round the idle human previously won. |
| 13×11 Map 53, bomb retreat | Seat Two survives 120 additional updates. Seat Four wins both rounds. |

An earlier candidate diverted the storm-slowed Seat Three east on 11×9
Map 53. It remained in its original tile and died to the same pursuing
mob 40 updates earlier. The extra stopped-safety check rejects
that detour and restores the exact control trajectory, including the death
at 916 instead of 876.

Across the 72 pairs, total logical work rises from 660,873,044 to
662,893,322 units. Peak work remains 65,536 units per decision.
The screen measures specific pursuit changes under deterministic reference
inputs. Human difficulty and overall strength remain separate questions.

Use the `hard71_graph_` native tests and `replay44` server tests to reproduce
the focused cases. The older [graph experiment](cpu-current-mob-graph-egress-2026-12-14.md)
retains the original Map 67 investigation. Replay43 remains available for
the Hard70 control.
