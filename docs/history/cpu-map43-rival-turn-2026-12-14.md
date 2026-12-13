# Testing a rival turn into Search's escape lane

On Map 43, Seat Two against Hard70, Search's range-four plant at `(9, 7)`
loses after Hard70 enters the same column. The six ordinary branches at
the plant predict that Search reaches `[9728, 2521]` in `(9, 2)`.
The [two plant omissions](cpu-map43-plant-hold-2026-12-14.md) postpone
the same self-bomb failure. This probe tests whether one rival turn
available from the public observation can invalidate the North exit.

## The additional branch

At update 4060, the latest rival observation is `[10908, 1536]`, heading
West. The board has a clear path to the junction at `(9, 1)` and a
South exit into column 9. Using the visible speed, turn tolerance and
the forecast's zero-residual starting assumption, the probe moves the
rival West for 18 updates, South for 60 and then stops. That turn is
earlier than the actual turn in the reference replay. It comes from
the board and observation, without reading any future rival input.

The two extra simulations keep Search's original 108-update North
escape and test both movement orders. In each, Search is at
`[9728, 4735]` in `(9, 4)` when its own bomb detonates at update 4240
and kills it. The simulations require 362 model updates and 8,434 work
units in total, including the geometry check and placement forecast.
Both seed labels reproduce the same results.

The probe runs with separate work, cache and diagnostics. The admitted
inputs, physical steps, ordinary controller work and loss fingerprint
`f6772ec8301fe6a1` remain identical. The hypothetical turn establishes
a concrete way to block the original refuge. A subsequent controller
trial needs to pay for this branch within its decision budget and find
another action when it refuses the plant.

## Reproduction

Apply the [rival turn fixture](fixtures/retained-search-map43-rival-turn.patch)
after the [remaining-route diagnostic](cpu-remaining-route-losses-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_map43_rival_turn_native_probe --ignored --nocapture`.
It pins the geometry, both simulated deaths, proof work and exact
unmodified control trajectory.

The focused selector and all 203 core CPU experiment tests passed. The
fixture changes or adds 12 files and preserves 2,876 files. Local evidence
is under `target/cpu-rival-turn-probe/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-rival-turn-pinned` | `b40204f8dd885e659687762debea6ae83d1fec5452cabb2c908d9df84fbc725a` |
| `source-proof.json` | `0f89c340e0bd1cd7b165344d9e7697ae5a70feaa4d42d6787acd33af5815853f` |
| `build-pinned.jsonl` | `63442b0b2e0a88279374bd896ec5c6bd193ead8a772a89c4e28b3a04154ba26f` |
| `pinned.stdout` | `0dacf78f674386326ae307d31bb7cd8bbe472e3a4f923bc62f4052fad5b25f22` |
| `core-pinned.stdout` | `14673456a549f9b22ed4bd8368d33631cb2e691898489135f6eb97bbc2071f03` |
