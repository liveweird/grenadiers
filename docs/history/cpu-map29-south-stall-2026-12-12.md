# Retained Search map-29 row-5 stall

The [paired replay](cpu-map29-south-replay-2026-12-12.md) gave Search the
south route once. It survived to a timeout draw against Hard70 and held
position `(7680, 5339)` from tick 8775 through 9429. The observer sampled
13 ordinary decisions around the stop, during the hold and at release.

## What held Search in place

At all nine sampled decisions during the hold, Search evaluated all
four straight moves and all four plant roots. It selected East and the
server accepted it, with zero displacement across the three committed
updates. Both adjacent cells in row 5 were open floor. Search faced north
and sat 293 units north of the row center, beyond the 256-unit turn assist.
The native engine and Search's model both block a perpendicular turn at
that offset.

| Straight move at observed tick 8775 | Modeled position after three updates | Worst committed progress | Final approach |
| --- | --- | ---: | ---: |
| North | `(7680, 5186)` | −153 | −5,413 |
| East | `(7680, 5339)` | 0 | −5,851 |
| South | `(7680, 5492)` | −153 | −6,465 |
| West | `(7680, 5339)` | 0 | −5,851 |

All four moves completed and tied on the first four score components.
Worst committed progress ranks before final approach. Staying in place
scored zero and outranked both vertical moves, which made negative progress
toward their modeled targets. East came before West in the tied root order.
The completed straight roots kept the approach-turn fallback from running,
so no recenter-and-turn candidate was evaluated. Each sampled plant root
failed a modeled blast check. The decision remained below its work limit
throughout the sampled hold.

## What broke the hold

At observed tick 9429, East, South and West failed against the modeled
Counter response. It placed a hypothetical range-four rival bomb at column
9, row 5 at execution tick 9430 and detonated it at tick 9610. There were
no visible bombs or flames at the decision. North was the only completed
candidate. The server accepted it and Search moved north by 51 units at
tick 9430. The fallback still was not called.

The observed failure is a straight-direction candidate that completes
without moving during its committed updates. This replay measures the
existing policy on the single south trajectory.
The [displacement experiment](cpu-map29-move-progress-2026-12-12.md)
rejects those stationary roots at this decision and preserves the draw.

## Verification and reproduction

Apply the [side-exit fixture](fixtures/retained-search-side-exit.patch),
[decision observer](fixtures/retained-search-side-exit-decision.patch),
[pickup observer](fixtures/retained-search-map29-pickup-provenance.patch),
[south replay](fixtures/retained-search-map29-south-replay.patch) and
[stall observer](fixtures/retained-search-map29-south-stall.patch), in
order, to a clean archive of `606cae9c2edea940b260d541197559b386d262a5`.
The observer delta reproduced nine changed files byte for byte and left
2,798 archive files unchanged.

Build the archive's release Core and server test libraries with
`cpu-experiments` and Rust 1.99.1 under the
[offline build convention](cpu-earlier-movement-2026-12-06.md#reproduction).
Run the server test below with `--exact --ignored --nocapture --test-threads=1`.

```text
game::rooms::roster_owner::cpu_challenger::league::south_stall_tests::selected_map_29_south_stall_observer
```

The test emits `GRENADIERS_CPU_MAP29_STALL_OBSERVATION` and
`GRENADIERS_CPU_MAP29_STALL_CANDIDATES` for the samples. The observation
records total Core work. The candidate trace records search-only work
after scene construction, 38–59 units lower across the samples. All 2,424 captured
native steps matched the saved south run exactly. The full report,
including all 7,200 schedule entries and fingerprint `0f01abee90134c18`,
matched after excluding only the four elapsed-time fields. Shadow and
Replay43 were exact. The native test and 165 experimental Core tests passed.

Local evidence is in `target/cpu-map29-south-stall/`. The server executable
SHA-256 is `43498a8415f7ee961e907b9133b63e1017e56c60f8c2f9b1b24aa4b39f9f5f40`.
The checked assessment SHA-256 is
`0d7727c6507176df1f20546f8d66625cedb88c3ab00d8580222773a5016db144`.
