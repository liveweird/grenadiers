# Map-17 directional stalls with the structural filter

Four native replays compare the side-exit control with the
[optimized structural and chain recovery arm](cpu-frontier-late-turn-cost-2026-12-13.md#combined-with-guarded-chain-recovery).
Search is in seat One on map 17 with simulation seed 101 and controller
seeds 47 and 31. Every round reaches the 10,800-update timeout.

| Opponent | Control directional stationary updates | Structural directional stationary updates |
| --- | ---: | ---: |
| Standard62 | 440 | 751 |
| Hard70 | 464 | 725 |

The structural runs each spend 716 directional stationary updates in
column 3, row 1. Both controls spend 436 such updates in column 1,
row 3. The structural runs move out of the original frontier and later
enter a different within-tile cycle.

## The repeated north and south commands

At tick 1270, both opponents place bomb 9 at `(11, 10)`. Search is at
`(3584, 1525)` in column 3, row 1 when it observes the bomb. The tile to
the north is solid and the tile to the south is a soft block. The tiles
immediately east and west are open. The ordinary recovery targets the
current frontier tile and commands South at execution 1273.

Search reaches `(3584, 1728)`, where the south renewal refuses. A North
recovery reverses movement until Search reaches `(3584, 1344)` at the
solid wall. Another refusal restarts South. The same position, direction
and refusal sequence reproduces against both opponents. In the first
anchor window alone, 32 directional stationary updates occur between
1277 and 1458. The rest of the window includes repeated motion within
the same cell. The native witness motivates inspecting the certified
sideways candidates on that recovery decision.

## Reproduction

Materialize the archive through the combined structural and chain
screen and apply the [stall observer delta](fixtures/retained-search-structural-stall-regressions.patch).
It changes or adds two files and leaves 2,836 intact. Use the same
offline release build and run the ignored test ending in
`structural_stall_tests::selected_map_17_seat_one_structural_stall`.
All four replays pass ordinary admission, queue drainage, exact shadow
and Replay43. The independent assessment links every stationary update
to the native positions and the admitted command and reproduces the
saved fingerprints. Local evidence is in `target/cpu-structural-stall-regressions/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `c9bf708fc4e649b81737b7ceed1191770b98cb2426ab1bc0e2eb9ba493d3965d` |
| Source proof | `15d68303a966cababfa2ec2a915c7ac6c6ca98366bb2dc3bc1bdb3e1b6c5154a` |
| Native traces | `705dc1731e1468ea1ff59990299cf8df6a9c7fe29c2923829d4cc528dcd34721` |
| Assessment | `d87658a3a34e61ca7f4fa92113a3d1e8e1720fe4e75930591c5cb5fab2a51bad` |

## The sideways candidates already pass the forecast

At execution 1273, all four roots pass the stationary displacement
check and both movement orders of the Continue forecast. They certify
through the same anchor retirement at tick 1480. Both opponents produce
identical candidate records.

| Root | Modeled final cell | Committed progress | Final approach score |
| --- | --- | ---: | ---: |
| North | `(3, 1)` | −179 | −192 |
| East | `(5, 1)` | −157 | −2240 |
| South | `(3, 1)` | −157 | −192 |
| West | `(1, 1)` | −157 | −2240 |

South, East and West have the same terminal, win, demolition and
upgrade scores in the evaluated branches. Final distance to the current
frontier decides between them. The first reversal at execution 1282
repeats the ranking. North, East and West each have 179 units of
committed progress, and the final distance favors North. South fails
the initial displacement check at the soft block.

Apply the [candidate observer delta](fixtures/retained-search-map17-lateral-candidates.patch)
after the stall observer. It reproduces four changes or additions
and leaves 2,835 files intact. Use the same offline release build and the
ignored test ending in `structural_stall_tests::selected_map_17_lateral_candidates`.
Both replays keep the saved fingerprints and stationary counts and pass
ordinary admission, exact shadow and Replay43. Local evidence is in
`target/cpu-map17-lateral-candidates/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `a655960b3acf0506dedc4e7f8836e9f842a0daa1a70aaeb039a6e5ee8f3481df` |
| Source proof | `cbc6ed2a79e98403e3b916445797bab161034c1ca1788dc958a5b3f93c17c9d8` |
| Candidate traces | `1488270e163f90d92c03d2bb374b2b89f89ada9ff1c7b25df173f73a5fe2d3f0` |
| Assessment | `b116760f05c0e1d2a1b811cdca0e70db6a3cdaafe6dc4764d262d63f1d08c293` |

## Native replay with the certified East recovery

At execution 1273 the probe selects the already-completed East candidate
once. It requires an ordinary completed choice, matching terminal,
win, demolition, upgrade and committed-progress scores, and a retained
movement-only continuation. Ordinary search work and model updates for
the decision are identical in the control and replay.

The queue admits East without a bomb at 1272. Search enters `(4, 1)`
at 1281. At observation 1284 the East renewal is still accepted, and
ordinary planning admits a West movement with a bomb request from the
new position. Search reaches `(1, 1)` at 1322 and begins an admitted
Stop after observation 1344. It remains alive there at anchor tick 1480.

| Opponent | Directional stationary updates | Physical bombs | Pickups | Cells visited after anchor |
| --- | ---: | ---: | ---: | ---: |
| Standard62 | 751 → 238 | 19 → 64 | 3 → 3 | 10 → 39 |
| Hard70 | 725 → 54 | 13 → 84 | 3 → 2 | 25 → 52 |

Both matches remain timeouts at 10,800 running updates, with fingerprints
`8cffdcfe512ee110` and `77976103425d73bd`. The new path enables an
earlier admitted bomb and broader native movement in both replays.

Apply the [exact replay delta](fixtures/retained-search-map17-lateral-recovery.patch)
after the candidate observer. It reproduces six changes or additions
and leaves 2,835 files intact. Use the same offline release build and the
ignored test ending in `lateral_recovery_tests::selected_map_17_east_lateral_recovery`.
Both replays pass exact pre-decision physics and admission checks,
ordinary queue drainage, exact shadow and Replay43. The off-scope
candidate audit and the focused Core score guard also pass. Local
evidence is in `target/cpu-map17-lateral-recovery/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `e5d6647fe39c21a53ed6af77949d74fa0afa0cfcdda68368e41abf75539f6f99` |
| Source proof | `0d6720841fc4b9f460e761ef343b426f45d1d9bb3952446a20241572da1a81ff` |
| Native traces | `bf37e77920f9767f19e640dda3599303cd07796b647cb159423be4023e1903be` |
| Assessment | `96dca77834929d6c3de9311fba33161eaee318622a21c20d119f9d8fc57f7249` |

## The sideways preference across the development league

The opt-in rule considers a fresh recovery at a reached frontier with
one visible rival timed bomb, no own live bomb and no active flame.
It compares the already-completed straight routes only after ordinary
plant selection. The original route's two scored endpoints must stay
in the current cell. The alternate must match the five protected score
fields and both scored endpoints must agree on another open tile beside
a soft block. The check charges its scans to the existing allowance and
returns the ordinary result on exhaustion.

| Metric across 96 cases | Optimized structural control | With sideways preference |
| --- | ---: | ---: |
| Wins / draws / losses | 22 / 74 / 0 | 22 / 74 / 0 |
| Score | 59 | 59 |
| Directional stationary updates | 15,728 / 948,094 (1.66%) | 11,852 / 957,262 (1.24%) |
| Physical bombs | 4,284 | 4,668 |
| Pickups | 342 | 332 |

The map-17 seat-One Hard70 match reproduces the exact improvement from
725 to 54 stationary updates. The Standard62 match selects twice and
improves from 751 to 130. Both still draw. Map-37 Standard62 gains a
win in each seat and map-43 seat-One loses its two wins against Hard70
and Standard62. Each of those outcomes repeats under both seed labels.
Search survives in every score-changing match, and the full cohort
records no new deaths.

Map-37 seat Two against Standard62 is the only new material stationary
regression against the structural control, under both labels. The
number of material stationary regressions against retained Search falls
from eight labels to four. The score gain over retained Search remains
7.29 percentage points, with a map-clustered 95% interval of 1.04 to
13.54 points. The traded wins and unresolved stalls keep this variant in
development.

The rule selects 36 times across 18 labels, changing nine distinct
trajectories. The other 78 full reports agree with the control outside
elapsed fields and the expected added work. The selection checks charge
62,088 additional work units across the cohort.

Apply the [development ranking delta](fixtures/retained-search-lateral-recovery-development.patch)
after the exact sideways replay delta. It reproduces six changes or
additions and 2,837 unchanged files. Use the same offline release build
and the eight ignored tests ending in
`lateral_recovery_development_tests::selected_lateral_recovery_development_map_<seed>`.
Seeds are 11, 17, 23, 29, 31, 37, 41 and 43. All runs pass ordinary input,
queue drainage, exact shadow and Replay43. The exact observer, exact
replay and three focused Core tests pass. Local evidence is in
`target/cpu-lateral-recovery-development/`.

| Evidence | SHA-256 |
| --- | --- |
| Frozen comparison scope | `6d441ba80624332aa5c2401c9845833867ad88f51c2f6848254564eb0de2eeac` |
| Server executable | `e12b77de6279351ab11ab0b5a62a04f210110de5571f70ac633748917bad9227` |
| Source proof | `094f88e9d5d6bcd5caadd60b5d866a47d002b09242c15fd06b508f13547ff9ea` |
| Development reports | `d9ad763348e1b4a79fa95c47a56d75cdcaaf20876f3acfaf3cfa6c076f2ce804` |
| Assessment | `4bcfa51fba232ef04e67d6a8e64371fff106ba00a212d4772a8507bedb0fd82a` |

## Directional contact against Reactive

Both seat rotations time out in the side-exit control and the combined
development arm. The latter selects zero sideways replacements in these
matches. Seat One increases from 20 to 101 non-exempt stationary updates
and Seat Two from 66 to 115. The excess shifts from scattered single
updates to longer contacts during already accepted retained commands.

| Seat and updates | Direction and blocker | Programmed movement end |
| --- | --- | ---: |
| One, 931–939 | North into the boundary wall | 940 |
| One, 252–255 | South into a soft block | 256 |
| Two, 918–942 | North into a soft block | 943 |
| Two, 9206–9222 | North into the boundary wall | 9223 |

Each sampled contact ends at the planned end of the directional leg,
before the relevant bomb's fuse and flame retirement. The two Seat One
windows total 13 of the 81 additional updates, while Seat Two's two
windows total 42 against an increase of 49. The actor is already
stationary, with accepted movement authority still active. An earlier
Stop would require its own safety proof and would preserve that physical
posture. Useful movement through an alternative safe exit would require
a different witnessed route.

Materialize the archive through the sideways development screen and
apply the [Reactive stall observer delta](fixtures/retained-search-map17-reactive-stalls.patch).
It changes or adds two files and leaves 2,842 intact. Use the same
offline release build and the ignored test ending in
`map17_reactive_stall_tests::selected_map_17_reactive_directional_stalls`.
All four replays reproduce their saved outcomes, fingerprints and wait
counts and pass ordinary admission, exact shadow and Replay43. Local
evidence is in `target/cpu-map17-reactive-stalls/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `488d3270cc80ae63e7094f7efe9e919ab7831011d80d56b3ec93819779ee1315` |
| Source proof | `3714709cba95819a89d961f8b2c16cbd9c68d5a819ce3f6a9f8cdeb787234f86` |
| Native traces | `54f4f2241452cec8601a6e985ef7930e6d46fd83144ab0c32e197d41bba74f41` |

## The aligned exit from an owned-bomb refuge

At observation 9207, seat Two is at `(7680, 1344)` in column 7, row 1.
Its continuing North command presses the boundary wall. The actor is
192 units from the row center. The fair view shows a route to `(9,1)` with onward access through
`(9,2)` and `(9,3)`. The destination has no visible pickup or adjacent soft block.

The exact witness moves South for three updates, then East, with Stop
scheduled at 9241. It rebinds the already visible owned bomb while
preserving its public identity, detonation 9343 and retirement 9385.
Both movement orders finish validation through retirement. The modeled
endpoint `(9715, 1536)` is 13 units from the destination center. The
diagnostic runs before ordinary renewal at this one decision. Charged
validation raises decision work from 10 to 16,406 within the original
65,536-unit allowance. A reusable rule would also need to preserve the
ordinary renewal allowance after an unsuccessful attempt.

Both matches share the physical and admitted-input prefix through
observation 9207. The treated command remains in the known directional
wait class and changes from stationary to moving. Native play reaches
`(9,1)` at tick 9233 and ordinary replanning plants bomb 83 there at 9235.
Search survives the older bomb's detonation and the continuation's
retirement tick. Both matches
end in natural timeout draws, with fingerprints `760af652710904bf` and
`45bde1c20a093cd5`. The direction-class comparison covers the intervention
update only.

Apply the [alignment delta](fixtures/retained-search-map17-retained-alignment.patch)
after the Reactive observer. It changes or adds six files and leaves 2,840
intact. Build the release server library tests with Rust 1.99.1 and
`cpu-experiments`. Run the ignored test ending in
`map17_retained_alignment_tests::map_17_reactive_seat_two_retained_alignment_witness`
with `--exact --ignored --nocapture --test-threads=1` and the full selector
from `--list`. Exact shadow, Replay43, ordinary input and queue drainage
pass. The release executable and raw log are in `target/cpu-map17-retained-alignment/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `53315e6ac9074dcd31b81146a945b65dd1f759d399c5b8ce68e3ece9a2beec56` |
| Source proof | `acf7b31134da270551896dbd9e17861081952947cf929ef49920c5bbe53e0b74` |
| Native release log | `ed8cce163be460f3c47fdc9b850c673f8c6abae96008d0bd7d411633efadabde` |

## Alignment eligibility under the public setting

The exact witness's 128-unit check was terminal endpoint tolerance.
The room's public turn-assist setting is 256. At observed tick 9207 the
192-unit transverse offset is within that setting. The exact witness
establishes the South-to-East exit and leaves a direct East command
untested.

The follow-up checks 3,371 accepted renewals after the existing
replacement paths. It finds 13 relevant directional contacts with a
solid wall under an owned bomb. All have a 192-unit transverse offset
and a public turn assist of 256. The proposed out-of-tolerance rule has
zero eligible contacts in this fixture. The control and audited arm
match all 10,800 physical updates, admitted human actions and wait
classifications. Both draw with fingerprint `760af652710904bf` and
exact shadow and Replay43. The diagnostic charges its own checks.

Apply the [alignment feasibility delta](fixtures/retained-search-alignment-feasibility.patch)
after the [plant-first fixture](cpu-map23-frontier-plant-2026-12-13.md#evaluate-ordinary-plants-before-optional-work).
It changes or adds five files and preserves 2,847 byte for byte. Build with
Rust 1.99.1 and `cpu-experiments`. Resolve
`map_17_reactive_seat_two_is_within_current_turn_assist` using `--list`
and pass `--exact --ignored --nocapture`. Local evidence is in
`target/cpu-retained-alignment-development/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `e1c773f3548508ed7f0d558b42063446d09c7aa8b1230fe3e042e52214a0201b` |
| Source proof | `6579c773525d3d959a731ad677e9ab3bf26a8b7472a1968039ac5166443692cb` |
| Cargo build | `4a85257f89226a41fa0f577443d4c68f81b60be57d1352d5b3c503198808157f` |
| Native log | `a11e5c4c859ab15bcddebf456a3b10dff1b671a2a7b3e9d229076073eca09227` |

## First sideways choices in the gains and regressions

The audit reruns the two map-37 gains and two map-43 regressions under
simulation seed 101. Physics, publication and admitted inputs match
before each first intervention. Each alternative enters the open
corridor and is followed by an ordinary admitted bomb.

| Match | Execution tick | Ordinary → lateral root | Control → lateral result |
| --- | ---: | --- | --- |
| Map 37, seat One vs Standard62 | 2377 | South → East | Timeout → win |
| Map 37, seat Two vs Standard62 | 3763 | North → West | Timeout → win |
| Map 43, seat One vs Hard70 | 1327 | North → East | Win → timeout |
| Map 43, seat One vs Standard62 | 1327 | North → East | Win → timeout |

The rollout records the scored position when the modeled opponent dies
and independently checks survival through forecast retirement. All 30
completed branches in this sample have the same scored and validated
retirement positions. The forecast predicts the opponent's death at its
own bomb blast, 30 updates before retirement in every sampled branch.

Map 43's new route admits a bomb from `(4, 1)` and proceeds through
`(5, 2)`. The map-37 alternatives also create immediate access and more
opportunities to plant. The early geometry and safety checks support a
useful route in each pair. The two later losses of a win lack a witnessed
local decision rule that would preserve the two gains.

Apply the [ranking audit delta](fixtures/retained-search-lateral-ranking-audit.patch)
after the development ranking delta. It changes or adds seven files and
leaves 2,837 intact. Use the same offline release build and the ignored
test ending in `lateral_ranking_audit_tests::selected_lateral_ranking_audit`.
All eight complete reports match their saved cases outside elapsed
fields, with exact shadow, Replay43 and ordinary input. The original
map-17 candidate selector passes in the same build. Local evidence is
in `target/cpu-lateral-ranking-audit/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `bf760c1b58cf2a498d91e786bcc1399061abb1eabad5f0f9a9433bbf43071b63` |
| Source proof | `e791fa29af4dce4f6b8b709e74f392e7aaf3d0d4733c86b4d5e3ab1cde3c4753` |
| Native traces | `7b7d3cbd0938bdd4be082ef249326b896c168c7620019713cc7e36432fb41a72` |
| Assessment | `f8cd490c66518391a13458539af0c68e34c3aec471c08dc77620335d7287bcb6` |

## Map-43 wins from the rival's own bombs

In both structural controls, the rival is killed by the bomb it planted.
Against Hard70, the rival plants bomb 32 at `(11,5)` at tick 8275 and
remains at `(10,5)` when it detonates at 8455. Against Standard62, the
rival plants bomb 24 at `(9,5)` at 5428 and remains at `(9,7)` when it
detonates at 5608. Search is away from both blast cells.

The sideways cases have different physical trajectories and reach
timeout. Both expose later clear lines to the rival from potential plant
cells. At the later focal detonations checked, the rival is outside
every blast. The visible geometry supports investigating pressure, while
a forced win or a reusable change to side-route ranking remains unproven.

Apply the [lost-wins audit delta](fixtures/retained-search-map43-lost-wins-audit.patch)
after the [lateral ranking audit delta](fixtures/retained-search-lateral-ranking-audit.patch).
It changes or adds four files and preserves 2,841 byte for byte. Build with
Rust 1.99.1 and `cpu-experiments`. Resolve `selected_map43_lost_wins_audit`
using `--list` and pass `--exact --ignored --nocapture`. The four reports
match the saved ranking audit outside four elapsed fields. Every arm has
ordinary admission and exact shadow and Replay43. Local evidence is in
`target/cpu-map43-lost-wins-audit/`.

| Evidence | SHA-256 |
| --- | --- |
| Server executable | `506bc6257178cecd4fe89566a3fd7bef25ba8f2f61e9644c9237a4e3345e9eb9` |
| Source proof | `ce914b02cfa43584381a743562900a411e7e671985a7d7dbb77a289f22e5a8ff` |
| Cargo build | `a5acfd693f536a98ba5cceaaea3e28d6f017a81d5c7ba58b055708157f3d29b3` |
| Native audit log | `f0d0793eb0d9f4da1599d9573f6b39d5f53598076e792f22920c62b1743ef115` |
| Decisive windows and pressure summary | `cfae155e1f9c7c081dbc9406fc558d2526d450b4030ed89e4d0e60850935dc3b` |
