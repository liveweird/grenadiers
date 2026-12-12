# Retained Search map-29 north and south replay

The [decision witness](cpu-map29-side-exit-decision-2026-12-12.md)
identified the same-plant south route that Search rejected at observed tick
8556. The [pickup replay](cpu-map29-pickup-provenance-2026-12-12.md)
confirmed the extra bomb credited to north. This replay measures the cost
and benefit of selecting that one south route in the native match.

## Result

| Measure | North control | South choice |
| --- | --- | --- |
| Round result | Hard70 win at tick 9007 | Timeout draw at tick 10980 |
| Search alive at the end | No | Yes |
| First extra bomb after the fork | Tick 8598 at column 7, row 2 | Tick 10937 at column 5, row 7 |
| Non-exempt stationary updates / controllable updates | 317 / 8,827 (3.59%) | 936 / 10,800 (8.67%) |
| Physical fingerprint | `15be4c82bdf5436c` | `0f01abee90134c18` |

South reached the junction at column 7, row 5 at tick 8618. It did not
exit laterally from that junction. Its actor stayed at `(7680, 5339)`
throughout ticks 8779–9429, then moved north and left column 7 at row 3
at tick 9551. At north's death tick, south was still alive at the junction.
The one choice improved the outcome against responsive Hard70 in this case
while substantially increasing stationary play.
The [stall observer](cpu-map29-south-stall-2026-12-12.md) traces the long hold
to a blocked east move that repeatedly outranked feasible north and south moves.

## Intervention

Both runs used map 29, simulation seed 101, Search in seat One with seed
47 and authentic Hard70 with seed 31. The native runs reconstructed the
same tick-8556 checkpoint before publication. Their full runtime
inspections, rolling physical fingerprint `97896404a32c0fc6` and 5,584
prefix schedule records matched.

The archive-only override selected the completed south program once
at execution tick 8557. It reused the existing continuation and preserved
the same-plant and win checks. Both runs placed bomb 38, owned by Search,
at column 6, row 3 with range three on that tick. The first native
divergence was movement at tick 8588. The rest of the match used normal
Search continuation handling and replanning, with Hard70 responding to
each trajectory. This probe bypassed the score comparison for one choice
on one development map. It establishes neither a general scoring change
nor a route that reduces stalls.

## Verification and reproduction

Apply the [side-exit fixture](fixtures/retained-search-side-exit.patch),
[decision observer](fixtures/retained-search-side-exit-decision.patch),
[pickup observer](fixtures/retained-search-map29-pickup-provenance.patch)
and [paired replay delta](fixtures/retained-search-map29-south-replay.patch)
to a clean archive of `606cae9c2edea940b260d541197559b386d262a5` in that
order. Each patch applies without fuzz. The paired replay delta reproduced
eight changed files and left 2,796 archive files identical.

Build the archive's release Core and server test libraries with
`cpu-experiments` and Rust 1.99.1 under the
[offline build convention](cpu-earlier-movement-2026-12-06.md#reproduction).
Run the server test below with `--exact --ignored --nocapture --test-threads=1`.

```text
game::rooms::roster_owner::cpu_challenger::league::south_replay_tests::selected_map_29_north_south_replay
```

The test emits each run's native step trace and full league report. The north
report matched the pickup replay, including all 5,886 schedule entries,
after excluding only the four elapsed-time fields. Both runs used ordinary
roster inputs, exact shadow and Replay43, and drained the input queue and
outstanding controllers. The paired test and 163 experimental Core tests passed.

Local evidence is in `target/cpu-map29-south-replay/`. The server executable
SHA-256 is `3cf822a5cb548ee8c8337cc13aeaab8f2e1a7d11a995585b560d4994cacc8b6e`.
The checked assessment SHA-256 is
`d243cff41260c3b428966a6c8fb3d9c7a5dd89f43ca8e90345a5eff23c828baf`.
