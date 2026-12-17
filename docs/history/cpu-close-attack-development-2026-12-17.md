# Close attacks in frozen development replays

## Public observation census

The census used the [post-flame challenger](cpu-difficulty-challenger-follow-up-2026-12-17.md#post-flame-frontier-trial)
against Reactive on maps 11, 17, 29, 31, 41 and 43, with both physical
seats and one simulation label per seat. All 12 outcomes, durations
and physical fingerprints match the saved development comparison.
The tests retain exact shadow and accepted-input replay.

| Search planning observations across the 12 rounds | Count |
| --- | ---: |
| Visible living duel | 35,015 |
| Rival overlaps a standard blast from Search's current tile | 2,169 |
| Same geometry with a free slot and an unoccupied origin | 2,032 |
| Same conditions with no Bomb proposal | 2,024 |
| No Bomb proposal with no visible bombs, flames or oil | 1,505 |
| Same quiet scene with the origin safely away from a tile boundary for one update | 18 |

This is a current-board geometry count. The native placement tile can
depend on movement, and a rival can leave before detonation. These
counts include repeated observations within the same encounter.

## Map 17 against Reactive

At observation 8277, Search is in `(7,3)` with a range-two blast that
reaches part of the rival's footprint. The ordinary evaluator completes
all four modeled branches for both Move(East) and Plant(East). Their
scores match until the final approach term, which favors the move.
The paired trial selects the already evaluated plant, keeps East and
uses 43,838 of 65,536 work units for the complete decision.

Both native runs have identical accepted inputs and physical steps
through the observation at 8277. The trial adds one Bomb input and
places it in `(7,3)` at 8278. It detonates at 8458 and chains a second
Search bomb. Search survives through flame expiry at 8488. The rival
has already reached `(4,1)` at detonation in both runs and stays on the
same path until update 8491. Both matches time out at 10,800 updates.
Exact shadow and accepted-input replay pass. This was a safe plant
with no observed pressure on the rival while the bomb or its fire lasted.

## Map 29 against Hard70

At observation 10260 in the [saved attack-lane trace](cpu-map29-attack-lane-2026-12-14.md),
Search in `(9,5)` can reach the rival in `(8,5)` with range three. Search chooses
North without planting. All four straight plant roots physically model
a bomb, and each kills Search at the nominal detonation in the branch
where the rival continues without placing a bomb. The decision uses
39,503 of 65,536 units. The native control stays a draw. This closes
the four tested roots at that decision.

## Map 31 against Reactive

Map 31 Seat Two accounts for 1,454 quiet observations. At the first
traced decision, observation 6618, Search has six free slots and the
rival is directly north. All four ordinary plant roots reject on modeled
damage, and the decision has no completed candidate.

## Reproduction

Start from the [post-flame fixture](cpu-difficulty-challenger-follow-up-2026-12-17.md#reproduction)
and apply the [close-attack fixture](fixtures/retained-search-close-attack-development.patch)
with `git apply --unidiff-zero`. Run the six census selectors and the
native Map 17 pair with Rust 1.99.1 in the resulting source tree.

```sh
cargo test -p grenadiers-server --features cpu-experiments --lib \
  selected_close_attack_ -- --ignored --nocapture --test-threads=4
```

The [Map 29 record](cpu-map29-attack-lane-2026-12-14.md) has its own
frozen source and selector. The seven new selectors passed. Local output
`target/challenger-close-attack-census/final.log` has SHA-256
`6a9be2a8d757b3603314cae910fb0142d7723d9ff556f5a26ae33284144287f6`.
