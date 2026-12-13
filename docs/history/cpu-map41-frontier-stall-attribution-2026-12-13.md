# Tracing the remaining map 41 stalls to earlier decisions

The [reserve replay](cpu-recovery-return-reserve-2026-12-13.md) closes the
return-to-contact regression. Its 18 stationary updates exceed the
plant-first limit of six. The matched Frontier control has 28 stalls and
the plant-first control has five. All three use Map 41 Seat One against
Hard70 and the same stationary-update metric.

## The return guard cannot reach six on its own

The reserve replay has already counted 15 stationary updates at the point
where the East bend intervenes at 4123. Its guard first changes a real
movement input at 4159. Even eliminating every stationary update from
that guard decision onward would leave 15. The first five also occur in
the plant-first control, which uses the same opening movement.

| Reserve trial span | Count | Held direction | Also in plant-first |
| --- | ---: | --- | --- |
| 252–255 | 4 | East | Yes |
| 387 | 1 | North | Yes |
| 3040–3042 | 3 | East | |
| 3254–3255 | 2 | North | |
| 3467–3468 | 2 | East | |
| 4120–4122 | 3 | South | |
| 4191 | 1 | East | |
| 4952–4953 | 2 | West | |

## Accepted commands at the stalled positions

The first physical difference from plant-first is update 1594. The reserve
replay moves South without the ordinary plant, then reaches a different
sequence of bomb escapes. All eight stationary spans occur during accepted
retained movement. Each commanded direction leads into a visible wall or
soft block.

At executions 3040, 3253 and 3466, the controller accepts the last three
updates of a retained command without searching fresh roots. The original
command is blocked for three, two and two updates respectively. At 4120 it
renews South for all three blocked updates before the East bend intervenes.
The later 4189 and 4951 decisions enter optional planning and still renew
the retained command.

At update 3040, the existing passive recovery search completes North and
South routes from `(5, 5)` to `(5, 1)` and `(5, 7)`. Both movement orders
survive through the original retirement update 3205. Each route starts by
aligning toward the tile center. The passive search uses 36,658 of 65,536
units including the retained decision. The same probe finds no route that
leaves the tile at 4120. At 3253 and 3466 the retained hold still makes some
progress, so this full-stall probe does not enter alternative search.

## Restoring one ordinary Frontier plant at a time

The seven eligible decisions in the reserve trial occur in two bursts.
Each replay restores the original plant at just one of these decisions
and runs ordinary input admission for the rest of the match. The input and
physical traces first differ at the intended decision. Shadow and Replay43
remain exact in all seven cases.

| Restored plant updates | Direction and lane | Stalls | Outcome |
| --- | --- | ---: | --- |
| 1594, 1597, 1600, 1603 | South from `(1, 1)` toward `(1, 4)` | 13 each | Draw, 10,800 updates |
| 2290, 2293 | East from `(4, 3)` toward `(7, 3)` | 16 each | Draw, 10,800 updates |
| 2296 | East from `(4, 3)` toward `(7, 3)` | 6 | Loss, 6,625 updates |

The earlier choices change which later stall spans occur. All seven change
the trajectory enough that the fixed East bend never applies. The six-stall
loss fails the match outcome and duration checks. The best full-length run
still has 13 stalls, so none of these one-plant changes qualifies.

## Native early turns and a short planting delay

The native trial admits each modeled turn at update 3040. In both runs,
ordinary replanning accepts North plus Bomb at 3043. It projects one block
destroyed in each of six branches and a win in two branches. Both trials
then follow the same physical trajectory, first exit north into `(5, 4)`
at 3053, and finish the 10,800-update draw with 29 stalls. The South trial
never reaches its modeled refuge. The North trial reaches `(5, 1)` only
after the modeled retirement update, at 3599.

A second trial delays the optional plant search while the same escape is
revalidated, still progressing in both modeled movement orders, and on
its original tile. It checks a single three-update cadence and a window
of up to 18 updates. Every run keeps exact shadow and Replay43 and ends
in a 10,800-update draw.

| Early turn | Delay window | First new plant | First tile exit | Stalls |
| --- | ---: | ---: | --- | ---: |
| North | 3 updates | 3046 | `(5, 4)` at 3053 | 5 |
| North | 18 updates | 3055 | `(5, 4)` at 3053 | 7 |
| South | 3 updates | 3046 | `(5, 4)` at 3058 | 13 |
| South | 18 updates | 3055 | `(5, 6)` at 3053 | 13 |

The one-cadence North run reaches the six-stall benchmark. Its only
stalls are the same opening five as plant-first, and its fingerprint is
`e5bf931f51eab4c5`. Regular planning resumes at 3046, and the actor does
not reach the modeled `(5, 1)` refuge by 3205. The earlier intervention
changes the path enough to bypass the original 4123 East bend. The return
guard records no keeps. This is a fixed replay intervention at a known
contact with a revalidated route. A general policy still needs to decide
when delaying a productive plant is worthwhile.

The five-case reserve screen passes with the delay disabled. The repaired
Map 17 handoff passes with the delay scope enabled and inactive. It keeps
the plant at 2719 and the first tile exit at 2727 with identical admitted
inputs and physical trace.

## Reproduction

Start from the [five-case reserve archive](cpu-recovery-return-reserve-2026-12-13.md#reproduction).
Build the server library tests with Rust 1.99.1 and `cpu-experiments` after
applying the delta for the replay.

- Apply the [decision capture delta](fixtures/retained-search-return-stall-audit.patch).
  Run `selected_return_stall_audit --ignored --nocapture`. Local evidence is
  under `target/cpu-return-stall-audit/`.
- Apply the [passive alternatives delta](fixtures/retained-search-return-contact-options.patch).
  Run `selected_return_reserve_contact_options --ignored --nocapture`.
  Local evidence is under `target/cpu-return-contact-options/`.
- Apply the [Frontier omission delta](fixtures/retained-search-return-lane-isolation.patch).
  Run `selected_return_reserve_frontier_lane_isolations --ignored --nocapture`.
  Local evidence is under `target/cpu-return-lane-isolation/`.
- Apply the [native early-turn delta](fixtures/retained-search-return-early-contact-native.patch).
  Run `selected_return_reserve_early_contact_native --ignored --nocapture`.
  Local evidence is under `target/cpu-return-early-contact-native/`.
- After the native early-turn delta, apply the [plant delay delta](fixtures/retained-search-return-early-contact-delay.patch).
  Run `selected_return_reserve_early_contact_plant_delay --ignored --nocapture`.
  Local evidence is under `target/cpu-return-early-contact-delay/`.
- For the [repaired Map 17 reserve archive](cpu-recovery-return-reserve-2026-12-13.md#reproduction),
  apply the [handoff compatibility delta](fixtures/retained-search-return-contact-delay-map17.patch)
  and run `selected_return_reserve_contact_delay_map17_inactive --ignored --nocapture`.
  Local evidence is under `target/cpu-return-contact-delay-map17/`.

| Replay | Evidence | SHA-256 |
| --- | --- | --- |
| Attribution | `grenadiers-server-return-stall-audit-frozen` | `61c0c598554aeb039a5d9b2d703b76953cee8d80262e978d4876bfe540a4879f` |
| Attribution | `source-proof.json` | `2b870d1157eae664eb40148bb53940d39254e7ea1399e12020336631ed939851` |
| Attribution | `stall-audit.stdout` | `04be2f473406391ac1b49525a40214b769f7deeee45f0f6b3666282b42834c38` |
| Options | `grenadiers-server-return-contact-options-frozen` | `41bcd3586808aa4f8cabb4b7387f5a6c3bc85272b902439cfb94f63043ab19ae` |
| Options | `source-proof.json` | `25c2e965fcad30394bd078e93d70abca56e4fb0f4cc94eb9077690f788920438` |
| Options | `options.stdout` | `e81ec80edd442136a1876f0fb027749af6b10ff073ef526688ccbd24cbcda78b` |
| Omissions | `grenadiers-server-return-lane-isolation-pinned` | `3396be9e22b01f47e861be85efbc83cc0490b05bce4c4fb569e8722d133d7045` |
| Omissions | `source-proof.json` | `2f9cbf227bfe711f31204570157f043b453959c039c68248fea9f13e6e097f6e` |
| Omissions | `isolation-pinned.stdout` | `f11aef0f8cdfe2dc10269c9f9fb4781f925acb7039d03b9e26c6944473d4d7d3` |
| Early turns | `grenadiers-server-return-early-contact-final` | `085159fe26166fcde320317de5cef2381b063ad8250a64fa1a4074be60e2fa40` |
| Early turns | `source-proof.json` | `4ae68e04c535bb5ad6e213f154616561ba053f11ce6768615bc5756e43516528` |
| Early turns | `native-final.stdout` | `c8a2368ae1758948509152f5d59e02079d6d921249738abd08bc2667ea887744` |
| Plant delay | `grenadiers-server-return-early-contact-delay-pinned` | `b04ba09501159f9f0848e895bb9e1dd10b8ebe87756711e3d7985bb92515d433` |
| Plant delay | `source-proof.json` | `f7af48576705ea4945ec38cf08c4ead3303f369ed9ae5b489c64071b0bb7869c` |
| Plant delay | `delay-pinned.stdout` | `0b461a05abdb0a2385354d911541b10add957a7e3402d66eaedb62e971b93297` |
| Map 17 handoff | `grenadiers-server-return-contact-delay-map17-frozen` | `6ab5b627e5fb524b6c97699f7ac07634c29b3ce4690c20ac0175fe32c32f5088` |
| Map 17 handoff | `source-proof.json` | `9b554b20246e373b93596a7995596a58c811e2f5c06113e8771117ba9679053f` |
| Map 17 handoff | `map17-final.stdout` | `ea7349ad9112116da8cfd75988f5849c83a5f164e8d2e01d24a399e6bb947005` |
