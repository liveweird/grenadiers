# Checking whether rivals can retreat from a planned blast

[Map 29's earlier attack](cpu-map29-earlier-firing-2026-12-18.md) exposed
a scoring error. All six ordinary branches predicted a win for Search.
After the actual placement, Standard62 reversed from South to North in
column seven and turned East at row one. It lived through detonation.

The opt-in development trial preserves the ordinary movement, placement
and escape proofs. For a completed plant that wins every ordinary branch,
it checks whether a rival currently threatened by the forecast can reach
a refuge by moving away and turning once. The existing model simulates
that route with both movement orders. A completed escape removes the
candidate's winning score priority. The normal score still accounts for
demolition, pickups and movement. Geometry, forecast lookup and the two
rollouts use the same charged decision allowance. A refused or incomplete
proof keeps the original score.

## Map 29 budget result

The derived route goes North to row one and East to `(8,1)`, matching
the first exit in Standard62's native dodge. After the six original branches,
the retreat check completes one movement order and exhausts its 13,600-unit
allowance during the other. The full decision charges 65,513 of 65,536
units. The candidate keeps its original score and the native input tapes,
physical fingerprint `d02210f9dec23cfb` and timeout match the control.
The shorter route stops at the first side tile. A longer second leg
also ran out of work with a 12,500-unit proof cap.

## Development screen

All 96 labels pass exact shadow execution and accepted-input replay.
The score remains 62 points (28 wins and 68 draws). Three physical
trajectories change, each represented by two labels. Map 41 Seat One still
draws against Hard70 and Standard62. Map 17 Seat Two still beats
Standard62. The Map 37 Stop-recovery win reproduces exactly.

The check considers 390 candidates, runs 38 retreat proofs and removes
win priority in 36. Two proofs exhaust their allowance. It charges
253,818 additional units for the checks. Total focal planning work falls
from 5,809,691,650 to 5,778,631,146 units (0.53%) across the changed
trajectories. Search places 24 more bombs and survives 20 additional
detonations across the labels. The experiment showed no scoring gain
and did not resolve the budget limit at the original Map 29 attack.
It remains a development fixture.

## Reproduction

Start from the [earlier Map 29 firing fixture](cpu-map29-earlier-firing-2026-12-18.md#reproduction).
Apply the [rival retreat fixture](fixtures/retained-search-rival-retreat.patch)
with `git apply --unidiff-zero`. Run with Rust 1.99.1 in the resulting
source tree.

```sh
cargo test -p grenadiers-server --features cpu-experiments --lib -- \
  selected_rival_retreat_ selected_map29_earlier_firing \
  --ignored --nocapture --test-threads=8
```

Ten selectors passed. Local evidence lives under
`target/challenger-rival-retreat/`.

| Evidence | SHA-256 |
| --- | --- |
| Native replays and development screen, `final.log` | `4ba2dd4e9d30a57fcfa79aab7146b9036c5e66fa0e27b21534510a8e15c02f6e` |
| Paired case comparison, `comparison.txt` | `99cfe4c2e7729cae8b513f74b929fa7d3806685d0776dc6cf2f1b12db313c464` |
