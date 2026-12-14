# Terminal causes in the authentic Hard70 comparison

The [development comparison](cpu-plant-first-hard70-2026-12-13.md)
records ten losses for authentic Hard70. This native audit
captures both seed labels for each of the five distinct losing
trajectories using the original Hard70 worker and input path.

| Map, seat and reference | Terminal update | Eliminated tile | Same-step bomb owners and origins |
| --- | ---: | --- | --- |
| 11 One vs Hard70 | 7087 | `(6, 1)` | Rival `(7, 1)` |
| 11 One vs Standard62 | 6091 | `(6, 1)` | Rival `(7, 1)` |
| 37 Two vs Hard70 | 9742 | `(8, 5)` | Rival `(7, 5)` |
| 41 Two vs Reactive | 6706 | `(7, 2)` | Rival `(7, 1)` |
| 43 One vs Hard70 | 5011 | `(8, 1)` | Focal `(8, 1)` and rival `(9, 1)` |

In the first four cases, one rival bomb detonates on the
elimination update and the focal tile gains flame. Map 43
has two simultaneous detonations. The audit leaves attribution
between those two bombs open.

Hard70 repeatedly submits Stop late in all five cases. On
both Map 11 replays it starts with alternating East and Stop
after the rival plants in `(7, 1)`. The other three cases
admit Stop within three updates of the decisive placement and
admit no later directional movement. These are native input
records. A follow-up must check what routes were available
when each bomb first became visible.

## Reproduction

Apply the [Hard70 terminal audit fixture](fixtures/retained-search-hard70-terminal-losses.patch)
after the [frontier progress fixture](cpu-quiet-frontier-escape-2026-12-14.md#preserving-positive-movement-progress).
Build the server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_hard70_terminal_loss_audit --ignored --nocapture`.
All ten exact replays pass with matched seed-label pairs.
The fixture changes or adds two files and preserves 2,914.
Local evidence is under `target/cpu-hard70-terminal-losses/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-hard70-terminal-loss-preview` | `09bbdb3aa03d914dfe569a3e1587733e278315a9370515031a7b269213a53188` |
| `source-proof.json` | `981535a016775da10a531bb8cc9320e615796c8778c0af6badede04054fd238d` |
| `build-probe-2.jsonl` | `27e1b4920c161820395d3c4e4afa99401a4b24f33fecfcf4b70412fce9a205f3` |
| `preview.stdout` | `129f8874c092ca21c97dcf228826bcde905f7266ba47df3385b4311a9f1cb486` |
