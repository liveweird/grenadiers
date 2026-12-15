# Product backlog

Outstanding work only. Implemented behavior belongs in the [feature guides](docs/README.md),
[release records](docs/releases.md) and [changelog](CHANGELOG.md); completed items leave this file.
Historical requests and checkpoints remain in [backlog history](docs/history/backlog.md).

Each top-level item starts with one status: `[next]` current delivery, `[todo]` confirmed work,
`[new]` a proposal awaiting a product decision, `[parked]` deliberately deferred, or `[blocked]`
waiting on a stated dependency. Explicit user requests and accepted plans are confirmed work;
new assistant suggestions start as `[new]`. Existing authorization carries forward without
repeated approval for routine implementation choices. Entries are not delivery-date promises.

## Arena presentation

- [todo] **ARENA3D — human visual feedback.** Evaluate camera/depth, sprite detail, readability,
  texture revisions and filter strength after the first playable version.
- [new] **Full 3D character models.** Consider after the billboard trial; retain the actor-view
  boundary while commissioning any required models, rigs and animation.

## Single-player

- [todo] **SOLO-CPU — validate and tune the staged hybrid.** Compare the
  [private Solo opponent](docs/game/single-player.md) on Easy, Standard and Hard with all items enabled.
  Follow the [accepted design](docs/game/single-player-cpu.md).
  - **CPU4 — human difficulty and playability validation:** collect feedback on pressure,
    stalls, fairness, unexpected item/death behavior and the difference between levels. Turn
    reproducible weaknesses into bounded tuning or further combat/equipment tactics. Preserve
    real queued-driver progress regressions, both reference matrices, bounded planning work
    and exact accepted-input replay; measure trajectory and cost alongside survival/outcomes.
- [next] **AI-CHALLENGER — approved search/learning experiment.** Preserve the frozen Hard70 reference
  and the v1.3.55 Search source and executable. Follow the [experimental contract](docs/game/cpu-challenger.md).
  Keep v1.3.57, v1.3.58 and the [completed experiment record](docs/history/backlog.md#cpu-challenger-experiments-in-december-2026)
  available for comparison.
  - The [plant-first Hard70 comparison](docs/history/cpu-plant-first-hard70-2026-12-13.md)
    has 59 points from 96 cases versus 58 for authentic Hard70. The paired map interval
    crosses zero and the gain is below the promotion threshold. Prioritize converting
    safe draws into wins, especially the six distinct Reactive matchups that Hard70 wins.
    The [authentic Hard70 terminal audit](docs/history/cpu-hard70-terminal-losses-2026-12-14.md)
    finds that one rival bomb detonates on the elimination update in four of its
    five distinct development losses. The [Map 11 planning basis](docs/history/cpu-map11-hard70-incoming-basis-2026-12-14.md)
    shows both Hard70 losses start with a short East lease into the incoming blast
    column. The [full-fuse route probe](docs/history/cpu-map11-hard70-refuge-route-2026-12-14.md)
    finds no completed route within the tested assumptions and limits. The
    [pulse audit](docs/history/cpu-map11-hard70-pulse-audit-2026-12-14.md)
    confirms West is already certified. A Bomb Capacity pickup blocks the western
    refuge in ordinary steering. The [passive refuge trial](docs/history/cpu-map11-passive-refuge-2026-12-14.md)
    admits the West pulse, collects the upgrade and turns both native losses into
    draws. The [full development screen](docs/history/cpu-hard70-passive-refuge-development-2026-12-14.md)
    scores 60 points, up from Hard70's 58, while reducing losses from ten to four.
    The [paired outcome trace](docs/history/cpu-hard70-passive-outcome-trace-2026-12-14.md)
    finds earlier pickup traversal in Map 43, Map 37 and Map 11 even when the
    refuge search records no pickup. The [four-seat default screen](docs/history/cpu-hard70-current-passive-refuge-2026-12-14.md)
    exercises all three bot seats with items and hazards enabled. All 24 pairs
    replay identically, with no qualifying pickup crossings. Separate urgent
    retreat from general pickup traversal. The [live terminal trace](docs/history/cpu-current-default-terminal-2026-12-14.md)
    finds exact mob overlap in ten of 16 CPU eliminations. Seat Two repeatedly
    accepts Stop while mobs close in. The [native worker audit](docs/history/cpu-current-mob-stop-basis-2026-12-14.md)
    finds swept and stopped mob contact failures in Map 67 and a teleporter
    candidate-pair rejection in Map 41. The [window probe](docs/history/cpu-current-mob-window-probe-2026-12-14.md)
    certifies a short escape before the Map 41 reveal and finds early lateral
    moves in Map 67. The [native escape trials](docs/history/cpu-current-mob-escape-trials-2026-12-14.md)
    confirm the moves execute but still end in mob contact. The
    [earlier corridor trial](docs/history/cpu-current-mob-early-egress-2026-12-14.md)
    gets Seat Two out of the original Map 41 pursuit with ordinary East leases
    starting at 837. Starting at 849 is too late. An
    [automatic corridor trigger](docs/history/cpu-current-mob-early-egress-screen-2026-12-14.md)
    reproduces the early escape. The modified round ends in a human win after all three
    bots die. Seven other native rounds preserve their results and terminal
    evidence. Keep this selector experimental.
    The [branch-entry trace](docs/history/cpu-current-mob-branch-choice-2026-12-14.md)
    finds Map 67 enters its northern branch at basis 822. Straight East and South
    detours still die to the pursuers. Choosing South and then sustaining West
    at the next junction wins the native round. An opt-in
    [public corridor graph](docs/history/cpu-current-mob-graph-egress-2026-12-14.md)
    discovers both legs, completes the same escape, and avoids a repeat detour
    from the same branch. In 32 established soak pairs, ten further attempts
    produce no accepted moves. The [Hard71 development verification](docs/history/cpu-hard71-pursuit-2026-12-14.md)
    preserves the ordinary round in 68 of 72 pairs across all supported board
    sizes. Keep working on pursuit losses that begin after the graph can no
    longer find a departure. A [shorter-pulse audit](docs/history/cpu-current-mob-graph-refusals-2026-12-14.md)
    finds valid shorter movement for Seat Four in Map 29 and Seat Three in Map 31.
    Both moves admit in native replays and neither prevents the elimination.
    The [stopped-junction trial](docs/history/cpu-current-mob-graph-stop-egress-2026-12-14.md)
    admits earlier full holds in Maps 29 and 41. Map 29 still ends in mob contact
    eight updates sooner. The [Map 29 approach audit](docs/history/cpu-current-mob-map29-approach-2026-12-14.md)
    finds that Seat Four stops throughout 60 updates of Heart grace and dies
    on expiry. A continuous East route fails the teleporter guard before
    a rival flame expires and the mob-contact guard afterward. The
    [protected contact proof](docs/history/cpu-current-mob-protected-contact-2026-12-14.md)
    certifies a short East departure during visible grace. A single
    pulse still fails once its stopped suffix reaches the first unprotected
    update. The [native protected escape attempts](docs/history/cpu-current-mob-protected-escape-2026-12-14.md)
    admit two full East departures and one shorter one. The bot still
    dies on expiry. The [continuous route audit](docs/history/cpu-current-mob-protected-finite-2026-12-14.md)
    identifies a conservative Teleporter veto. The [reveal timing audit](docs/history/cpu-current-mob-teleporter-reveal-2026-12-14.md)
    uses the earliest possible reveal in the captured public scene to certify
    two routes beyond Heart expiry. The [native route trial](docs/history/cpu-current-mob-protected-route-2026-12-14.md)
    executes two East moves and resumes ordinary planning, then dies to the
    same pursuing mobs 20 updates after the control. Both South continuations
    fail the full start-window contact proof. The [contact limits audit](docs/history/cpu-current-mob-contact-boundaries-2026-12-14.md)
    rules out the unaligned South routes and all 48 checked late
    renewals, including the earliest possible starts. The first failing
    motion at update 1763 still exposes the bot to contact along the open
    corridor. Shortening the East hold before turning South admits two
    native routes with a single possible start and delays elimination by
    up to 139 updates. Wider windows still fail for that departure. The
    [Map 29 junction continuation](docs/history/cpu-hard70-map29-junction-exit-2026-12-15.md)
    certifies a later East exit and a short North route before a possible
    Teleporter reveal. The shorter North route admits seven start ticks
    and delays elimination by 725 updates relative to the aligned control.
    Keep the sequence experimental while the earlier legs still require
    single starts. The [Hard71 plant feasibility screen](docs/history/cpu-hard71-mob-plant-feasibility-2026-12-14.md)
    finds ordinary escape certificates for all 40 trials across three maps.
    All fail contact authorization. The current reach bound covers every
    terminal refuge at all six bases with a mob in the current blast.
    The [Map 67 fixed-refuge trial](docs/history/cpu-hard71-map67-fixed-refuge-2026-12-15.md)
    finds both East-first routes at basis 807 stall behind Seat Four before
    either can turn or reach contact certification. In the control replay
    the crossing first appears clear at 819 and the next worker decision is
    at 822. The [East setup trial](docs/history/cpu-hard71-map67-east-setup-2026-12-15.md)
    reaches that next decision in a new position, still finds no safe plant,
    and loses the released Seat Two win. Retain the released movement on
    this route. The [immutable-wall audit](docs/history/cpu-hard71-mob-plant-terrain-2026-12-15.md)
    reconstructs a wall-clear mob path within the travel bound at the first
    refusal of each of the eight ordinary East-first routes. Prioritize a
    different escape route over a wall-model refinement for those cases.
    The [Map 41 South and East trials](docs/history/cpu-hard71-map41-south-setup-2026-12-15.md)
    find a certified departure at 795 before another player clips South.
    Continuing East instead of reversing at 825 delays elimination by 80
    updates. The [stopped-corridor screen](docs/history/cpu-hard71-stopped-corridor-2026-12-15.md)
    finds a clear cardinal ray too late. The one-turn public approach rule
    reproduces the early South move and chooses West at the junction. The
    [Hard72 comparison](docs/history/cpu-hard72-corridor-2026-12-15.md)
    preserves the full trajectory in 70 of 72 pairs across all supported
    boards. Only the two Map 41 Bomb Retreat runs change, lasting 200 updates
    longer with the same winner. The [Map 41 follow-up](docs/history/cpu-hard72-map41-after-exit-2026-12-15.md)
    traces a waypoint lost when a distant explosion invalidates a settled pulse.
    Restoring the waypoint for fresh proof reaches a north turn and delays the
    focal elimination by 29 updates. The [automatic retention screen](docs/history/cpu-hard73-retained-pursuit-2026-12-15.md)
    reproduces that turn while preserving the other 70 of 72 trajectories.
    The earlier North942 departure passes the full check but the next renewal
    refuses all four independently tested durations. Close this north route
    at the current margin. The [controlled west exit](docs/history/cpu-hard73-map41-west-exit-2026-12-15.md)
    reaches another junction through fresh leases and prolongs Seat Two's
    survival by 509 updates. The [topology-checked sightline rule](docs/history/cpu-hard74-junction-sightline-2026-12-15.md)
    reproduces the west exit and rejects the Map 53 fork while preserving
    the other 70 of 72 trajectories. Use human playtesting to assess
    pressure and defense beyond these scripted pursuit cases.
    Keep ordinary certification before changing scoring.
    The [Map 23 approach audit](docs/history/cpu-current-mob-map23-approach-2026-12-14.md)
    finds a safe East renewal before Seat Four reverses into the pursuit
    lane. The same East pulse fails after the reversal. Compare one
    renewal with sustained departure through normal owner dispatch. The
    [lower junction trials](docs/history/cpu-current-mob-map23-continuation-2026-12-14.md)
    delay Seat Four's elimination by up to 167 updates through ordinary East,
    South and East admissions. The bot still dies to the pursuer in every trial.
    The [post-exit renewal trial](docs/history/cpu-current-mob-map23-post-exit-2026-12-15.md)
    admits a shorter East lease and briefly increases separation. The bot
    then waits, reverses and dies 22 updates later than the previous trial.
    At the [first settled decision](docs/history/cpu-current-mob-map23-post-exit-2026-12-15.md#first-settled-decision-after-east9),
    the Teleporter forecast rejects all six East holds that could reach
    the next tile and open the North turn. Retain the current guard and
    prioritize a different approach.
    The [selected-route refuge trial](docs/history/cpu-hard70-urgent-passive-refuge-2026-12-14.md)
    saves both Map 11 matchups and preserves every other Hard70 trajectory in the
    96-case screen. Keep it experimental while testing the current default hazards.
    The [pressure audit](docs/history/cpu-reactive-pressure-audit-2026-12-13.md)
    finds repeated distant bombing on maps 11 and 31. The
    [six-match contact audit](docs/history/cpu-reactive-pressure-development-2026-12-13.md)
    finds Search stays at least nine tiles away in all six draws, with no nominal
    detonation alignment. At the traced quiet Pickup
    decisions, a completed same-direction move ties the plant through three-update
    progress and the scripted plant wins on its final approach score. The
    [move preference screen](docs/history/cpu-pickup-move-development-2026-12-13.md)
    gains a Reactive win and loses a Standard62 win on map 11, retaining 59 points.
    The [matched movement audit](docs/history/cpu-pickup-approach-audit-2026-12-13.md)
    reproduces the complete Plant score with no bomb at all four sampled decisions.
    The [terminal audit](docs/history/cpu-pickup-move-outcomes-2026-12-13.md) attributes
    the gained win to Search's chain and the lost win to Standard62's own bomb.
    Keep the plant-first control.
    The [frontier bridge probe](docs/history/cpu-search-frontier-bridge-2026-12-13.md)
    finds no single soft block that joins the two players' reachable floor regions
    in the observed frontier decisions on maps 11 and 31.
    The [multi-block probe](docs/history/cpu-search-frontier-breach-2026-12-13.md)
    finds a map-31 route whose first target differs from ordinary Search in 45 of 48
    eligible decisions. The static route supplies an approach to test.
    The [map-31 native probe](docs/history/cpu-map31-frontier-approach-2026-12-13.md)
    completes a South move toward that approach within the remaining work allowance.
    The [native breach trial](docs/history/cpu-map31-breach-native-2026-12-13.md)
    clears the opening block 240 updates earlier. Recomputing the route
    gives Search 304 updates within three tiles of Reactive before a
    two-bomb corridor trap. Omitting the decisive plant delays elimination
    by 18 updates. The [corridor exit replay](docs/history/cpu-map31-corridor-exit-2026-12-13.md)
    traces the forecast refusals and turns the loss into a win by validating
    West at the earlier junction. The [board-derived turn](docs/history/cpu-junction-recovery-development-2026-12-13.md)
    reproduces that win and preserves the other 94 input traces against
    recomputing-route controls. The combined policy scores 53 of 96, below
    the archived plant-first score of 59. The [opening qualification guard](docs/history/cpu-map29-route-guard-2026-12-13.md)
    restores the Map 29 win and preserves the Map 31 win. It scores 55 of 96
    and raises the stationary rate relative to plant-first. Keep plant-first
    as the control. The [terminal fuse audit](docs/history/cpu-remaining-route-losses-2026-12-14.md)
    traces Map 31 Seat Two to a reversal after a straight plant and Map 43
    Seat Two to a failed North renewal after Hard70 enters the same lane.
    The [fixed East trial](docs/history/cpu-straight-plant-escape-2026-12-14.md)
    retains the original Map 31 escape and reproduces a draw. Its
    [structural screen](docs/history/cpu-corridor-escape-screen-2026-12-14.md)
    reaches 56 of 96 and keeps the qualified-route wins. The
    [side-exit check](docs/history/cpu-corridor-side-exit-2026-12-14.md)
    keeps that score and restores Map 41's original trajectory, saving
    22.8 million work units across the cohort. On Map 43, [both
    plant omissions](docs/history/cpu-map43-plant-hold-2026-12-14.md)
    delay the self-bomb death by six or nine updates. The
    [rival turn probe](docs/history/cpu-map43-rival-turn-2026-12-14.md)
    predicts Search's death in both movement orders when the rival turns
    into the escape lane. The [paid guard and cache trial](docs/history/cpu-map43-rival-turn-guard-2026-12-14.md)
    vetoes four plants and still loses when Hard70 reverses into the lane
    after the next plant. The [early-veto trial](docs/history/cpu-map43-early-lethal-2026-12-14.md)
    reproduces a draw using the first lethal movement forecast when an
    already validated move remains available. The [combined screen](docs/history/cpu-combined-escape-guard-2026-12-14.md)
    keeps both recovered draws and scores 57 of 96 with zero losses. It
    still trails plant-first. Prioritize converting qualified-route draws
    into wins. The
    [lost wins audit](docs/history/cpu-route-lost-wins-2026-12-14.md)
    traces two plant-first wins to the rival's own bomb and a protected
    route win to Search's bomb. In the Map 29 duel against Hard70, a
    [shorter North move](docs/history/cpu-map29-short-combat-2026-12-14.md)
    replaces the North–South loop with an East–West loop in the same tile.
    The [combat-turn probe](docs/history/cpu-map29-combat-turn-2026-12-14.md)
    finds four southward turns that clear the corridor in all modeled
    branches. The [rechecked South–East route](docs/history/cpu-map29-combat-route-2026-12-14.md)
    gets Search into the neighboring lane. The match still draws with
    the same stationary count and more work. Keep the development
    control. The [attack-lane trace](docs/history/cpu-map29-attack-lane-2026-12-14.md)
    finds the early bomb screened by a wall. A West move toward a
    clear firing tile fails the ordinary Counter forecast by
    stopping in blast overlap. The [longer West probe](docs/history/cpu-map29-aligned-west-2026-12-14.md)
    clears the entire blast column in all four forecast branches.
    The [native West rechecks](docs/history/cpu-map29-aligned-west-native-2026-12-14.md)
    enter the firing lane before an ordinary Stop and an incoming
    Hard70 bomb. Both runs still draw. The [movement checkpoint](docs/history/cpu-residual-checkpoint-2026-12-14.md)
    restores exact motion at that decision and the match still draws. The
    broad checkpoint scores 56 against plant-first's 59. The
    [paired loss audit](docs/history/cpu-residual-terminal-losses-2026-12-14.md)
    traces both new Reactive losses to later detonations after the route
    diverges. Keep plant-first as the development control.
    The [Map 37 contact audit](docs/history/cpu-map37-reactive-contact-2026-12-14.md)
    locates a separate oscillation in one frontier tile after the last
    of eight bombs. The [plant probe](docs/history/cpu-map37-frontier-plant-2026-12-14.md)
    traces the ordinary East plant to modeled blast damage and completes
    two longer demolishing plants in all four modeled branches. The
    [paid native trial](docs/history/cpu-map37-paid-frontier-plant-2026-12-14.md)
    wins the decision through ordinary ranking, clears the soft block and
    converts the draw into a Search win. The
    [board-derived screen](docs/history/cpu-quiet-frontier-escape-2026-12-14.md)
    wins the Reactive matchup earlier and loses the opposite seat
    against Hard70, leaving the score at 57. The
    [progress check](docs/history/cpu-quiet-frontier-escape-2026-12-14.md#preserving-positive-movement-progress)
    defers Seat One's first plants and preserves the same outcomes.
    The [terminal audit](docs/history/cpu-map37-frontier-loss-2026-12-14.md)
    finds a later visible Hard70 bomb whose fuse expires beyond the
    retained escape's safety window. The [full-fuse probe](docs/history/cpu-map37-future-fuse-2026-12-14.md)
    rejects the existing route and completes a South–West recovery
    under the visible hazard model. The [paid native recovery](docs/history/cpu-map37-future-fuse-native-2026-12-14.md)
    survives the decisive blast and draws on both seed labels. The
    [structural fuse screen](docs/history/cpu-future-fuse-guard-2026-12-14.md)
    reproduces both draws and loses the Map 23 Seat Two Reactive matchup.
    The aggregate score stays at 57. The [Map 23 loss trace](docs/history/cpu-map23-future-fuse-loss-2026-12-14.md)
    finds both arms survive the first fuses and the trial dies to a later
    Reactive bomb. The [urgency screen](docs/history/cpu-future-fuse-urgency-2026-12-14.md)
    restores both Map 23 control draws, preserves the Map 37 recoveries
    and scores 58 with zero losses. The [plant-first screen](docs/history/cpu-plant-first-urgent-fuse-2026-12-14.md)
    retains 59 with urgent fuses. Adding the frontier plant wins the Map 37
    Reactive case and gives up two Standard62 wins. Restricting the plant to
    current retreat defers the two changed Standard62 placements by one cadence. The
    [paired timing audit](docs/history/cpu-frontier-opportunity-timing-2026-12-14.md)
    shows all three changed plants follow flame expiry by at most five updates.
    The gained Reactive case continues the actor's current heading while both
    Standard62 regressions switch axes. The [completed-turn pilot](docs/history/cpu-frontier-completed-turn-2026-12-14.md)
    restores one Standard62 win and keeps the Reactive gain. The other
    Standard62 case plants 33 updates later and still draws. Keep the
    plant-first control and close this frontier trigger.
    The [map-17 corridor audit](docs/history/cpu-map17-frontier-cycle-2026-12-13.md)
    finds repeated plants that win the final approach score with zero modeled demolition.
    The [native lane witness](docs/history/cpu-map17-frontier-lane-2026-12-13.md)
    replaces two plants with completed moves, then ordinary Search destroys the
    named block after reaching the lane. The match still draws.
    The [frontier lane screen](docs/history/cpu-frontier-lane-development-2026-12-13.md)
    improves from 59 to 60 points, loses the map-41 seat-Two win against Reactive,
    turns its Hard70 draw into a loss, and fails paired progress limits.
    Keep the plant-first control.
    The [terminal audit](docs/history/cpu-frontier-lane-outcomes-2026-12-13.md)
    traces three changed endings to the eliminated actor's own bomb, long after
    the first omitted plant.
    The [directional stall audit](docs/history/cpu-frontier-lane-stalls-2026-12-13.md)
    locates one retained escape against a soft block in each regressed matchup.
    The [fixed recovery probe](docs/history/cpu-retained-contact-probe-2026-12-13.md)
    models a North escape on map 17 within the remaining budget. The
    [native trial](docs/history/cpu-retained-contact-native-2026-12-13.md)
    survives through flame retirement but stays in the same tile and raises
    stationary updates from 82 to 94. The root audit finds South also stays in
    the tile and immediate West fails the blast forecast. The
    [timed West trial](docs/history/cpu-retained-contact-timed-west-2026-12-13.md)
    safely exits nine updates earlier, with 99 stationary updates versus 82
    in the control. Keep the control. The
    [stall audit](docs/history/cpu-timed-west-stalls-2026-12-13.md) matches 54
    early stationary updates and counts 45 versus 28 after the inputs diverge.
    The longest new stall renews South against a soft block for eight updates.
    The [fixed recovery model](docs/history/cpu-timed-west-contact-recovery-2026-12-13.md)
    completes a North-to-East route into a different tile in both movement
    orders. The [native trial](docs/history/cpu-timed-west-contact-native-2026-12-13.md)
    exits 159 updates earlier and cuts the matched stationary count from 99
    to 69. The [two follow-up probes](docs/history/cpu-later-contact-recovery-2026-12-13.md)
    find no safe tile exit in the existing candidate set. The
    [map 41 East bend](docs/history/cpu-map41-east-bend-2026-12-13.md) reaches
    a safe tile in both modeled movement orders. The
    [map 41 native trial](docs/history/cpu-map41-east-bend-native-2026-12-13.md)
    exits 138 updates earlier and returns to a longer stall at the same
    position. Stationary updates rise from 28 to 46. The
    [return audit](docs/history/cpu-map41-east-bend-return-2026-12-13.md) traces
    the stall to a fresh plant that replaces an accepted East escape. The
    [native omission and hold comparison](docs/history/cpu-map41-return-omit-2026-12-13.md)
    finds that one omission delays the same plant and leaves 43 stalls. Holding
    East through the next tile yields 18 versus the original 28 and spends
    the full budget on one decision. The
    [general guard screen](docs/history/cpu-recovery-return-screen-2026-12-13.md)
    preserves the legitimate map 17 plant and the four control traces. It
    reaches only 40 stalls in the map 41 East bend replay because the third
    replacement exhausts the budget. The [one-unit reserve replay](docs/history/cpu-recovery-return-reserve-2026-12-13.md)
    keeps East through all four returns, reaches 18 stalls and preserves the
    map 17 plant. The [earlier contact trials](docs/history/cpu-map41-frontier-stall-attribution-2026-12-13.md)
    reach five stalls in a full draw with one cadence of plant delay. The
    [structural delay screen](docs/history/cpu-alignment-plant-delay-2026-12-13.md)
    reproduces five stalls and reduces the Map 17 Reactive stall count from
    97 to 57 without changing any match outcome in the 96-case screen.
    Restrict the delay to own-bomb recoveries for further development. The
    rival-bomb variant introduces four losses. Keep the plant-first control
    and prioritize scoring gains on distinct opposing trajectories.
    The [two later controls](docs/history/cpu-timed-contact-later-controls-2026-12-13.md)
    each first move three updates after their anchor flames clear. Measure the
    actual tile exit as well as that initial movement in any replacement.
    The [map-37 pressure audit](docs/history/cpu-map37-offense-2026-12-13.md) finds a quiet
    North/South loop at a reached frontier. The [root ranking audit](docs/history/cpu-map37-offense-2026-12-13.md#why-east-loses-the-ordinary-comparison)
    finds an already-completed East root that loses on the current cell's center cost.
    The [native exit witness](docs/history/cpu-map37-offense-2026-12-13.md#four-checked-commands-open-the-east-tile)
    turns four normal three-update admissions into an exit and two ordinary plants.
    The [quiet-frontier trigger](docs/history/cpu-search-quiet-frontier-2026-12-13.md)
    abandons its first exit at the next cadence. The
    [checkpoint diagnosis](docs/history/cpu-map37-frontier-checkpoints-2026-12-13.md)
    shows that recalculating the perpendicular filter excludes the committed
    direction even while its four modeled branches still reach the next cell.
    The [same-direction renewal](docs/history/cpu-map37-frontier-renewal-2026-12-13.md)
    reaches the adjacent tile but raises full-match non-exempt stationary updates
    from 70 to 127. The [retained-tail audit](docs/history/cpu-map37-retained-tail-2026-12-13.md)
    classifies the added finite waits and shows the first spans a bomb and its
    flames. The [directional-stall audit](docs/history/cpu-map37-directional-stall-2026-12-13.md)
    attributes 17 of the 57 additional stationary updates to renewed West commands
    against a visible soft block. An alternative direction still needs a validated escape.
  - Use the [56-point side-exit screen](docs/history/cpu-connectivity-development-2026-12-13.md)
    as the safer development control. The [optimized structural candidate](docs/history/cpu-frontier-late-turn-cost-2026-12-13.md#combined-with-guarded-chain-recovery)
    scores 59 out of 96 versus 52 for retained Search. Its map-clustered interval includes
    zero and it inherits material stationary regressions. Keep both in the lab.
  - The [exact sideways replay](docs/history/cpu-map17-structural-stalls-2026-12-13.md#native-replay-with-the-certified-east-recovery)
    reduces the map-17 seat-One stall against both opponents and enables earlier bombing.
    The [development screen](docs/history/cpu-map17-structural-stalls-2026-12-13.md#the-sideways-preference-across-the-development-league)
    lowers stationary time and trades four map-43 wins for four map-37 wins under paired
    seed labels. The [first-choice audit](docs/history/cpu-map17-structural-stalls-2026-12-13.md#first-sideways-choices-in-the-gains-and-regressions)
    reproduces useful early movement and matching modeled endpoints in gains and regressions.
    The [map-43 follow-up](docs/history/cpu-map17-structural-stalls-2026-12-13.md#map-43-wins-from-the-rivals-own-bombs)
    traces both traded wins to rival self-eliminations after the matches diverge.
    Keep both variants as development comparisons. Preserve the [map-29 protected win](docs/history/cpu-map29-protected-2026-12-13.md),
    both map-41 recoveries ([Standard62](docs/history/cpu-map41-rival-stop-2026-12-12.md)
    and [Reactive](docs/history/cpu-map41-late-chain-2026-12-13.md)),
    and the map-17 and map-31 later-turn gains. Keep the existing allowance, fair observations,
    ordinary admissions and exact replay. Compare any reusable rule across the frozen
    development cases before selecting a held-out candidate.
  - Cover remaining material stalls and ineffective cycles, including the
    [map-23 retained escape cycle](docs/history/cpu-map23-stalls-2026-12-13.md) and
    [map-37 corridor](docs/history/cpu-map37-retained-2026-12-12.md). The
    [map-23 ordinary-root witness](docs/history/cpu-map23-frontier-plant-2026-12-13.md#the-same-route-through-ordinary-ranking)
    reproduces useful demolition within the existing work limit. The [reusable fallback screen](docs/history/cpu-map23-frontier-plant-2026-12-13.md#the-reusable-fallback-fails-the-stall-gate)
    finds a material stall regression on map 23. The [first divergence](docs/history/cpu-map23-frontier-plant-2026-12-13.md#a-geometry-charge-suppresses-an-ordinary-plant)
    occurs when a geometry check spends planning work and finds no candidate. The
    [plant-first screen](docs/history/cpu-map23-frontier-plant-2026-12-13.md#evaluate-ordinary-plants-before-optional-work)
    preserves the seat-Two control, retains the seat-One rescue and clears its paired
    96-case development check. Retain the completed ordinary plant pass in future
    experiments. The
    [map-17 Reactive traces](docs/history/cpu-map17-structural-stalls-2026-12-13.md#directional-contact-against-reactive)
    attribute the material increase to directional contact during accepted recovery.
    The [exact alignment witness](docs/history/cpu-map17-structural-stalls-2026-12-13.md#the-aligned-exit-from-an-owned-bomb-refuge)
    finds a safe, productive exit in one seat-Two case. The [feasibility screen](docs/history/cpu-map17-structural-stalls-2026-12-13.md#alignment-eligibility-under-the-public-setting)
    finds the observed offset inside the actual turn assist. Close the proposed
    out-of-tolerance alignment rule and preserve the ordinary renewal fallback.
  - Complete [resource acceptance](docs/game/cpu-resource-assessment.md) for the frozen
    candidate before held-out selection. Existing [matched Hard70](docs/history/cpu-matched-resource-2026-12-13.md#full-map-17-match-with-the-side-exit-control),
    [active chain recovery](docs/history/cpu-matched-resource-2026-12-13.md#map-41-with-active-chain-recovery)
    and [optimized map-37](docs/history/cpu-frontier-late-turn-cost-2026-12-13.md#elapsed-time-in-the-map-37-hard70-match)
    samples cover fixed workloads. The [native Search shadow](docs/history/cpu-native-search-shadow-2026-12-13.md)
    records exact-slot delivery on the shared workers. The [controlled application](docs/history/cpu-applied-search-worker-2026-12-13.md)
    verifies ordinary input and replay with native worker results. The [paced room-load comparison](docs/history/cpu-paced-search-room-load-2026-12-13.md)
    applies Search and Hard70 in one and eight supported matches on the same pair of
    native workers. The [isolated miss replay](docs/history/cpu-paced-miss-diagnosis-2026-12-13.md)
    reproduces an own-bomb chain death after one lease expiry. The [fresh renewal proof](docs/history/cpu-search-renewal-prefix-2026-12-13.md)
    preserves the exact escape on one miss. The [paired load samples](docs/history/cpu-search-renewal-prefix-load-2026-12-13.md)
    observe six live fallback admissions at eight rooms and more worker-slot misses in the
    enabled sample. The [workerless renewal proof](docs/history/cpu-search-renewal-workerless-2026-12-13.md)
    restores the exact escape on bounded queue denial and sender disconnection.
    The [consecutive renewal proof](docs/history/cpu-search-renewal-consecutive-2026-12-13.md)
    restores the escape through two or three independently validated misses.
    The [occupied mailbox comparison](docs/history/cpu-search-renewal-occupied-mailbox-2026-12-13.md)
    preserves the exact escape across two cadences while one cancelled job still holds
    the worker slot. The [native owner lifecycle experiment](docs/history/cpu-search-native-owner-lifecycle-2026-12-13.md)
    keeps that sender open across a normal resume and the next generated round, then
    verifies fresh admission after drainage and separate shutdown before drainage.
    The [native owner replay proof](docs/history/cpu-search-native-owner-replay-2026-12-13.md)
    replays the accepted operation stream through both lifecycle arms.
    The [repeated load comparison](docs/history/cpu-search-renewal-repeated-load-2026-12-13.md)
    sees variable misses and no queue denials or occupied mailbox publications.
    The [transport observer](docs/history/cpu-search-renewal-transport-observer-2026-12-13.md)
    records 26 synchronized misses with dequeue after the owner poll and zero misses
    in both staggered samples. Use that result to define the reference phase workload.
    Define the acceptance subject,
    workload and numerical limits. Production-owner integration, broader mechanics
    and human playtesting remain promotion checks.
  - The [bounded training pilot](docs/history/cpu-program12-runner-2026-12-12.md#corrected-one-seed-trial)
    ended without a checkpoint. Preserve the objective, reward, action/history interface,
    cohort boundaries and work accounting for a separately reviewed design. Keep the raw PPO
    and two-move control trials retired. The [training budget evidence](docs/history/cpu-learning-budget-2026-12-06.md)
    leaves the remaining allowance unknown. Any new frozen trial needs its own review under
    that uncertainty. Keep held-out cases untouched during tuning.
- [parked] **Campaign stages and PvE progression.** Revisit after arena multiplayer and
  lair mobs; a campaign remains separate from the confirmed arena environment features.

## Engineering follow-ups

- [blocked] **DEPENDENCIES — API-lint tool advisory.** Await a compatible upstream fix for the
  three moderate findings in the Spectral/CommonJS/glob chain. The
  [2026-12-13 recheck](docs/history/api-lint-advisory-2026-12-06.md#december-13-follow-up)
  confirms latest bundler 1.8.0 retains it and npm proposes an unsuitable downgrade.
  Recheck when a relevant upstream dependency change is published. HIGH/CRITICAL gates remain
  clear. Retain the current API rules and avoid forced downgrades or unverified major overrides.
- [blocked] **DEPENDENCIES — TypeScript 7 compiler migration.** Dependabot #8 proposes
  TypeScript 7.0.2, which does not provide the compiler API used by validator generation,
  scenario checks and typed linting. Revisit when the tooling supports the new compiler API
  or a side-by-side arrangement can preserve those checks.
- [new] **Capability rotation and production replay export.** Establish recovery/consumer needs
  before changing authentication or adding durable storage. Current limitations are documented
  in [security](docs/security.md) and [architecture](docs/architecture.md).

## Playtesting and extensions

- [todo] **BASELINE — human browser/network validation.** Complete human playtesting and decide
  supported browser/network conditions; automated coverage and its limits are documented in
  [testing](docs/testing.md#ordered-websocket-delay). The 1.0 release records the current limits and
  upgrade/rollback guidance; remaining archived M7/M8 validation criteria stay open. CPU difficulty
  and campaign content remain separate tracks.
- [todo] **TURN — tune with human evidence.** Tolerance is already configurable. Evaluate early/
  late turns, speed levels, collision/fire contact and network delay; preserve fixed-point safety.
- [todo] **Expanded interactions.** Exercise item combinations, replacement/stacking, reconnect,
  generation and privacy. Keep the [implemented catalog](docs/game/expanded-items.md) authoritative.
- [new] **More room controls.** Consider fixed-round versus wins-to-finish semantics, round time,
  initial capacity/range and caps, flame duration, countdown/result pacing, soft-block density,
  item frequency/pools/weights and configurable effect durations. Existing numeric controls,
  item switches and creator/readiness/rematch policies are already implemented; see
  [settings](docs/game/settings.md). New cross-field combinations need explicit validation.
- [new] **Further art.** Beyond the walking, bomb and death frames, consider idle
  animation, environment detail, layered authoring sources, accessibility and measured effects
  budgets. Follow the [artist handoff](assets/art/README.md).
