# Map-41 displacement guard survival replay

The [development comparison](cpu-move-progress-development-2026-12-12.md)
found one physical trajectory where the guard changed a timeout draw
into mutual elimination. This replay uses map 41, Search in seat Two
against Standard62, and simulation seed 101. The other seed label
reproduced the same trajectory in development.

## What changed

| Tick | Retained Search | Search with the guard |
| --- | --- | --- |
| 8937 observed | Requests East without a bomb | Requests North and a bomb with a bound west turn |
| 8938 physical | Remains at `(13824, 7079)` | Moves north 51 units and plants at column 13, row 6 |
| Result | Timeout, both alive at tick 10980 | Mutual elimination at tick 10000 |

These are the first differing proposals and physical steps. The first
bomb that differs is separate from the bomb that ends the round. The
decision trace at 8937 records the selected commands and their admissions.
Detailed candidate evaluation at that branch point remains unmeasured.

## Why Search stopped moving

At observed tick 9819, Search requested North and a straight plant,
with no bound escape continuation. The server accepted both. Search
planted bomb 36 at column 13, row 10 at physical tick 9820, and moved
north for the three updates granted by that command. Standard62 moved
one update south, then stopped.

At the next observation, Search's center was at `(13824, 10188)` in
row 9, and Standard62's was at `(13824, 11537)` in row 11. Both
footprints still overlapped the bomb tile by 268 and 47 units
respectively. The owned-bomb forecast's overlap checks require an
overlapping actor to be alone on the bomb footprint and have matching
grace. Two overlapping actors fail those checks. Search maps the invalid
observed hazards to `UnsupportedScene` before evaluating movement. The
last admitted input was a lease-expiry Stop recorded at tick 9822.

Search refused all 60 observations from 9822 through 9999, with no
movement proposal or renewal. Both actors stayed at those positions.
Bomb 36 was the only bomb that detonated at tick 10000. Its flames
covered column 13, rows 8–11, and both actors were eliminated on that
update.

The fresh plant's rollouts check rival overlap at the next publication for
their modeled movement hypotheses. Standard62's native stop left an
overlap those rollouts did not admit. The replay ties the observed
refusal to the supported-footprint boundary. Avoidability and the effect
of an alternative planting decision require a separate native test.

## Verification and reproduction

Materialize the seven-patch archived source in the
[development comparison](cpu-move-progress-development-2026-12-12.md#verification-and-reproduction)
at base `606cae9c2edea940b260d541197559b386d262a5`, then apply the
[map-41 observer delta](fixtures/retained-search-map41-survival.patch).
The delta reproduced five server harness files and left 2,807 archive
files unchanged. It retains both frozen controller modes.

Build the archive's release server test executable with `cpu-experiments`,
Rust 1.99.1 and the [offline build convention](cpu-earlier-movement-2026-12-06.md#reproduction).
Run the ignored test below with `--exact --ignored --nocapture --test-threads=1`.

```text
game::rooms::roster_owner::cpu_challenger::league::map41_survival_tests::selected_map_41_displacement_survival_replay
```

The trial records native steps, final bomb and flame state, Search
proposals with admission results, and accepted focal movement and
bomb inputs, including lease Stops. Both runs passed exact shadow and
Replay43. Their full reports match the archived reports after excluding
only the opt-in diagnostic tail and four elapsed-time fields.

Local evidence is in `target/cpu-map41-survival/`.

| Evidence | SHA-256 |
| --- | --- |
| Comparison scope | `85fc4e3e2a2e6176da62ec16aec8d30bb140c65f3ff29c8ebbdf3bc8f1cbec7d` |
| Server executable | `5d4dfadc63d38ff93c0f9affcf7939b013af65cd9f63530aff4a689b5d3f17bf` |
| Replay assessment | `23586f9830c6e1816b2fa711bc7ac3c08ad5d185f90b6bc8b339e61d359c511f` |
| Footprint and refusal assessment | `fdc8a52d1f00697b87b62f3b29f3372e3a637d922beadc189b0ef5c55ae38a30` |
