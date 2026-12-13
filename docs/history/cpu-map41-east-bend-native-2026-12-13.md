# Native outcome of the map 41 East bend

The [East bend model](cpu-map41-east-bend-2026-12-13.md) supplied a safe
North-to-East candidate for the retained South escape at execution 4123.
The native trial applies that candidate once through ordinary admission in
map 41, Seat One against Hard70. Both arms use the archived Frontier lane
preference. Their physical traces match through update 4122.

| Result | Matched control | East bend trial |
| --- | --- | --- |
| Physical fingerprint | `ce3eebcb170a6181` | `91a676a93e3df79f` |
| First exit from `(11,2)` | 4274 | 4136 |
| Non-exempt stationary updates | 28 | 46 |
| Match outcome | 10,800-update timeout draw | 10,800-update timeout draw |
| Shadow and Replay43 | Exact | Exact |

Search admits North at 4123, revalidates the adopted route around observed
bomb 38, and turns East at 4147 under ordinary renewal. The actor survives
through update 4279. The initial replacement and ordinary decision work use
34,761 of 65,536 units.

The earlier exit gains 138 updates locally. The match adds 18 stationary
updates overall and fails the matched progress check. It also exceeds the
six-update limit against the earlier plant-first control with five stalls.
Keep the control for development comparisons.

## Where the stalls move

The trial removes six South stationary updates at the original contact
from 4123 through 4128. It adds 24 South stationary updates at the same
position `(11776,2752)` from 4195 through 4218. Every other stationary update
matches by physical update, position and direction. The new span therefore
accounts for the entire increase after subtracting the original six updates.

## Reproduction

Apply the [native trial delta](fixtures/retained-search-map41-east-bend-native.patch)
after the [later contact stage](cpu-later-contact-recovery-2026-12-13.md#reproduction).
It changes or adds nine files and preserves 2,861. Build the server library
tests with Rust 1.99.1 and `cpu-experiments`. Run
`selected_map41_east_bend_native --ignored --nocapture` for the rejected
trial and the inactive plant-first control. Local evidence is under
`target/cpu-map41-east-bend-native/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-map41-east-native-frozen` | `e3da1860e38185d3a125f61a7e07b5b02f460e136db7ff065b4bf9532f261b84` |
| `source-proof.json` | `b61edd4fc678d7e617f8ea01b1b835c657f903e031fb285dcd4874c46c92dee5` |
| `build-final.jsonl` | `3db4c64fb506f97a0fc4aa4e48b71a201b940dc362f580057fdbed2c11df623b` |
| `native-final.stdout` | `b6048d514b5cef75f2f82028c153ee704c4375190ce56463af32ea0ef276f617` |
