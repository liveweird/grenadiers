# Map 41 loses its pursuit waypoint after a completed move

Released Hard72 takes South at 795 and West at 810 and 825 in the
[Map 41 Bomb Retreat case](cpu-hard72-corridor-2026-12-15.md).
The 825 plan targets column 7, row 7, with Mob 11 as the pursuer.
Seat Two finishes the West movement at `(8653,7680)` and the owner
accepts Stop at 837.

A timed bomb detonates at column 3, row 9 at 838. At 840 the validator
rejects the previous pulse. The first changed compatibility check is the
arena's soft blocks. Cells `(3,8)` and `(1,9)` are now open. The
visible bomb count also changes from one to zero. The normal authority reset
clears the active graph waypoint, so the next worker never checks it.

## Controlled continuation

The test restores the original waypoint, direction, pursuer, expiry and
progress checkpoint at 840. It obtains a new forecast and uses the ordinary
movement, contact, pit, rival and progress checks with the original start
window and work cap. West12 fails the pulse proof. West11 certifies an
endpoint of `(8295,7680)` with contact coverage through 868. The graph
proof spends 2,927 units and the whole decision spends 6,335.

Both arms accept West at 825 and Stop at 837. The trial then accepts a
certified West input at 840 in place of Stop. Seat Two reaches the
certified endpoint by 852, later resumes West and takes North at 900.
It reaches `(7680,6684)`, then stops until Mob 11 catches it at 994.
The released control dies at 965. Seat Two gains 29 alive updates and one
tile transition. Both rounds finish after 896 running updates with Seat
Three winning. Both retain exact shadow and replay.

The controlled result identifies a reachable turn after the invalidation.
The production question is whether a confirmed Stop can preserve the
public waypoint for fresh proof while the previous pulse and contact
authority are revoked. Measure the effect across multiple maps and keep
the later stop in the north lane as a separate outcome.

## Reproduction

Start from the v1.3.84 release tree and apply the
[controlled Map 41 fixture](fixtures/cpu-hard72-map41-after-exit.patch).
Run the release library test with Rust 1.100.1.

```sh
cargo +1.100.1 test --release --locked -p grenadiers-server --lib \
  game::rooms::roster_owner::hard72_stopped_corridor_tests::hard72_stopped_corridor_map41_completes_the_focal_route \
  -- --exact --nocapture
```

The case uses the 15×13 board, arena seed 41, simulation root 113, CPU
seed label 71 and the Bomb Retreat human script.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-hard72-map41-after-exit/native-map41-restored-shorter.log` | `a9004c3cc63760f8bc62d4428ad174d0821b8c982539286548749e1b20d2a7e8` |
| `cpu-hard72-map41-after-exit/map41-restored-shorter.patch` | `b954f1dbcbfbc8e95f9503e3b4486d205ca555a74fc14c681f9c746cc66f73e9` |
