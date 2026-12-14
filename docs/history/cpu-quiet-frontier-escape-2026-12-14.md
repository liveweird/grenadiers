# Screening a board-derived frontier escape

The [fixed Map 37 trial](cpu-map37-paid-frontier-plant-2026-12-14.md)
cleared a blocked passage and turned a draw into a win. In this
screen, Search identifies the geometry from public observations.
It must be at its frontier target, with an adjacent soft block
and only one traversable exit. A bomb candidate follows that
exit one tile past its range and must pass all four ordinary
forecasts, show useful demolition and bind an escape. The
completed movement stays available when the proof fails.

| Policy | Wins | Draws | Losses | Points out of 96 | Non-exempt stationary rate |
| --- | ---: | ---: | ---: | ---: | ---: |
| Combined escape control | 18 | 78 | 0 | 57 | 1.193% |
| Board-derived frontier escape | 20 | 74 | 2 | 57 | 1.221% |
| Plant-first control | 22 | 74 | 0 | 59 | 0.932% |

Eight trajectories change, all on Map 37. The two Seat Two
Reactive replicas win at 6,826 updates with fingerprint
`84be389c0e7b1cd9`. The two Seat One Hard70 replicas lose
at 4,825 updates with fingerprint `800d781351c9fa53`.
Seat One against Standard62 and Reactive still draws with
different trajectories. The other 88 physical fingerprints
match the combined control.

The losing Hard70 trajectory starts the new plant on a
decision whose completed ordinary move gains 154 units of
worst-case committed progress. The plant's retreat loses 154.
The winning Reactive trajectory changes a decision whose
ordinary move already loses 75 units. The new retreat loses
153 and enables demolition. The broad rule's extra win is
offset by the new loss. Keep the combined comparison arm.

## Reproduction

Apply the [frontier-escape fixture](fixtures/retained-search-quiet-frontier-escape.patch)
after the [paid Map 37 fixture](cpu-map37-paid-frontier-plant-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_quiet_frontier_escape_development --ignored --nocapture --test-threads=8`.
All eight native shards and 211 core CPU experiment tests pass,
along with the earlier exact Map 37 winner regression. There
are 12 qualified proofs, eight selections and zero exhaustions.
The fixture changes or adds eight files and preserves 2,907.
Local evidence is under `target/cpu-quiet-frontier-escape/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-core-quiet-frontier-preview` | `93cb262fb71c9230a327c21c23313e06ebbcaf45c73661144c37b9a572c13675` |
| `grenadiers-server-quiet-frontier-preview` | `5ea823baf51a464d2f37a334babe38540644376323616a43b4c03161bf307c4d` |
| `source-proof.json` | `6caaea021f208b608196835c2b3158a485f78666b685e9cea5ca636d76c03f35` |
| `build-probe.jsonl` | `b7920576c85df38f5f4f9ae56d9b6060e3deb96b0e2beddf43eb944494a5e3c6` |
| `development-preview.stdout` | `e4780b8e58e9adcdbb76d00634583011a0862036ea6f1132925c6a5d657e846e` |
| `development-summary-preview.json` | `fe5dcc07f0a6d39ef5e75e4ec938a3d83ab319d06b4c09cb71f87241a51c857c` |
| `core-preview.stdout` | `4ebbf5fadcf11fbb8af75a4f38c4d486a64a6f1bacc61d13d0be4d8739a0b0f2` |
| `exact-regression-preview.stdout` | `ac21e1ea80f94a4a7c0debc354e70644ac7f2b54f1c75d6491ebde421758d818` |

## Preserving positive movement progress

A second screen keeps the ordinary move when its worst-case
committed progress is positive and the completed plant moves
away from the target. It vetoes 18 plants, three in each of
the six Map 37 Seat One replicas. Each later selects a plant
and ends with the same result and stationary count as the first
screen. The two Seat Two wins keep their exact fingerprints.
The score remains 57 and the screen spends 97,818 additional
controller units. The progress check defers planting and leaves
the loss in place.

Apply the [progress fixture](fixtures/retained-search-quiet-frontier-progress.patch)
after the frontier-escape fixture above. It changes four files.
Run `selected_quiet_frontier_progress_development --ignored --nocapture --test-threads=8`.
All eight native shards and 211 core CPU experiment tests pass.
Local evidence is under `target/cpu-quiet-frontier-progress/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-core-quiet-frontier-progress-preview` | `2108df783e5f7382abec1d932a8a1730d2a24e0b499d66c37f30d319d74687e6` |
| `grenadiers-server-quiet-frontier-progress-preview` | `fa29b00af0c4114133593baec1975e7ff8d195769ac17b7de0fdf83baee3b2fa` |
| `source-proof.json` | `35d48df32ad08b6be077d8ad134402b0c3b6c8c58c1260499c6f6d2e83da6f46` |
| `build-probe.jsonl` | `c34e864cb4c1054a2ea4c01f827b50496f8596b3f82104e7e5a8f93e95cec238` |
| `development-preview.stdout` | `bf58aef61144cd08bcabb39fa2351d99bd51997254b7c1d0f90af9b167253218` |
| `development-summary-preview.json` | `bc1bfb6ba6ba547e6408adc43f3b14fd093d231b8e898a90532d25126d7ff7d0` |
| `core-preview.stdout` | `09e085f86119d00d8ef909073d28fc17bde191c2e2e30ce22ef39d75ff4f253d` |
