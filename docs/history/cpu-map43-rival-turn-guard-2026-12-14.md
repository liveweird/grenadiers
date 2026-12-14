# Paying for the rival-turn safety check

The [Map 43 rival turn probe](cpu-map43-rival-turn-2026-12-14.md)
finds a public geometry counterfactual that kills Search in both
movement orders. This trial applies that check to qualifying vertical
straight plants during a duel with one visible foreign timed bomb.
It first completes the ordinary candidate, then spends at most half
the remaining budget, capped at 12,288 work units. It declines the
plant only when both revised movement orders forecast lethal damage
to Search.

## The incomplete fourth proof

On Map 43, Seat Two against Hard70, the extra check vetoes the plants
at 4060, 4066 and 4069. Search keeps its existing South escape. At
4072 it considers another North plant, this time at `(9, 8)`. The
first movement order proves death at the new bomb's detonation. The
second runs out of budget after 180 model updates, one update before
the check would simulate that detonation. The guard keeps the completed
ordinary plant when the added proof is inconclusive.

The admitted bomb kills Search at 4252. Both seed labels reproduce
the same loss `e826e541592952fb`, 12 updates later than the qualified
control. The guard spends 34,821 work units across the four checks.
Map 43 against Standard62 and Map 31 Seat One against Reactive keep
their earlier winning inputs and physical steps.

## Reusing the observed forecast

The fourth proof can use the scenario cache already populated during
the ordinary plant evaluation. The cache matches the complete placement
key. A missing entry still builds a forecast under the same proof work
limit. With that reuse both movement orders complete at 4072 in
8,458 work units. The guard vetoes all four plants using 32,544 total
work units.

Search later plants at `(9, 9)` at 4096 and dies at 4276. The loss
fingerprint is `0e92af3ed1f7fda9` in both seed labels. At this plant
the rival is West of the escape column and moving farther West. The
current check only models a turn when the rival is already heading
toward that column. The rival reverses East a few updates later in the
native replay. The next comparison needs to account for a short reversal
near a reachable junction while preserving the original work limit.

## Reproduction

Apply the [paid guard fixture](fixtures/retained-search-map43-rival-turn-guard.patch)
after the [rival turn probe](cpu-map43-rival-turn-2026-12-14.md#reproduction).
Then apply the [scenario cache fixture](fixtures/retained-search-map43-rival-turn-cache.patch)
for the second arm. Build the core and server library tests with Rust
1.99.1 and `cpu-experiments`. Run
`rival_turn_plant_guard_native --ignored --nocapture --test-threads=2`.
The cached stage pins both the fresh-cache control and the reuse trial,
including the admitted plant and the next lethal bomb in each.

Both cached-stage selectors and 203 core CPU experiment tests passed.
The fresh-cache stage also passed its native selector and 203 core
tests. All native cases reported exact replay and zero rejected inputs.
Each fixture changes or adds six files. Local
evidence is under `target/cpu-rival-turn-guard/` and
`target/cpu-rival-turn-cache/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-rival-turn-guard-pinned` | `9836e1cdf5ef08ce0f70fa023fe7fec73457331c61f2886d4e13bc8c9d0e9f0e` |
| Guard `source-proof.json` | `dd27aed6d6e8cce22bc01c1505142179274a553298a37aaaa0863ecf978bcb02` |
| Guard `pinned.stdout` | `3180389142cee1625a3d271aee6dffe7414173529eb9c9c10d2aa8991597e74a` |
| `grenadiers-server-rival-turn-cache-pinned` | `e55295539defeaa0da54031e7ae9a96c7b00139e6c374b9fba228bc76a3f6927` |
| Cache `source-proof.json` | `58fc2d0c7d0466704a3c553a7bb172c2c5e724b075111ae32ee7047638279170` |
| Cache `build-pinned.jsonl` | `a168a69f6ecdbc43428f82165923874cdda3169288c04f99fb253a2df6658733` |
| Cache `pinned.stdout` | `e0fb009fb4c9ab82e30327cba1492e944776322c6effcad65ae1e7a83578abb4` |
| Cache `core-pinned.stdout` | `197f3827eaf62c9c916a9444498330bf978a6501ad67144d9ada56a8ca85219d` |
