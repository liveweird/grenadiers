# Move before planting in the map 17 corridor

The [cycle audit](cpu-map17-frontier-cycle-2026-12-13.md) identified plants
whose only ranking advantage was the longer modeled approach. This fixed native
test starts before the westward pass on map 17, Seat One against Reactive. It
considers a completed West Move after ordinary arbitration while the view is
quiet, the Frontier remains `(3,1)`, and the block at `(3,2)` is still visible.
It preserves the ordinary decision when any guard fails.

The traces match through update 10677. At executions 10678 and 10681, the
witness admits West movement without planting. Both alternatives preserve the
first five score fields, each branch's modeled win outcome, and the same
three-update endpoint. The separate barrier check uses 62 work units at each
decision, and the totals remain within the existing decision cap. At execution
10684 ordinary Search chooses the West Move itself and the witness ends.

Both versions first enter `(3,1)` at update 10709. The control still has its
earlier bombs. On the quiet witness board, ordinary Search plants on `(3,1)`
at update 10711.
That bomb and the later bomb on `(4,1)` detonate together at 10891. The block
at `(3,2)` disappears, a new flame covers its tile, and the focal actor
survives until that flame clears at 10921. The block survives the original
run. Both matches end in a timeout draw, with 97 focal bomb placements in
each. The closest separation after the first changed decision is 15 tiles
with the witness and 17 in the control. This records one safe demolition
sequence on the observed trajectory.

## Verification and reproduction

Apply the [native witness delta](fixtures/retained-search-map17-frontier-lane.patch)
after the [map 17 cycle fixture](cpu-map17-frontier-cycle-2026-12-13.md#reproduction).
It changes or adds six files and preserves 2,848 files byte for byte. Build with
Rust 1.99.1 and `cpu-experiments`. Run `selected_map17_frontier --ignored --nocapture`.
Both release tests pass. Both matches preserve ordinary input admission and exact
shadow and Replay43. Local evidence is in `target/cpu-map17-frontier-lane/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-frontier-lane-final` | `73adaad82c97bffed4563ac8ee786bf7d8500189c196c657acd791e83d582a85` |
| `source-proof.json` | `16e5b12de9b6304838d88dcf777f0eb3e142e9577db492b333bf61b2943f8659` |
| `build-final.jsonl` | `0f492edb493f96ba1282ee54210c305c5c59c4ae54041b6f3aef39c57a8ea771` |
| `final.stdout` | `17b35301104dc41d4c39b7f3d289851159900a115613ae063031e09b0e47aa03` |
