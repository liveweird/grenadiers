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

## Four checked commands open the East tile

One East command at execution 10744 moves Search within its current
tile. Ordinary replanning turns North at 10747 and the cycle returns.
The paired witness can instead sample up to four successive East
commands with ordinary three-update holds. Each uses the current fair
observation and a completed East candidate that preserves the ordinary
winner's first four tactical score fields. The window closes on exit,
missing evidence, an exhausted root pass or a superior ordinary action.

Search accepts East at executions 10744, 10747, 10750 and 10753. East
and the ordinary West candidate both complete at the last two decisions.
The North and South roots are attempted and incomplete, with work still
available for the comparison. Search enters `(9,11)` on native update
10754 and the witness retires at the next decision. Ordinary Search
plants bomb 16 on that tile on update 10756, reaches `(11,10)` and
survives detonation at 10936. It plants bomb 17 at 10969 and survives
to timeout. Both arms still draw. This establishes useful access in one
fixed match and leaves the reusable trigger for a development screen.

Apply the [native exit delta](fixtures/retained-search-map37-frontier-exit.patch)
after the [root ranking audit delta](fixtures/retained-search-map37-frontier-ranking.patch).
It changes or adds seven files and preserves 2,848 byte for byte. Build with
Rust 1.99.1 and `cpu-experiments`, resolve `selected_map37_frontier_exit_witness`
using `--list` and pass `--exact --ignored --nocapture`. Exact shadow,
Replay43 and drained queues pass in both arms. The inactive ranking test
reproduces its original report. Local evidence is in
`target/cpu-map37-frontier-exit-coverage/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `6e4d8ad2e8beb6129d7eba03c5db043fb3b23f4e45747099b9107e2ac291e3a0` |
| Source proof | `a1b396d6cce561c5319714de7e5b1b6829c35208f76c3d009fc95a8248f93306` |
| Cargo build | `c5f5cc0136def637f9579768c2d083a7d7b7c1eceb34c7357e2a7f7be1e9d26c` |
| Native exit log | `b7836920b7bdb95b7f5145c200f2dfb86851771b2cfe36b031e0cadb6f93d985` |
| Inactive ranking log | `66ba382a40803f52fa8c6822f7b34a8219ba5c0dfd8116fa7965237abf2b3843` |
