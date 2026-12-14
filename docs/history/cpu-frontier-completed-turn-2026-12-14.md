# Completed-turn gate for optional frontier plants

The [timing audit](cpu-frontier-opportunity-timing-2026-12-14.md)
found that the gained Reactive case finished a turn just before the
optional plant. The pilot checks consecutive three-update public pose
samples. It requires the projected escape direction to match the current
heading and have real forward displacement. Straight travel can qualify,
and perpendicular alignment during the interval is allowed. Both arms pay for the same observation
tracking and classification. Only the filtered arm applies the result.

| Case | Cost-only | Completed turn | Changed plant |
| --- | --- | --- | --- |
| Map 17, Two vs Standard62 | Draw | Draw | 4570 delayed to 4603 |
| Map 37, One vs Standard62 | Draw | Win | 1456 skipped |
| Map 37, Two vs Reactive | Win | Win | 1957 retained |

Every cost-only fingerprint matches the prior retreat-filter trial.
The gate rejects both originally regressed roots. The Map 37 Standard62
case returns to its plant-first fingerprint. The Map 17 case aligns East
33 updates later and plants in the same cell, retaining the draw and using
more work. The Reactive case retains its winning fingerprint. One of the
two known regressions persists, so the pilot stops at these six native
replays and plant-first remains the control.

## Reproduction

Apply the [completed-turn fixture](fixtures/retained-search-frontier-completed-turn.patch)
after the [frontier timing fixture](cpu-frontier-opportunity-timing-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and `cpu-experiments`.
Run `selected_frontier_completed_turn_pilot --ignored --nocapture` in the
server tests and `frontier_completed_turn` in the core tests. All six native
runs, four focused tests and 222 core experiment tests pass. The fixture
changes or adds eight files and preserves 2,922. Local evidence is under
`target/cpu-frontier-completed-turn/`.

| Local evidence | SHA-256 |
| --- | --- |
| `source-proof.json` | `e665013f4c1239b61a932e5116237817f03ba849aef2176569c609195017d04b` |
| `grenadiers-core-frontier-completed-turn-final` | `a50393ce6e4dc38ba1b6f620de13c8b1d75533dc6b2d17eca47d544d230ec407` |
| `grenadiers-server-frontier-completed-turn-final` | `a03a9660c7a9020966162dea79fe52a6bd6f3f8a0197481cf0e4c28038480ed9` |
| `build-final.jsonl` | `7ee14df45387f1523def12ea13603c7c3b7b41620ee40edca8dd87d45e578e68` |
| `native-final.log` | `cf006eef6338c7e88d1adf3f121f1606d546bbdda66f92560bca426e3f70dd55` |
| `core-focused-final.log` | `dbfd8f0dd46e27661bd4414a0b5f5eb8777f84d21cbd56b8da48158777e12b15` |
| `core-experimental-final.log` | `2f86d6594b5757a8bced284d79a6104b1ef7b727abf7ee9103474e5026247977` |
