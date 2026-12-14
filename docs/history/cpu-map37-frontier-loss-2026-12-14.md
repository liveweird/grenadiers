# Tracing the Hard70 win after the Map 37 frontier change

Both [frontier-escape screens](cpu-quiet-frontier-escape-2026-12-14.md)
lose a previously drawn Seat One match against Hard70.
This audit compares the two changed trajectories to the
combined control with both development seed labels.

Hard70 plants a range-three bomb in `(11, 9)` at physical
update 4825. Search is in `(11, 6)`. At observation 4827 both
bombs are visible. Search still renews North under the earlier
escape from its own bomb at `(12, 7)`. That plan's modeled
safety ends at update 4993. The known Hard70 fuse expires
12 updates later.

The North path ends against a soft block. Walls occupy both
side tiles. The retained plan admits Stop and still renews
through execution 4951. At 4954 the fresh planner tries South
and lateral alternatives and returns no completed candidate.
Search stays in place. Hard70's bomb detonates alone at
update 5005 and its new flame covers Search's footprint.
There is no active flame on the preceding update.

Both experimental arms reach the same death, with different
earlier trajectories. The combined control draws. The replay
identifies an early opportunity to check the retained route
against the later fuse while Search still has time to move.

## Reproduction

Apply the [frontier-loss fixture](fixtures/retained-search-map37-frontier-loss.patch)
after the [progress fixture](cpu-quiet-frontier-escape-2026-12-14.md#preserving-positive-movement-progress).
Build the server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_map37_seat_one_frontier_loss_native_audit --ignored --nocapture`.
All eight native replays pass, including read-only branch
traces of both structural seed runs. The fixture changes or
adds three files and preserves 2,914. Local evidence is under
`target/cpu-map37-frontier-loss/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-map37-frontier-loss-exact` | `62b3ceef86b27669e490809e0cc6339e5b619bec0d6a5707757f8ebb3686e361` |
| `source-proof.json` | `96105aa8291fbb4b59f69276d770035fad446c342281b756d69823d389897e80` |
| `build-exact.jsonl` | `6433b3a602cabc93ce9628cea1135cecddbab04489e501510a7c5b4772423d0a` |
| `exact.stdout` | `70be295ed9ee17a8fcbc67612c9679f55401aecb6dc29ca81ffafcb25180171d` |
