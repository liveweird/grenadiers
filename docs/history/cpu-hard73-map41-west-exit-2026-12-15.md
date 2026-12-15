# Map 41 reaches a different turn by continuing west

The released Hard73 bot reaches junction `(7,7)` after its
[waypoint recovery](cpu-hard73-retained-pursuit-2026-12-15.md).
At basis 900 Seat Two is at `(7733,7680)`, heading West. Ordinary
planning turns North. Visible Mob 11 is at `(9728,7680)`, heading
South, and Mob 10 is on row 5.

The controlled run keeps the released movement through Stop at 897
and selects a West waypoint at junction `(5,7)`. The current public
observation shows clear floor on that leg and open North and South
turns at the junction. Every issued lease passes the same forecast,
contact, pit, rival, progress and stopped-publication checks. The
experiment retains the existing planning cap and 120-update expiry.

| Worker basis | Native observation |
| --- | --- |
| 900 | Seat Two sets out West from x=7733. |
| 915–975 | Fresh West leases move the bot through x=7426, 7119, 6812, 6505 and 6198. |
| 990 | The bot reaches x=5891. The graph renewal refuses and ordinary West aligns it further. |
| 1002 | Ordinary planning turns North from x=5661 toward the corridor in column 5. |

The clearance of the West leg differs from the earlier North route
that stopped short of its next turn. The trial reaches 30 tile
transitions and 1,322 alive updates for Seat Two, up from 19 and 813
in the released control. The round lasts 1,323 updates instead of 896.
Seat Three wins both rounds. Shadow and Replay46 remain exact, and
the maximum decision work remains 65,536. The trace establishes the
refused renewal at 990 through the memory change. It does not isolate
the proof predicate that refused it.

This trial supplies a reachable alternative to evaluate using current
public pursuit geometry. The fixture selects that alternative at a
captured basis. A reusable policy would need to choose it from the
observation alone and preserve the other established trajectories.

## Reproduction

Apply the [controlled West fixture](fixtures/cpu-hard73-map41-west-exit.patch)
to the v1.3.85 tree. Run the exact release library test with Rust 1.100.1.

```sh
cargo +1.100.1 test --release --locked -p grenadiers-server --lib \
  game::rooms::roster_owner::hard73_retained_pursuit_tests::hard73_retained_pursuit_resumes_after_the_map41_invalidation \
  -- --exact --nocapture
```

The test uses arena seed 41, simulation root 113, CPU seed label 71,
the 15×13 board and the Bomb Retreat human script.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-hard73-map41-west-exit/native-map41-west-exit.log` | `187f8d33c8fd4215f473b5371b6e80af1f227a78ace0cb5e46abcc6b3f6edc8d` |
| `cpu-hard73-map41-west-exit/map41-west-exit-experiment.patch` | `74b442703c3fb4ff613d3fd78f5f4a5912adcbe6554c4ca17001dfe5e0b9e6e5` |
