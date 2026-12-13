# Why Search lost the two qualified-route matches

The [opening qualification guard](cpu-map29-route-guard-2026-12-13.md)
keeps the Map 29 and Map 31 wins against Reactive. It turns two other
plant-first draws into losses. This replay follows each loss from the
first changed input to the bomb that ends the match. Both simulation seed
labels reproduce each trajectory.

| Seat Two matchup | First differing input drains | First changed physical update | Plant-first result | Qualified route result |
| --- | ---: | ---: | --- | --- |
| Map 31 vs. Standard62 | 183 | 184 | Draw `cbb9d50ad9d72abd` | Loss `a8c6c0f4312cce90` |
| Map 43 vs. Hard70 | 1821 | 1822 | Draw `082684ee9a1962b4` | Loss `f6772ec8301fe6a1` |

The guard admits both openings at update 183. On Map 31 the ranked route
saves one of 11 soft block breaches and changes Search's first input from
West to North. On Map 43 it saves one of six breaches and first changes
North to East at the later frontier. The same Map 43 opening also turns
the draw against Standard62 into a win. The opening's demolition cost
cannot distinguish those two Map 43 outcomes.

## Map 31 abandons the modeled escape

At update 5734 Search plants a range-two bomb at `(10, 1)` and starts
East. All four initial rollout branches put Search at `[13812, 1536]`
in `(13, 1)` at the end of the modeled program. The selected straight
plant issues a three-update command and binds no escape continuation.

At 5737 Search sees the bomb and chooses a West recovery from
`[10894, 1536]`. It travels back across its own bomb and stops in
`(8, 1)` at 5785. Standard62 occupies `(7, 1)` and the two actors are exactly
640 units apart, the combined width of their footprints. Search stays
inside the blast through update 5914. The retained West renewal refuses
at 5788 after three model updates. None of the next 42 decisions
completes a movement program before Search's bomb detonates and kills it.

## Map 43 loses a retained escape

At 4060 Search plants a range-four bomb at `(9, 7)` and starts North.
It observes a rival bomb at `(11, 1)`. All six initial branches, including
both orders with a stationary rival, end with Search at `[9728, 2521]`
in `(9, 2)`. Search keeps the 108-update North program at 4063 and
renews it through 4096. Hard70 enters the same column at 4097, turning
South from row 1. At 4099 the retained North program refuses after 145
model updates with no completed candidate. Search is at `[9728, 6054]`
in `(9, 5)`. The visible open cells immediately around it are all in
column 9. Its subsequent 47 decisions find no completed program. It
stays there through its own detonation at 4240 and dies. Hard70 survives
in `(9, 2)`.

Map 31 first needs a test of retaining the escape that Search had
already modeled. Map 43 already retains its original escape. Its first
failed renewal coincides with Hard70 turning into the same lane, well
before physical contact. Test the plant decision and available refuges
before relaxing any late renewal check.

## Reproduction

Apply the [native diagnostics fixture](fixtures/retained-search-remaining-route-losses.patch)
after the [opening guard](cpu-map29-route-guard-2026-12-13.md#reproduction).
Build the server library tests with Rust 1.99.1 and `cpu-experiments`.
Run `selected_remaining_route_losses_native_diagnostic --ignored --nocapture`.
The selector pins both trajectories and their ordinary plant-first controls
under both seed labels. It checks shadow and accepted-input replay and
captures both actors' physical positions and Search's decisions through
each terminal fuse.

All eight native replays passed with exact shadow and accepted-input
replay and zero rejections. The fixture changes or adds four files and
preserves 2,881 files. Local evidence is under
`target/cpu-remaining-route-losses/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-remaining-route-pinned` | `1e1fd9e1bf07167457db369556ecb561fa9fc97509375d289b80e309d144b941` |
| `source-proof.json` | `3c1674ca5f9bf86a8c305d0528175e4f3cf15dd3690309da6413b7e6f24e4f79` |
| `build-fuse.jsonl` | `2902a048b7bb3cc23636f89ced360d514479ce5e7c3c28fbc450bed36bd38f60` |
| `pinned.stdout` | `a796a4d6cd21d63ec4c53d2f832d86e03647aa407857d62728795d163a6b1018` |
