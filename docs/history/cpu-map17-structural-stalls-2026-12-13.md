# Map-17 directional stalls with the structural filter

Four native replays compare the side-exit control with the
[optimized structural and chain recovery arm](cpu-frontier-late-turn-cost-2026-12-13.md#combined-with-guarded-chain-recovery).
Search is in seat One on map 17 with simulation seed 101 and controller
seeds 47 and 31. Every round reaches the 10,800-update timeout.

| Opponent | Control directional stationary updates | Structural directional stationary updates |
| --- | ---: | ---: |
| Standard62 | 440 | 751 |
| Hard70 | 464 | 725 |

The structural runs each spend 716 directional stationary updates in
column 3, row 1. Both controls spend 436 such updates in column 1,
row 3. The structural runs move out of the original frontier and later
enter a different within-tile cycle.

## The repeated north and south commands

At tick 1270, both opponents place bomb 9 at `(11, 10)`. Search is at
`(3584, 1525)` in column 3, row 1 when it observes the bomb. The tile to
the north is solid and the tile to the south is a soft block. The tiles
immediately east and west are open. The ordinary recovery targets the
current frontier tile and commands South at execution 1273.

Search reaches `(3584, 1728)`, where the south renewal refuses. A North
recovery reverses movement until Search reaches `(3584, 1344)` at the
solid wall. Another refusal restarts South. The same position, direction
and refusal sequence reproduces against both opponents. In the first
anchor window alone, 32 directional stationary updates occur between
1277 and 1458. The rest of the window includes repeated motion within
the same cell. The native witness motivates inspecting the certified
sideways candidates on that recovery decision.

## Reproduction

Materialize the archive through the combined structural and chain
screen and apply the [stall observer delta](fixtures/retained-search-structural-stall-regressions.patch).
It changes or adds two files and leaves 2,836 intact. Use the same
offline release build and run the ignored test ending in
`structural_stall_tests::selected_map_17_seat_one_structural_stall`.
All four replays pass ordinary admission, queue drainage, exact shadow
and Replay43. The independent assessment links every stationary update
to the native positions and the admitted command and reproduces the
saved fingerprints. Local evidence is in `target/cpu-structural-stall-regressions/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `c9bf708fc4e649b81737b7ceed1191770b98cb2426ab1bc0e2eb9ba493d3965d` |
| Source proof | `15d68303a966cababfa2ec2a915c7ac6c6ca98366bb2dc3bc1bdb3e1b6c5154a` |
| Native traces | `705dc1731e1468ea1ff59990299cf8df6a9c7fe29c2923829d4cc528dcd34721` |
| Assessment | `d87658a3a34e61ca7f4fa92113a3d1e8e1720fe4e75930591c5cb5fab2a51bad` |
