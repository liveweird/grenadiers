# Tracing the attack lane after the Map 29 escape

The [rechecked turn](cpu-map29-combat-route-2026-12-14.md)
leaves Search in the lower lane against Hard70. At execution
9406 it chooses a range-three bomb in `(8, 7)` and escapes
East then North. The hard wall at `(8, 6)` blocks its north ray.
The branch placements confirm that the bomb cannot hit the
rival's observed footprint. There is no modeled win or
demolition. The approved plant's ranking depends on the final
approach score after tying the ordinary East move on committed
progress.

The neighboring floor `(7, 7)` provides firing alignment.
The terrain estimate puts it 1,140 units from Search at this
observation. West gains 153 units in each of the sampled
Continue branches. Its ordinary forecast stops with part of
Search's footprint still in column seven. The first Counter
branch places a bomb at `(7, 6)` and rejects that endpoint
at detonation. The West move has no all-branch progress
result. East completes all four branches and gains 79 units
under the local distance metric.

The read-only comparison measures blast shape against the
rival's observed footprint and treats adjacent exit coverage
as unknown when the rival is off center. It skips coverage
once observed bombs make the scene occupied. At 10264 the
engine admits Stop and there is no tactical root trace. The
later actual chain at 10441 leaves both actors alive.

## Reproduction

Apply the [attack-lane fixture](fixtures/retained-search-map29-attack-lane.patch)
after the [rechecked route fixture](cpu-map29-combat-route-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_map29_attack_lane_native_diagnostic --ignored --nocapture`.
It pins the geometry, branch counts, checked work, occupied
checkpoints and exact control replay. Both seeds retain the
10,800-update draw `4598dfb3041b234b`. All 220 core CPU
experiment tests passed. The fixture changes or adds ten files
and preserves 2,903. Local evidence is under
`target/cpu-map29-attack-lane/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-core-map29-attack-lane-final` | `bd1fbd8682391e9b80953b13b675ebdbd719dcbdb840e22d8fe41279d59503a9` |
| `grenadiers-server-map29-attack-lane-final` | `bfc7bd223025b1714ea97d4e44638e135351f812504341159190f20e1a6dac43` |
| `source-proof.json` | `3123f5e5b9f6009a3df387d73b7c9960f0560dcf97e2301264890f7030a10434` |
| `build-final.jsonl` | `c0ed71e2588345fb1c815d44285ab56c6006ab12bfb08b0fd35911f6d117e10c` |
| `final.stdout` | `4a5a33043099c010617d34fca59f577688cd5f2524a9490656657b64186eeee3` |
| `core-final.stdout` | `ea062d460284fa1f677c988b9d841a6fb8ed7d6426a14f935e4580a0e0f5a8aa` |
