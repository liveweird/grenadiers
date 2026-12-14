# Hard70's first response to an incoming Map 11 bomb

In both [Map 11 terminal losses](cpu-hard70-terminal-losses-2026-12-14.md),
Hard70 first plans with the incoming bomb five updates after
it was planted. The league observer captures the ordinary
queued basis and worker result before examining alternatives.

| Opponent | First planning observation | Incoming detonation | Native fingerprint |
| --- | ---: | ---: | --- |
| Hard70 | 6912 | 7087 | `cb23951e1fd09868` |
| Standard62 | 5916 | 6091 | `21264437d515b71b` |

Both bases see Hard70 at `[6050, 1536]`, its own range-2 bomb
in `(5, 3)`, and the rival's range-2 bomb in `(7, 1)`. The real
worker selects East, then admitted inputs alternate East and
Stop on the next five decision cadences.

Running the ordinary planner on a clone of each queued basis
reproduces East. It spends 65,457 and 65,456 work units,
respectively, and returns a three-update movement lease under
stationary-bomb assumptions. The projected pose enters `(6, 1)`
and the lease covers the first 20 updates after observation.
The incoming fuse expires 175 updates after observation. This
motivates checking a route through both visible fuses before
committing farther into the incoming blast column.

## Reproduction

Apply the [incoming basis fixture](fixtures/retained-search-map11-incoming-basis.patch)
after the [terminal audit fixture](cpu-hard70-terminal-losses-2026-12-14.md#reproduction).
Build the server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_map11_hard70_first_visible_incoming_bomb_basis --ignored --nocapture`.
Both archived terminal fingerprints and the admitted-input checks pass.
The fixture changes or adds four files and preserves 2,914.
Local evidence is under `target/cpu-map11-incoming-basis/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-map11-incoming-basis-pinned` | `5e43bc3a726bb069217e078f5056db7100e9f6fa0fdcf5a689919eef187f94ce` |
| `source-proof.json` | `f86198f5313e3795e8684dae031e4c42b919f9828ada6086ff6be06eaab6a6a5` |
| `build-pinned.jsonl` | `28daab6a2961ace549c89ebc5479e786ee55954b9c7a7c77afa7a203b1923ada` |
| `native-pinned.log` | `1a328b50cc13dfdcc2f2274bda75765d263a9306efa2c90034357ff1de091812` |
