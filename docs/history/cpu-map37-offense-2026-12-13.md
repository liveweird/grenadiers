# Map-37 pressure and the reached frontier

This native audit follows map 37, seat Two against Reactive, with
simulation seed 101 and controller seeds 47 and 31. It uses the two
contenders in the [same-binary development comparison](cpu-plant-first-hard70-2026-12-13.md).
Their result, physical fingerprint and all other report fields match the
saved cases outside four elapsed fields, the audit label and the added
decision diagnostics. Both use ordinary admissions and exact Replay43.

## Hard70 delivers the winning blast

Hard70 plants 20 bombs as it opens a route toward the rival. Its last
bomb, 31, is placed at `(5,1)` with range four at physical tick 9601.
Hard70 clears the blast in `(7,2)`. At tick 9781 the bomb is the sole
detonation, with no flame present on the previous update. Its new flame
covers `(2,1)` and eliminates Reactive there. Hard70 wins on update 9,601.

## Search cycles inside a single tile

Search places its eighth and last bomb at `(11,11)` on tick 1744. Both
actors survive to timeout. In the 241-update window ending at physical
tick 9781, Search stays in `(8,11)` with `x=8704` and `y=11660–11817`.
It admits 38 North, 38 South and five Stop commands. Reactive is still
alive near its opening corner.

The last 80 recipient observations contain zero bombs and flames. In
76 of them, Search has already reached its Frontier objective at `(8,11)`
and selects an ordinary North or South move. The fair view shows solid
walls at `(8,10)` and `(8,12)`, a soft block to the west and a clear
East tile `(9,11)` beside the soft block at `(9,10)`. The later decisions
repeat the vertical pattern. The available record establishes an
ineffective movement cycle. It leaves the score of the East candidate,
the first formation of the cycle and the result of an alternate command
to a further paired test.

## Reproduction

Materialize the [same-binary Hard70 comparison](cpu-plant-first-hard70-2026-12-13.md#reproduction)
and apply the [map-37 audit delta](fixtures/retained-search-map37-offense-audit.patch).
It changes or adds two files and preserves 2,849 files byte for byte.
Build the release server library tests with Rust 1.99.1 and `cpu-experiments`.
Resolve `selected_map37_seat_two_reactive_offense_audit` with `--list`
and pass `--exact --ignored --nocapture`. Local evidence is in
`target/cpu-map37-offense-audit/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-map37-offense-final` | `029898a79026e671ada7c1132f76b46c1e8998fa1f24259be4aa677f28191632` |
| `source-proof.json` | `48a2fcd727aeae32de45f93edb80a824dea856e242b5d5054fb33b50b89bb0f9` |
| `map37-offense-final-build.jsonl` | `849a3f4436c62a56a6886cb3adb4a5d83647c5d68568d6942727e772274eae33` |
| `map37-offense-final.log` | `9cfbb5eb7d27d1b7547d5b49191c878274a3e0b879d0c1db37fbb213c36fb046` |

## Why East loses the ordinary comparison

The next audit records every root at observations 10740 and 10743.
All four East branches complete at both decisions. East and the selected
vertical move tie on the first five score fields. The final safe-approach
term favors recentering in the current Frontier tile.

| Execution | Ordinary choice | Its safe approach | East safe approach | East x after 12 modeled updates |
| --- | --- | ---: | ---: | ---: |
| 10741 | South | −192 | −501 | 9205 |
| 10744 | North | −192 | −574 | 9278 |

East crosses into column 9 in the second 12-update model. An ordinary
input grants three updates, so the first pulse alone leaves the actor
in column 8. Each of the four straight plant roots is evaluated and
rejected for modeled damage at offset 180 in both decisions. No bent
plant completes. The next native test can evaluate repeated, fully
validated short East commands and then observe ordinary replanning.

Apply the [root ranking audit delta](fixtures/retained-search-map37-frontier-ranking.patch)
after the [pressure audit delta](fixtures/retained-search-map37-offense-audit.patch).
It changes or adds nine files and preserves 2,844 byte for byte. Build with
Rust 1.99.1 and `cpu-experiments`, resolve `selected_map37_frontier_ranking`
using `--list` and pass `--exact --ignored --nocapture`. The native full
report matches the saved pressure audit outside the four elapsed fields.
Exact shadow and Replay43 pass. Local evidence is in
`target/cpu-map37-frontier-ranking/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `1b6f49b5c63ae4a59867cb139aefef882d31b5d8802b3494986c1d266307b3e7` |
| Source proof | `d5e9598168dc519d368af79940fe390c516a3764f1e59cf512ac40f382ff7e26` |
| Cargo build | `644f52c9f9184f8cb0266b86bb18b40aee3b3bafbd1415541d4e8066ef88677b` |
| Native log | `73da7f707bce0f87ed10f6759d666a0ac9fcbf05ae7ecf41b0f48d962d365968` |
| Root comparison | `eff60775ac1de8d2cfa5ab3ab7a96db7884a86f4350415d4c3bfec0c7b9166b5` |
