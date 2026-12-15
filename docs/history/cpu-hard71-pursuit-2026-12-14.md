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

## Release verification

The v1.3.83 source release tags `853b392064d35f2440724d2c1627642ecfbc3dba`.
Its Git tree matches the tested candidate `de0cdfbf04bd4496fef82fbe4d0e42c8744b844e`.
The promoted local Linux arm64 image is `grenadiers-app:v1.3.83` with image ID
`sha256:12bf87e72b0909862034a166ec4529846db705ef38f9c00e9888373daefb6d28`.
[GitHub source release](https://github.com/liveweird/grenadiers/releases/tag/v1.3.83)

- `scripts/gates.sh server-parallel` passed the 4,194,304 item configurations
  in 32 partitions per profile in debug, release and instrumented coverage.
  The configured 90% line floor passed. The separate Linux job passed its
  debug and release unit tests and doctests. [Linux job](https://github.com/liveweird/grenadiers/actions/runs/49220508807/job/151420812316)
- The repository, web, static E2E, dependency security and strict Kubernetes schema
  checks passed. The image passed the configured Trivy gate with zero fixable
  HIGH or CRITICAL findings.
- Isolated Compose passed all 28 real browser scenarios. Isolated OrbStack
  Kubernetes passed both browser smokes. Both ran the same tested image and
  passed health, readiness and a WebSocket upgrade.
