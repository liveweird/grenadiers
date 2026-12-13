# Native trial of the later map 17 escape

The [fixed recovery model](cpu-timed-west-contact-recovery-2026-12-13.md)
found a North-to-East route at the soft block in map 17, Seat One against
Hard70. The native comparison starts both arms with timed West enabled.
It applies the modeled alternative once at execution 2716, after an accepted
South continuation has stopped making progress. The two arms use the same
ordinary input admission, including Hard70's later decisions and bomb plants.

The model starts moving North, turns East at 2737, and checks survival through
2884. The native comparison measures when the actor first leaves tile `(1,4)`,
its survival, and the full-match result and stationary updates. The matched
baseline has 99 stationary updates. The earlier unmodified control has 82,
so the paired 20% limit for reconsidering timed West is 98 updates.

| Native result | Timed West baseline | Timed West with the later escape |
| --- | --- | --- |
| Physical fingerprint | `99dfb367a5118507` | `de242dfca7d94087` |
| First exit from `(1,4)` | 2886, into `(1,3)` | 2727, into `(1,3)` |
| Non-exempt stationary updates | 99 | 69 |
| Match result | 10,800-update timeout draw | 10,800-update timeout draw |
| Shadow and Replay43 | Exact | Exact |

The actor leaves the tile 159 updates earlier and survives through the
original retirement. The one replacement uses 44,106 of 65,536 work units
including ordinary renewal and revalidation. Both trajectories match through
the observation at 2715.

Search first admits North with the modeled recovery at 2716. At 2719,
ordinary Search places a new bomb in `(1,4)` and takes custody with a new
escape continuation. That continuation preserves the North-to-East turn at
2737, with its own end at 2779 and retirement at 2941. Ordinary accepted
renewals drive the rest of the route. The stationary count improves against
both the matched baseline and the earlier unmodified control.

## Reproduction

Apply the [native trial delta](fixtures/retained-search-timed-west-contact-native.patch)
after the [stall audit stage](cpu-timed-west-stalls-2026-12-13.md#reproduction).
It changes or adds seven files and preserves 2,860. Build the server library
tests with Rust 1.99.1 and `cpu-experiments`. Run
`selected_timed_west_contact_native --ignored --nocapture` for the native
trial and the inactive-scope control. Local evidence is under
`target/cpu-timed-west-contact-native/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-native-final` | `d9a064f8620e415f31c3c38909c2cd2409dda849e5316aecb697ea7b3def67d4` |
| `source-proof.json` | `d6651316f90ac55fb390e7ccf91e870aba2265cb754df64077e784da99b48597` |
| `build-final.jsonl` | `19509ca465429272a7fea3282a3a2f2c136e7500acdd737db408899c5e68c009` |
| `native-final.stdout` | `92dd8e14f3d71f16fc06877b3bf0d674c1099e08723daf6818290cb80647a2e2` |
