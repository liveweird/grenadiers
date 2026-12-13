# Map-41 chain exposure after a refused escape renewal

The [structural later-turn filter](cpu-frontier-late-turn-filters-2026-12-13.md)
changes a timeout into a mutual elimination on map 41, with Search in
seat Two against Reactive. The native replay uses simulation seed 101,
Search seed 47 and opponent seed 31. Both complete reports reproduce
their saved development results outside elapsed-time fields.

## The third bomb invalidates the wait

Search places bomb 66 at `(5, 3)` at tick 7345 and bomb 67 at `(6, 3)`
at 7366. It moves east with a bound continuation. The model predicts
that the first bomb will detonate the second at 7525. Search stops out
of that blast's reach at `(9612, 3584)`, in column 9, row 3.

At 7456 Reactive plants bomb 68 at `(7, 3)`. The continuation renewal at
observation 7458 completes no safe result for the retained Stop. It
refuses after 67 modeled updates. From observation 7461 through 7524
Search issues 22 unsupported-scene refusals with zero modeled updates.
The fresh owned-bomb forecast admits at most two observed bombs. It
rejects the new three-bomb scene before the search can evaluate an exit.

All three bombs detonate at 7525. The third bomb's range-two horizontal
blast reaches Search in column 9. Both actors die. The structural report
has fingerprint `9c1cb7db150dd081`. The side-exit control reaches a
timeout with both actors alive and fingerprint `42b6423811262c78`.

## Reproduction

Materialize the archive through the [filter comparison](cpu-frontier-late-turn-filters-2026-12-13.md#reproduction)
and apply the [chain observer delta](fixtures/retained-search-map41-late-chain.patch).
The delta changes or adds two files and leaves 2,830 intact.
Use the same offline release build and run
`game::rooms::roster_owner::cpu_challenger::league::map41_late_chain_tests::selected_map_41_late_chain_diagnosis`
with `--exact --ignored --nocapture --test-threads=1`. Both runs pass
exact shadow, Replay43, ordinary input and queue drainage. Local evidence
is in `target/cpu-map41-late-chain/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `c639d3c941377556b37f4ae198932ac2f70797f695e96dccd2faef942a991584` |
| Source proof | `e7eca97b8aa1b14c7dc3017803f8f85cf7fa25f1daad82e61478957fdf125aff` |
| Native traces | `3d9b3d22b5c34708cfd39a9c394431cdf32fa40f16f7a9fc666fcac63ab0a777` |
| Assessment | `9648e4466287752d242137a609781eb86f30099a5665e229f3c38d0bd988aff5` |
