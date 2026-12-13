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

## Movement recovery at the first refusal

At execution tick 7462, a movement-only diagnostic still failed to build
a supported forecast. It spent 1,048 work units, ran zero modeled updates,
and reproduced the mutual elimination.

At execution tick 7459, the first refused Stop can reuse the renewal
forecast, which supports certified bomb-overlap grace. In one
decision the probe uses the existing planning allowance and the owned
recovery search to certify North. It adds 30,923 work units and 1,327
modeled updates. The modeled continuation has a retirement tick of 7666.

The ordinary input queue drains North at 7458. Search leaves `(9, 3)`
at 7471 and reaches `(9, 1)` before the chain at 7525. All three bombs
detonate on the same tick as the control. Reactive dies and Search wins
with fingerprint `4bb37a0d724d89b7` after 7,345 running updates.
The round ends at the chain, before the modeled retirement tick.

Apply the [recovery delta](fixtures/retained-search-map41-chain-recovery.patch)
after the observer delta and run the same release build with the test
`game::rooms::roster_owner::cpu_challenger::league::map41_late_chain_tests::selected_map_41_chain_recovery_probe`.
It checks the physical, admitted-input and scheduled prefixes. The
recovery also matches all 174 saved trace steps before the decision.
The ordinary diagnosis still reproduces both control reports with the
recovery disabled. Local evidence is in `target/cpu-map41-chain-recovery/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `d9a251d2d59dd89f22f2638005cc8e9b450e72a890597340bc68eb1637203be6` |
| Source proof | `aa1f7bb62d466f451ec49bea00b9f82e0da20d99ae2e8dee3009f81dbbc5f71f` |
| Earlier diagnostic | `5ecc3e50b9ec3b2abdab7bdc743793848506a4b251b6d820dfc93a67315c485b` |
| Recovery replay | `cbcf30e0f63c5cfc1befe38926a07ecca0486b3d299293b98e07a59847e13c68` |
| Assessment | `2ddf332731344732e3f11d82cda164e5aa1e50876190220bb345547d46294c8c` |
