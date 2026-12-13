# Delaying a plant while an adopted escape lines up

The [fixed Map 41 trial](cpu-map41-frontier-stall-attribution-2026-12-13.md)
reached five stalls by delaying an ordinary plant search at the first
renewal of an earlier North escape. This screen replaces that fixed delay
with an observation-based rule. The fixed North adoption remains the
oracle for the focused comparison. The wider cases use the controller's
ordinary recovery selection. Each case runs one experimental Search seat
against a reference controller.

## Eligibility

Remember the pose, direction, world, seat and exact retained plan when
Search first adopts a recovery around an observed bomb. At the first
renewal, the regular continuation code must have accepted the preceding
input and revalidated survival. Both modeled movement orders must predict
displacement on the renewed command.

Defer the optional ordinary plant search if the actor moved only across
the requested direction, stayed inside the original tile, and moved toward
its center without crossing it. Charge one work unit when omitting the
search. Consume the opportunity on that renewal. The first screen covers
recoveries anchored to the actor's own observed bomb. The rival-bomb
variant tracks the actor separately from the owner of the anchor bomb and
applies the same movement and renewal checks to either owner.

## Focused replays

The structural rule reproduces the fixed Map 41 five-stall result. At
3043, North is the renewed direction and the observed pose moves from
`(5824, 5632)` to `(5670, 5632)`. The rule defers exactly once. Ordinary
planning plants at 3046 and the actor exits north at 3053. Both the fixed
delay and the structural delay produce fingerprint `e5bf931f51eab4c5`,
exact replay and a 10,800-update timeout draw. With no delay, the same
fixed North adoption produces 29 stalls. The 18-stall East bend archive
is a separate matched control, without the early North adoption.

| Other focused replay | Stalls in both arms | Deferrals |
| --- | ---: | ---: |
| Map 41 Seat One, fixed East bend | 18 | 2 |
| Map 17 Seat One, timed West | 99 | 11 |
| Map 17 Seat Two, Frontier | 106 | 0 |
| Map 41 Seat One, Frontier | 28 | 0 |
| Map 41 Seat One, plant-first | 5 | 0 |

These five comparisons preserve the physical steps, admitted inputs and
match outcome. The repaired Map 17 comparison also preserves the full
trace and the North plant at 2719, tile exit at 2727 and East turn at 2737.
That first renewal had moved along North and therefore still searched for
a plant. The rule skips other searches in the same run without changing
what the bot does.

## Development screen

The baseline matches the archived Frontier-lane reports for all 96 cases
on fingerprint, outcome, duration, stationary metrics, bombs placed, and
focal controller work. Both arms use the same eight maps, two spawn seats,
two simulation streams, and opponents Hard70, Standard62 and Reactive.
All 192 runs finish with ordinary admission, exact shadow and Replay43.

| Focal policy | Wins / Draws / Losses | Points | Non-exempt stalls | Controllable updates | Controller work |
| --- | --- | ---: | ---: | ---: | ---: |
| Frontier lane | 26 / 68 / 2 | 60 | 8,586 | 933,796 | 6,156,827,278 |
| Frontier lane with own-bomb delay | 26 / 68 / 2 | 60 | 8,506 | 933,796 | 6,174,433,922 |

The rule defers 418 searches across 68 cases. It changes two physical
traces, both Map 17 Seat One against Reactive. The two seed labels share
the same trajectory. At 4063 the delay keeps South through alignment and
first changes the real input drained at 4062. Each case drops from 97 to
57 stalls and preserves the timeout draw. The new path uses 19,487,271
more controller work units per case. Across the whole screen, work rises
by 0.29% and stalls fall by 0.93%. No paired case exceeds the 20% stall
regression limit.

### Rival-bomb variant

Extending the same rule to rival-owned bombs also reproduces the Map 41
five-stall trace and keeps the repaired Map 17 handoff. Across the same 96
cases it defers 3,650 searches, 3,236 of them around rival bombs. It changes
16 physical traces and finishes with 28 wins, 62 draws and 6 losses for
59 points. All cases retain exact shadow and Replay43.

| Changed matchup, repeated under both seeds | Frontier outcome | Rival-bomb outcome |
| --- | --- | --- |
| Map 23 Seat One vs Standard62 | Draw at 10,800 | Win at 6,820 |
| Map 41 Seat Two vs Reactive | Draw at 10,800 | Loss at 10,243 |
| Map 43 Seat Two vs Hard70 | Draw at 10,800 | Loss at 6,085 |

The rival-bomb trial records 8,444 stalls in 915,298 controllable updates.
On Map 23 against Standard62, stalls rise from 159 in 10,800 updates to
193 in 6,820, exceeding the material stall-rate limit despite the win.
Keep the own-bomb rule as the better of these two development candidates.

The own-bomb rule stays even with the matched Frontier control. Against
archived Hard70 it gains 2.08 percentage points with a map-clustered 95%
interval of −4.09 to +8.26 points. This falls short of the five-point
promotion threshold, and the plant-first comparison still has zero losses.

## Reproduction

Build the server library tests with Rust 1.99.1 and `cpu-experiments` after
applying the matching fixture.

- Start from the [fixed plant delay archive](cpu-map41-frontier-stall-attribution-2026-12-13.md#reproduction)
  and apply the [alignment delay delta](fixtures/retained-search-alignment-delay.patch).
  Run `selected_alignment_delay --ignored --nocapture --test-threads=4`
  for the six focused pairs and eight development partitions. Core unit
  tests use the `alignment_delay::tests` filter. Local evidence is under
  `target/cpu-alignment-delay/`.
- Start from the [repaired Map 17 plant delay archive](cpu-map41-frontier-stall-attribution-2026-12-13.md#reproduction)
  and apply the [handoff delta](fixtures/retained-search-alignment-delay-map17.patch).
  Run `selected_alignment_delay_preserves_map17_handoff --ignored --nocapture`.
  Local evidence is under `target/cpu-alignment-delay-map17/`.
- After the primary alignment delay delta, apply the [rival-bomb delta](fixtures/retained-search-alignment-rival-delay.patch).
  Run the same nine selectors with `selected_alignment_delay`. Local evidence
  is under `target/cpu-alignment-rival-delay/`.
- After the Map 17 handoff delta, apply the [rival-bomb handoff delta](fixtures/retained-search-alignment-rival-map17.patch).
  Run `selected_alignment_delay_preserves_map17_handoff --ignored --nocapture`.
  Local evidence is under `target/cpu-alignment-rival-map17/`.

| Own-bomb evidence | Artifact | SHA-256 |
| --- | --- | --- |
| Primary | `grenadiers-server-alignment-delay-final` | `15896a15ae20cc88bd51720224959f8084032efbeecfd43949c88db8951ec4b8` |
| Primary | `source-proof.json` | `abb93b46af78221e624a783261db478f967570f89a0bf64b9613d0ae37c2d9b7` |
| Primary | `alignment-final.stdout` | `d62bc9d5d293add141a461e9685fcf02c5f7657984b370385d009a4fba81653f` |
| Primary | `matrix-report.json` | `441d8c97c073ef013d6ca5bd98b46781ae69d402e6a204f279e381f566d891a3` |
| Primary | `core-final.stdout` | `5b67a987e33e7207449f8ebf02203a50cfedc2b1097de3d843c82d273ecd1d07` |
| Handoff | `grenadiers-server-alignment-delay-map17-frozen` | `5f4d4e2d01eeb07241ba360a1a03ad52ba1ff9c763b59393fd5ecc730431d531` |
| Handoff | `source-proof.json` | `8742b70d1a3734a562106a014d1b8c4f3a9cff26690c5f2b61a872637c94ad6a` |
| Handoff | `alignment-map17-final.stdout` | `9bdaabb1870b56755c5df31e8a4d410f77db21591dcebb381d3eb5ab81dd7077` |

| Rival-bomb evidence | Artifact | SHA-256 |
| --- | --- | --- |
| Primary | `grenadiers-server-alignment-rival-delay-frozen` | `684d24beecd622bc3fc26fd7fbc214bd4f871992c00450d5cc3e239d81494d08` |
| Primary | `source-proof.json` | `f161766fed13773aaeefa94defa8e4bf5876edb0f8258ccebc5dd74a8cf62930` |
| Primary | `alignment-final.stdout` | `1a64b3c0bf0c71de02132f119f2dbb8e198990da09a73e82ab9b1838a3923d07` |
| Primary | `matrix-report.json` | `cf00c0335e6ffbcf70bf757b8a4750104a008d19f1b65003d132f9cd3d882a31` |
| Primary | `core-final.stdout` | `9b8ca895076badce269809d373704987e3fdd20fba5a12b8e54e97cb1c8cebb3` |
| Handoff | `grenadiers-server-alignment-rival-map17-frozen` | `171bc4889471d067140a9944cc4662ea26aa8c956a04fd16a5ce350147285fde` |
| Handoff | `source-proof.json` | `1d959ecb1b3c5a00d93271b8b92aa1883e411de9d9a26f355bb5cda3f47e2907` |
| Handoff | `alignment-rival-map17-final.stdout` | `e1b94cc09fdd5d3a8d26f9bbf24e9548d710adbb9e6b1e547f696993dce001b7` |
