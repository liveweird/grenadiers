# Retained Search map-29 pickup provenance

The [side-exit decision](cpu-map29-side-exit-decision-2026-12-12.md) kept
north because its minimum projected upgrade count was one, versus zero for
south. At observed tick 8556, the only pickup visible to Search was an extra
bomb (`BombCapacity`) at column 7, row 2.

| Route | Modeled rival and movement orders | Credited gain per branch |
| --- | --- | --- |
| North | Continue and Counter, both movement orders | One extra bomb at tick 8598 |
| South | Continue and Counter, both movement orders | Zero |

All four north rollouts collected the visible item at position
`(7680, 3058)`, 11 ticks after turning north. Each branch credited that
collection in its returned score. In the native replay, Search entered
the same cell at the same tick and position. Its bomb capacity rose from
one to two, with blast range and movement speed holding steady.

The score difference came from a real, visible upgrade that the selected
route collected as forecast. The [paired native replay](cpu-map29-south-replay-2026-12-12.md)
measured the trade-off. Taking south deferred the extra bomb, turned the
loss into a timeout draw and increased stationary play.

## Verification and reproduction

Apply the [side-exit fixture](fixtures/retained-search-side-exit.patch), the
[decision observer](fixtures/retained-search-side-exit-decision.patch) and the
[pickup observer](fixtures/retained-search-map29-pickup-provenance.patch), in
order, to a clean archive of `606cae9c2edea940b260d541197559b386d262a5`.
All patches applied without fuzz. The pickup delta reproduced eight changed
files byte for byte and left 2,793 archive files unchanged.

Follow the [offline build convention](cpu-earlier-movement-2026-12-06.md#reproduction)
with Rust 1.99.1 and build both release test libraries with `cpu-experiments`.
Run the ignored `selected_map_29_side_exit_replacement_witness` by its
[full test name](cpu-map29-side-exit-decision-2026-12-12.md#verification).
It emits `GRENADIERS_CPU_MAP29_PICKUP_PROJECTION` for the eight modeled branches
and `GRENADIERS_CPU_MAP29_PICKUP_NATIVE` for physical ticks 8556–8779. Each
projected collection points to its entry in Search's recipient-visible
pickup list. The credit flag indicates whether the returned branch result
included the gain.

The replacement witness matched the previous run exactly. The full native
report, including all 5,886 schedule entries, matched after excluding only
the same four elapsed-time fields. The loss, 8,827 running updates and
fingerprint `15be4c82bdf5436c` reproduced with exact shadow and Replay43.
The native test and 160 release experimental Core tests passed.

Local evidence is in `target/cpu-map29-pickup-provenance/`. The server
executable SHA-256 is
`b145e68755b4811c2f0570b5e17a8d3bd3d27f206e81a05154b0d306e7184c82`.
The checked assessment SHA-256 is
`b9dfc6a486340193c969630f23c11c3453ff521116be4c6b1445f1c4d9072677`.
