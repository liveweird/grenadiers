# Search frontier bridge observation

This archive-only, opt-in diagnostic asks whether the ordinary Search frontier
target overlooks a single visible destructible block that directly separates the
current player's reachable floor component from the rival's component. It does
not alter a proposal, continuation, production work budget, or game state.

The diagnostic retains the own-origin terrain field already paid for by strategic
goal selection. After a successful, complete, unoccupied fresh `Frontier` pass,
it preflights a separately charged rival-origin field and a bounded four-neighbor
scan of visible blocks against the unused 65,536-unit decision allowance. A block
qualifies only when distinct adjacent open cells are reachable from opposite
components. Candidate ordering is total terrain cost, block cell, approach cell,
then rival-side cell. No rollout is added.

## Focused observation

The fixed map 11 seat Two and map 31 seat One cases both used simulation seed 101
against the authentic Reactive reference. The control and diagnostic runs had
identical decisions, admitted movement and bombs, controller work, physical
trajectory, result, exact shadow and Replay43. Both remained timeout draws.

| Arena | Ordinary passes inspected | Eligible frontier passes | Diagnostic work | Budget skips | Single-block offers |
| --- | ---: | ---: | ---: | ---: | ---: |
| 11 | 373 | 6 | 8,080 | 0 | 0 |
| 31 | 377 | 48 | 59,910 | 0 | 0 |

The physical fingerprints remained `cd538b88e80de304` and
`4d24da5592552420`. Thus these two cases contain no qualifying one-block bridge
at the observed eligible passes. This is not evidence that such opportunities are
universally absent, nor does it test routes requiring more than one soft block.

## Verification and reproduction

Focused release tests cover selection of a direct bridge over a nearer dead-end
block, rejection of two serial soft blocks as a one-block bridge, and preflight
rejection on insufficient residual work. Apply the
[zero-context delta](fixtures/retained-search-frontier-bridge.patch) after the
reactive-pressure-ranking stage, build with Rust 1.99.1 and `cpu-experiments`, and
run ignored selector `selected_frontier_bridge_diagnosis_maps_11_31`.
Immutable local evidence is under `target/cpu-frontier-bridge-diagnosis/`.

| Evidence | SHA-256 |
| --- | --- |
| Release server libtest | `61eddd993f0b702230030145e32d1a9903063fa5c66c71b3cf1ef5ec10574676` |
| Release core libtest | `57370f01c4eab514608c7819462a1322a21885b82c42b74813b7aa9f2243b654` |
| Maps 11/31 stdout | `f2f3d0ac5a89c925f666deb416ebe931b770a3e5fe41178249fdbbdd1b4d76da` |
| Final Cargo JSON | `6e350e0f71b6c4e77d80cd317f6cad4780f61f91d54691e077e66f20a8e0793e` |
| Source proof | `8c2bbb7e87f0d5fcdfac7161b86b807509b7d824bd8855a002f4050c23399a40` |
| Frozen delta | `0987147464a16308b51db01ab1e4a212413901c19ba16f82cd27fecdb4da7398` |
