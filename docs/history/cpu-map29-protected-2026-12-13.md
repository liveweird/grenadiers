# Native comparison of map-29 bomb refuges

The [combined displacement and rival-stop candidate](cpu-map41-rival-stop-2026-12-12.md)
loses to Hard70 and beats Reactive in seat One on map 29. Both native
replays use simulation seed 101, Search seed 47 and opponent seed 31.
Each reproduces its full saved report outside the diagnostic tail and
elapsed-time fields. The exact shadow, Replay43 and normal roster
admission checks pass.

## Escape geometry and outcomes

| Opponent | Native plant and escape | Terrain ahead of the refuge | Outcome |
| --- | --- | --- | --- |
| Hard70 | At 8557, plant at `(6, 3)`, move east and turn north at 8587. Reach `(7, 2)` by the end of the leg at 8617. | Walls flank the refuge. The next tile `(7, 1)` has soft blocks on both sides. | Loss at 9007, fingerprint `15be4c82bdf5436c` |
| Reactive | At 8434, plant at `(10, 3)`, move east and turn north at 8464. Reach `(11, 2)` by the end of the leg at 8494. | Walls flank the refuge. The next tile `(11, 1)` has an open east exit at `(12, 1)`. | Win at 9130, fingerprint `413fecd6f0132214` |

Hard70 Search collects the extra bomb in the north refuge at 8598. It
subsequently reaches `(7717, 2560)`, where the first of 65 strategic
refusals occurs at observation 8814. Hard70 plants bomb 39 at `(7, 3)`
at 8827 and eliminates Search when it detonates. Against Reactive,
Search leaves the refuge heading south at observation 8655. Its own
bomb 55 at `(10, 7)` eliminates Reactive at 9130.

The two cases supply a test for whether nearby terrain connectivity can
break a tie between safe escapes. The comparison observes different
opponents and match histories. It does not show that the blocked
junction caused the loss, that the winning route needed the open exit,
or that the modeled branches all reach the observed native endpoint.

## Reproduction

Materialize the archive through the
[map-17 native observer](cpu-frontier-map17-regressions-2026-12-13.md#reproduction),
then apply the [map-29 observer delta](fixtures/retained-search-map29-protected-observer.patch).
The delta changes one server test file and leaves 2,821 files intact.
Use the same offline release server build and run
`game::rooms::roster_owner::cpu_challenger::league::frontier_map17_native_tests::selected_map_29_protected_native_replays`
with `--exact --ignored --nocapture --test-threads=1`.
Local evidence is in `target/cpu-map29-protected/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `a21858524f835503542e518e968d6ffd1b7ffb224618b65d9d10d7e15a255327` |
| Native traces | `9c825e4577108892e3ece83209b9c5a0ccaa882520ed0e37fa236970cd80c384` |
| Assessment | `1b83258c40da96371cd3ee44e00b3d8e6872933cef8e04f331670cda6c78814d` |
| Source proof | `e10534d5d55956f16139491ddf5d591d98b98995006959898ce6838760708c17` |

## Replay with a preference for a side exit

The one-decision probe reused Search's existing two-cell terrain inspection
and fully modeled mirror route. The replacement requires an original arm
with no lateral exit and a blocked forward end, an alternate arm with a
lateral exit, and the same completed plant. It trades one minimum projected
upgrade only when terminal results, winning branches, demolition, committed
progress and final approach are preserved or improved. Evaluation shares
the existing 65,536-unit allowance. The terrain inspection uses the
recipient's visible terrain and blocks.

| Opponent | Decision evidence | Closed-loop result |
| --- | --- | --- |
| Hard70 | At 8557 the geometry check passes. The complete south route gives up one projected upgrade and improves final approach. Both win checks and committed progress are equal. | Search takes south and survives to timeout. Fingerprint `0efc3ffd2a204659`, 317 non-exempt stationary updates of 10,800. |
| Reactive | At 8434 the geometry check rejects the mirror. No alternate is evaluated and Search takes north. | Protected win at 9130, fingerprint `413fecd6f0132214`. |

Against Hard70 the initial search charges 48,764 units. The geometry
check and alternate charge another 8,801, for 57,565 units. The
[previous south replay](cpu-map29-move-progress-2026-12-12.md) with the
displacement guard has the same physical and accepted-input result.
Against Reactive the initial search charges 42,774 units and the rejected
geometry check adds 26. The two reports match their respective saved
south and north replays outside the aggregate focal work, timing and
observer tail. The terrain check establishes a local side exit and the
rollout verifies the modeled escape. Broader safety and score need a
development comparison.

Apply the [connectivity probe delta](fixtures/retained-search-map29-connectivity-probe.patch)
after the observer. It reproduces eight changes or additions and 2,816
unchanged files. Use the same offline release build and run
`game::rooms::roster_owner::cpu_challenger::league::fresh_bomb_connectivity_tests::selected_map_29_fresh_bomb_connectivity_probe`
with `--exact --ignored --nocapture --test-threads=1`. The focused Core
connectivity checks and independent static review passed.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `7cfaf9e77546f467f549e25cff3bb7eca19ebbbf29f3050c0e1eb5a10cf1c9f6` |
| Native comparison | `8787f0370a391193cf5b65eeecca7314f323d59719abd6c8580a66c60a5b2a92` |
| Source proof | `8e25387558acdb9879abe8e3a40fe979dabf6ce4b157011a8450f2c2ddf87465` |
