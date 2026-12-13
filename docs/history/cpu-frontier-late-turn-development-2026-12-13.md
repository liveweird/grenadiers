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
