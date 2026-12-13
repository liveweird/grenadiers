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

## The sideways candidates already pass the forecast

At execution 1273, all four roots pass the stationary displacement
check and both movement orders of the Continue forecast. They certify
through the same anchor retirement at tick 1480. Both opponents produce
identical candidate records.

| Root | Modeled final cell | Committed progress | Final approach score |
| --- | --- | ---: | ---: |
| North | `(3, 1)` | −179 | −192 |
| East | `(5, 1)` | −157 | −2240 |
| South | `(3, 1)` | −157 | −192 |
| West | `(1, 1)` | −157 | −2240 |

South, East and West have the same terminal, win, demolition and
upgrade scores in the evaluated branches. Final distance to the current
frontier decides between them. The first reversal at execution 1282
repeats the ranking. North, East and West each have 179 units of
committed progress, and the final distance favors North. South fails
the initial displacement check at the soft block.

Apply the [candidate observer delta](fixtures/retained-search-map17-lateral-candidates.patch)
after the stall observer. It reproduces four changes or additions
and leaves 2,835 files intact. Use the same offline release build and the
ignored test ending in `structural_stall_tests::selected_map_17_lateral_candidates`.
Both replays keep the saved fingerprints and stationary counts and pass
ordinary admission, exact shadow and Replay43. Local evidence is in
`target/cpu-map17-lateral-candidates/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `a655960b3acf0506dedc4e7f8836e9f842a0daa1a70aaeb039a6e5ee8f3481df` |
| Source proof | `cbc6ed2a79e98403e3b916445797bab161034c1ca1788dc958a5b3f93c17c9d8` |
| Candidate traces | `1488270e163f90d92c03d2bb374b2b89f89ada9ff1c7b25df173f73a5fe2d3f0` |
| Assessment | `b116760f05c0e1d2a1b811cdca0e70db6a3cdaafe6dc4764d262d63f1d08c293` |

## Native replay with the certified East recovery

At execution 1273 the probe selects the already-completed East candidate
once. It requires an ordinary completed choice, matching terminal,
win, demolition, upgrade and committed-progress scores, and a retained
movement-only continuation. Ordinary search work and model updates for
the decision are identical in the control and replay.

The queue admits East without a bomb at 1272. Search enters `(4, 1)`
at 1281. At observation 1284 the East renewal is still accepted, and
ordinary planning admits a West movement with a bomb request from the
new position. Search reaches `(1, 1)` at 1322 and begins an admitted
Stop after observation 1344. It remains alive there at anchor tick 1480.

| Opponent | Directional stationary updates | Physical bombs | Pickups | Cells visited after anchor |
| --- | ---: | ---: | ---: | ---: |
| Standard62 | 751 → 238 | 19 → 64 | 3 → 3 | 10 → 39 |
| Hard70 | 725 → 54 | 13 → 84 | 3 → 2 | 25 → 52 |

Both matches remain timeouts at 10,800 running updates, with fingerprints
`8cffdcfe512ee110` and `77976103425d73bd`. The new path enables an
earlier admitted bomb and broader native movement in both replays.

Apply the [exact replay delta](fixtures/retained-search-map17-lateral-recovery.patch)
after the candidate observer. It reproduces six changes or additions
and leaves 2,835 files intact. Use the same offline release build and the
ignored test ending in `lateral_recovery_tests::selected_map_17_east_lateral_recovery`.
Both replays pass exact pre-decision physics and admission checks,
ordinary queue drainage, exact shadow and Replay43. The off-scope
candidate audit and the focused Core score guard also pass. Local
evidence is in `target/cpu-map17-lateral-recovery/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `e5d6647fe39c21a53ed6af77949d74fa0afa0cfcdda68368e41abf75539f6f99` |
| Source proof | `0d6720841fc4b9f460e761ef343b426f45d1d9bb3952446a20241572da1a81ff` |
| Native traces | `bf37e77920f9767f19e640dda3599303cd07796b647cb159423be4023e1903be` |
| Assessment | `96dca77834929d6c3de9311fba33161eaee318622a21c20d119f9d8fc57f7249` |
