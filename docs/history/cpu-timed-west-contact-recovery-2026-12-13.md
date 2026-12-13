# Recovery options at the later map 17 soft block

The [stall audit](cpu-timed-west-stalls-2026-12-13.md) traced an eight-update
South stall to an ordinary retained escape. This probe uses the same map 17
Seat One match against Hard70. It starts at the observation for execution
2716, after the actor has reached `(1536,4800)` and stopped moving against the
soft block at `(1,5)`.

The original escape changes to Stop at 2722 and retires at 2884. Bomb 21
at `(1,1)` is due at 2842. Rival bomb 20 at `(10,11)` is due at 2821.
An alternative must make physical progress and survive the modeled hazards
through the original retirement. The timed West replay with 99 stationary
updates is the matched baseline. The earlier unmodified control had 82.

The model starts from the fair observation and uses the existing recovery
simulator. It includes the two visible bombs, future flame intervals and
rival movement in both update orders. Future rival bomb placements require
a native comparison. This fixture has no environmental spawns or enabled
item drops.

## Straight movement at update 2716

| Move | Modeled outcome |
| --- | --- |
| Retain South | Both orders survive in the starting position. |
| Stop immediately | Both orders survive in the starting position. |
| North | Starts moving. The own-first rollout fails to survive the horizon. |
| East | Both orders finish at `(1728,4608)`, still in `(1,4)`. |
| South | The soft block prevents initial movement. |
| West | Both orders finish at `(1344,4608)`, still in `(1,4)`. |

East and West recenter the actor along the corridor before reaching the
walls on either side. The ordinary ranking prefers East among the completed
options. That movement stays within the starting tile.

## The North-to-East route

The longer route starts North at 2716 and turns East at 2737. In both
movement orders, it moves to `(1536,4621)` within three updates and is alive
at `(5824,3584)` in tile `(5,3)` at the end of update 2884. It preserves the
original projected terminal result and upgrades in both orders. The ordinary
ranking prefers the straight East move because the current frontier target
is the center of tile `(1,4)`. The bent route is the only one of the three
completed candidates to end outside that tile.

The original renewal spends 7,480 work units. The additional Stop and
alternative forecasts spend 43,259, for 50,739 of 65,536 combined. The
read-only probe preserves every physical step, accepted input and the
controller work of the timed West baseline. The North-to-East route is a
candidate for a native trial with ordinary admission and the Hard70 opponent.

## Reproduction

Apply the [recovery probe delta](fixtures/retained-search-timed-west-contact-recovery.patch)
after the [stall audit stage](cpu-timed-west-stalls-2026-12-13.md#reproduction).
It changes or adds eight files and preserves 2,859. Build the server library
tests with Rust 1.99.1 and `cpu-experiments`. Run
`selected_timed_west_contact_recovery_probe --ignored --nocapture`. The
earlier `selected_retained_contact_recovery_probe` also passes. Both
use ordinary admission, exact shadow and Replay43.

Local evidence is under `target/cpu-timed-west-contact-recovery/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-recovery-frozen` | `e88cbb01f98ad6ac6f2bcd6ef02ddd6455c702a1e8452140a5871e25fc71c027` |
| `source-proof.json` | `ac4526dcbc3557a423198b54dcefae904104772405936da55871337292343aa3` |
| `build-final.jsonl` | `c26b7200b98263a97982dca75cdffe9c3957cf8a6702c0608b52f4f6c3965386` |
| `probe-final.stdout` | `f31c8c121d5cbbb2ad6b300042b6221a448c4256a0b93c168a003479c3814825` |
| `legacy-probe.stdout` | `9c26b55d02ec098c95709f082d132e0365720ba1507bb397712d0b1d7cfd4448` |
