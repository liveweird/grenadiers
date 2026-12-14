# Tracing the Map 23 loss after a later-fuse recovery

The [structural fuse screen](cpu-future-fuse-guard-2026-12-14.md)
turned the Map 23 Seat Two draw against Reactive into a loss.
The paired native trace follows the original fuses and the
later placement that ends the match.

At update 5833 the guard replaces the accepted Stop with East.
The ordinary escape retires at 5953. Reactive's first bomb
in `(7, 1)` detonates at 6010, leaving the control 57 updates
between retirement and detonation. The control is still in
`(7, 3)` at the earlier detonation at 5911. It is in `(11, 3)`
when the rival bomb explodes. The trial is in `(10, 3)` at
that explosion. Both survive both original bombs.

| Arm | First later Search placement | Result | Physical fingerprint |
| --- | --- | --- | --- |
| Control | `(9, 2)` at 6067 | Timeout draw | `b08a4322c751cf59` |
| Trial | `(8, 3)` at 6046 | Reactive win at 6100 running updates | `d76b47b2f0ee41d2` |

The trial dies in `(7, 2)` at physical update 6280. Reactive's
second range-2 bomb in `(7, 1)`, placed at 6100, is the sole
detonation on the elimination update. The trial's route through
the first fuses passes. The later loss follows the changed
trajectory and a different bomb. Use the time available after
escape retirement when deciding whether early recovery is urgent.

## Reproduction

Apply the [paired loss fixture](fixtures/retained-search-map23-future-fuse-loss.patch)
after the [structural guard fixture](cpu-future-fuse-guard-2026-12-14.md#reproduction).
Build the server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_map23_future_fuse_loss_trace --ignored --nocapture`.
All four native replays pass and the two seed labels match.
The fixture changes or adds two files and preserves 2,923.
Local evidence is under `target/cpu-map23-future-fuse-loss/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-map23-future-fuse-loss-preview` | `46f67d0aabcc15992ba158566dfebb08778afde53ac91b30c9b01f4e4dd20627` |
| `source-proof.json` | `4f3c967f42d9abbc0d083307c229acc9fd4584cd0f81fef231a4c18a9a577119` |
| `build-corrected.jsonl` | `76ee8fbe28acc4f3e691ddcd5aeeab86a9a84f1eabed4f89b76a63b928514833` |
| `native-preview.log` | `58a15eef9cea61eeca8700042e17add31c1a26f2ad9aba53b0307b4a3c191ba4` |
