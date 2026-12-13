# Later-turn plants across the development league

The [exact later-turn replays](cpu-frontier-reversals-2026-12-13.md#closed-loop-replays-with-a-later-turn)
won two previously drawn matches. This screen applied the same geometry,
four fresh-board hypotheses, marginal demolition check, bound continuation
and score gate at every eligible decision. The comparison used the 96
frozen cases and the [56-point side-exit candidate](cpu-connectivity-development-2026-12-13.md).

| Policy | Wins | Draws | Losses | Score out of 96 |
| --- | ---: | ---: | ---: | ---: |
| Retained Search v1.3.55 | 10 | 84 | 2 | 52 |
| Side-exit candidate | 16 | 80 | 0 | 56 |
| Candidate with later-turn plants | 18 | 78 | 0 | 57 |

Ten draws become wins. Eight wins become timeouts. The wins from both
exact replays recur under both simulation labels. At map 31 and map 41,
Search in seat Two against Reactive changes from surviving a timeout to
dying in a mutual elimination, under both labels on each map. The map-29
Reactive win keeps its exact fingerprint. Map-41 seat Two against
Standard62 remains a timeout with Search alive on a different trajectory.
All 96 pairs reach natural results. There are 48 distinct physical
fingerprints in the late-turn arm and 46 in the control.

Search places 4,668 bombs and collects 386 upgrades, up from 1,678 and
170. Non-exempt stationary time falls from 23,682 of 995,866 updates
(2.38%) to 11,916 of 947,596 (1.26%). Both map-17 Reactive cases cross
the 20% relative stationary regression threshold, under both seed labels.
The 57-point score gives a 5.21-percentage-point gain over retained Search.
The map-clustered 95% interval of 0.00 to 9.38 points includes zero, and
the survival regressions leave the wider rule ineligible for promotion.

The extension enters 74,744 times after a completed ordinary choice.
Of those calls, 27,776 pass the initial eligibility checks and 130
generate a later-turn program. Evaluation completes and selects 120.
The extension charges 2,709,482 units, including rejected attempts.
The 28 reports with zero selections match the control outside elapsed
fields and exactly that case's measured additional Search work.

## Reproduction

Materialize the archive through the
[two later-turn replays](cpu-frontier-reversals-2026-12-13.md#closed-loop-replays-with-a-later-turn)
and apply the [development mode delta](fixtures/retained-search-frontier-late-turn-development.patch).
The delta reproduces four changes or additions and 2,825 unchanged files.
Use the same offline release server build and run each ignored test ending
in `frontier_late_turn_development_tests::selected_frontier_late_turn_development_map_<seed>`
with `--exact --ignored --nocapture --test-threads=1`. Seeds are 11, 17, 23,
29, 31, 37, 41 and 43. All eight partitions pass the normal shadow,
Replay43 and admission checks. The original two-case later-turn test and
map-29 side-exit test pass in the same build. Independent static review
verified the mode, counter and work-budget boundaries. Local evidence is
in `target/cpu-frontier-late-turn-development/`.

| Evidence | SHA-256 |
| --- | --- |
| Frozen comparison scope | `1581ca306c0242f7e82de265116207b895cf21b31fd16adb3404a20eae24e0a9` |
| Server executable | `4ef56bd7f663b826ded6bf628211789a44515fe0c0c7c395223b0240f4cac11b` |
| Source proof | `4562116f227ce99427007d6691488912c948d2bafcbcc724234d791a1bda8e3b` |
| Raw reports | `44c43e715f8200209efea70b625f1db44f3db8f9ada9975a9a2dca015786a9f5` |
| Assessment | `c74edffa12a1de4657ad0bdb559d7259d897cef3a312f1619da4dce74ce35c23` |

## First choices in the gains and regressions

The observer reproduces ten control and treatment pairs with simulation
seed 101. Physics, admitted Search inputs and publication schedules match
before each first intervention. All 20 reports match their saved
development results outside elapsed-time fields. In all ten treatments
the tested bomb is placed, the planned turn is admitted and Search
survives to the continuation retirement.

| Case | First plant | Updates on its frontier tile | Result change |
| --- | ---: | ---: | --- |
| Map 17, seat Two vs Standard62 | 418 | 181 | Draw to win |
| Map 17, seat Two vs Hard70 | 418 | 181 | Win to timeout |
| Map 17, seat One vs Reactive | 415 | 179 | More stationary time |
| Map 17, seat Two vs Reactive | 415 | 178 | More stationary time |
| Map 23, seat Two vs Standard62 | 1000 | 280 | Win to timeout |
| Map 31, seat One vs Hard70 | 868 | 260 | Draw to win |
| Map 31, seat Two vs Reactive | 649 | 164 | Mutual elimination |
| Map 41, seat Two vs Reactive | 415 | 172 | Mutual elimination |
| Map 43, seat One vs Hard70 | 1111 | 160 | Win to timeout |
| Map 43, seat One vs Standard62 | 1111 | 160 | Win to timeout |

The two map-17 seat-Two choices have identical observed route, tile
residence, rival pose in the captured frame, score vectors, marginal
demolition and work. These measurements give the same answer for a win
and a regression. The map-43 plants credit one marginal demolition in
their weakest branch, and the map-31 Reactive plant gives up committed
progress. The two mutual eliminations occur much later, on map 31 at
8323 after a rival blast and on map 41 at 7525 after a three-bomb chain.

Apply the [first-choice observer delta](fixtures/retained-search-frontier-late-trigger.patch)
after the development mode delta. It reproduces three changes or additions
and 2,827 unchanged files. Use the same offline release build and run
`game::rooms::roster_owner::cpu_challenger::league::frontier_late_turn_trigger_tests::selected_late_turn_trigger_native_cases`
with `--exact --ignored --nocapture --test-threads=1`. Local evidence is
in `target/cpu-frontier-late-trigger/`.

| Evidence | SHA-256 |
| --- | --- |
| Frozen comparison scope | `7893a8c992ddd77a3a4c547f85e85736587f9b771c3b031b6497d4734f182158` |
| Server executable | `b4c0f814ea1df632fe6fe7eb93c0243f6ff126a85e67829027ef9dc412c1a71e` |
| Source proof | `c8b5e6adddd7b9098c131b9d5b673b39f251b2de7b3736a71764b0eb7789e2d9` |
| Raw reports | `2ca836b92ddd52a7e783d139083a581692f9d3de8258628b8178740884e1c22a` |
| Assessment | `79716f038f1dbab2aa516a76f7f74ca5bcba9a89f9ac50af81585a69763072fb` |

## Identical fair inputs before the map-17 choice

The paired observer compares Search's complete recipient observations
and bounded accepted-input history at every publication from tick 180
through tick 417. All 80 observations and histories match between the
map-17 seat-Two Standard62 and Hard70 controls, including actor abilities
at the last publication. Both use the same focal seed. The two later-turn
replays therefore offer the same information for their initial choice.
Different results emerge as the responsive opponents play out the match.

Apply the [fair-observation delta](fixtures/retained-search-map17-fair-observation.patch)
after the first-choice observer. It reproduces three changes or additions
and 2,828 unchanged files. Use the same offline release build and run
`game::rooms::roster_owner::cpu_challenger::league::map17_fair_observation_tests::selected_map_17_fair_observation_comparison`
with `--exact --ignored --nocapture --test-threads=1`.
Both full reports match their saved development controls outside timing.
Local evidence is in `target/cpu-map17-fair-observation/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `fc110cb86584f223ccf0d7f6149c01d4f10f0d4ea9b58a3a493ec5276cdab305` |
| Source proof | `2328b0ac5d34709f19fa0bc080bc4b06448e8d293b9cad63274b462c213701f5` |
| Raw reports | `b456931a4a1a333a1b8cd123f73400e7c87a8ddd129bbba9a7d110a2f11383c9` |
| Assessment | `517f0c74707f576cfaa0ee04de692272122c2315f633288cdc87ad94c4ccd3e2` |

## Different responses after the map-17 escape

Both structural matches receive identical fair observations through tick
1605. At 1608 the opponent's position and heading first differ. Search's
proposal and accepted history still match. The first different proposal
occurs at observation 1794, after arena, actors and flames diverge. The
Hard70 arena still has blocks at `(5, 2)` and `(6, 1)` that are gone in
the Standard62 match. Search moves east in both and plants only against
Hard70. The accepted histories first differ at 1797.

Both structural replays plant bombs 13 and 14 at ticks 1582 and 1600.
They detonate in one chain at 1762, with Search at `(9, 11)` and the
opponent far from the blast. The visible block count stays at 61 and
Search collects zero pickups across these bomb lifecycles in both games.

| Replay | Terminal tick | Result | Final detonation |
| --- | ---: | --- | --- |
| Side-exit control vs Hard70 | 9559 | Search wins | Search bomb 33 |
| Structural vs Hard70 | 10980 | Timeout with both alive | None that tick |
| Structural vs Standard62 | 10771 | Search wins | Standard62 bomb 77 |

Search places 6, 81 and 57 bombs respectively. The two winning sequences
end with different bomb owners. The common early chain and starting
escape match across the two structural opponents.

Materialize the archive through the [exact map-41 recovery](cpu-map41-late-chain-2026-12-13.md#movement-recovery-at-the-first-refusal)
and apply the [post-escape observer delta](fixtures/retained-search-map17-post-escape.patch).
It reproduces three changes or additions and 2,831 unchanged files.
Run the same offline release build and the ignored test ending in
`map17_post_escape_tests::selected_map_17_post_escape_chronology`.
All three runs pass exact shadow, Replay43, ordinary input and queue
drainage. The final trace reproduces the saved fingerprints and focal
counters. The earlier capture with full reports matches the saved
league reports outside elapsed fields. Local evidence is in
`target/cpu-map17-post-escape/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `ac5aea363743b7611998604037932f30f18e2149e1a8f24b31528bb61eee0b7e` |
| Source proof | `82b3851d7b3640fc37a9fa7b44d3dcfd3c804d315cdbd2a927f059642d44260d` |
| Earlier full reports | `b25ba7b205d28d5571f404c133399bfa419ac88f5607a6c596b158ff1287448f` |
| Final chronology | `f983ff5fb2c50bea6b48a2334928f3d2b0fea299d6834a5c90e2dcccc2e522c1` |
| Assessment | `e73767d91d59b280286846cc967620f747d2c083f0a2981480953f471538442e` |

## Candidate checks around the map-17 divergence

The observer inspects 16 decisions against Hard70 and eight against
Standard62. At execution 1582, West with and without a bomb both predict
two winning branches and zero marginal demolitions or upgrades. The
plant wins on modeled final approach. At 1600 the retained West command
renews successfully. A new West plant replaces it after completing all
six occupied-board branches, with zero marginal demolitions or upgrades.
The two treatments take the same course through this chain.

At execution 1795, the Hard70 match has a completed eastward plant with
two marginal demolitions in each of four branches. Those demolitions
decide the comparison with the completed eastward move. In the Standard62
match, five completed eastward plant branches also credit two marginal
demolitions each. The sixth hits the work allowance at 65,499 units spent
and the planner chooses a movement-only recovery. All decisions use the
same 65,536-unit ceiling. The trace establishes the reason for the first
different choices. Both earlier bomb placements are shared, and the
available later actions supply no witnessed route to restore the Hard70
win while preserving the Standard62 result.

Apply the [candidate observer delta](fixtures/retained-search-map17-later-decisions.patch)
after the post-escape delta. It reproduces six changes or additions
and leaves 2,829 files intact. Run the same offline release build and the
ignored test ending in
`map17_later_decision_tests::selected_map_17_later_decision_candidates`.
Both compact reports match the saved fingerprints and focal counters.
Both pass ordinary admission, exact shadow and Replay43. Local evidence
is in `target/cpu-map17-later-decisions/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `4e3645fe5c26d73b42c8dfe39ef91a095f3c6a12f885cb26198da05e602dfe09` |
| Source proof | `c7d85974a53b886762f9a6487c0877219c03399cea702b00e697353d32f6a003` |
| Candidate traces | `c14a35344adaca960dcbf73ce7242ae5ee5216639dbbee9f5006443be74a2f8c` |
| Independent assessment | `db66ee8968fb99b08a21fa14d6aec60f7c44f8a127970c8721c02776bbade0d3` |
