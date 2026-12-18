# Changelog

## [Unreleased]

## 1.3.87 — 2026-12-18

- Help Hard CPU opponents select a fresh farming position with more clearance from imminent mob births, using the existing movement and bomb safety checks.

## 1.3.86 — 2026-12-15

- Help Hard CPU opponents choose an open onward junction instead of turning into another mob's sightline during a pursuit.

## 1.3.85 — 2026-12-15

- Let Hard CPU opponents recheck an escape waypoint after they have stopped and the arena changes. Try a shorter move when the usual one fails its safety checks.

## 1.3.84 — 2026-12-15

- Help stopped Hard CPU players escape sooner when a visible mob is approaching an open turn behind them. Keep moving toward the next junction while each step stays safe.

## 1.3.83 — 2026-12-14

- Help Hard CPU players escape approaching mobs by choosing open routes with onward turns. Keep their usual movement when a short detour cannot clear the pursuit safely.
- Normalize the CPU lab interpreter path consistently across the frozen launcher and its supervised worker.

## 1.3.82 — 2026-12-12

- Add an inactive Program12 pilot runner with bounded deterministic evaluation, rollout and optimizer accounting, an absolute deadline, and checkpoint verification.

## 1.3.81 — 2026-12-12

- Add a frozen, single-attempt precheck for the native CPU task scheduler, including automatic reset, primitive budget, and replay verification.

## 1.3.80 — 2026-12-12

- Refresh the pinned Rust 1.100.1 builder image for production and measurement builds.

## 1.3.79 — 2026-12-12

- Update the frontend and browser-test dependencies, regenerate the standalone validators, and refresh the Debian runtime image pin.
- Refresh the Node and Rust toolchains and backend libraries, including patched Serde releases for the latest RustSec advisories.

## 1.3.78 — 2026-12-06

- Add an inactive native-task factory with deferred process creation, shared primitive accounting, and a clean-finalization gate between owned children.

## 1.3.77 — 2026-12-06

- Add an inactive alternating-task scheduler that finalizes each owned child before the next reset, preserves task/native identity, and tests automatic-reset prelude accounting without training.

## 1.3.76 — 2026-12-06

- Add a fixed first-training-fixture support preflight for the accepted bomb-survival reference control, with canonical cohort and prerequisite validation before native collection.

## 1.3.75 — 2026-12-06

- Add a separately identified, footprint-aware reference control for the inactive bomb-survival task, with exact public position decoding and bounded observation-conditioned escape.

## 1.3.74 — 2026-12-06

- Add an inactive public-observation bomb-survival task with charged native preludes and fixed positive/negative controls, keeping task success separate from match outcomes and live CPU behavior.
- Record the correctly stopped native experiment: the first positive control enters its target tile but loses before a lifecycle witness; native task conformance remains incomplete.

## 1.3.73 — 2026-12-06

- Add an inactive aligned-cap Gymnasium adapter and separately identified fresh PPO policy factory, with duration-aware rewards and checkpoint compatibility checks; keep training and live AI unchanged.

## 1.3.72 — 2026-12-06

- Add a separately identified fixed-duration command vocabulary and bounded, training-free exploration screen; preserve legacy learning tools and live CPU behavior.

## 1.3.71 — 2026-12-06

- Add inactive, bounded command programs for learning experiments, with shared Python/native conformance cases and one-shot Bomb requests; keep live AI and the ten-action bridge unchanged.

## 1.3.70 — 2026-12-06

- Correct native CPU regression inputs so revisiting a direction replaces held keys without resetting movement, matching the live input adapter.

## 1.3.69 — 2026-12-06

- Verify cumulative Search history work across top-level decisions, including recovery and maximum validated collections, without changing policy or limits.

## 1.3.68 — 2026-12-05

- Add an offline assessment of accepted AI resource evidence, separating measured coverage from undefined acceptance budgets without new profiling.

## 1.3.67 — 2026-12-05

- Add isolated whole-process peak-RSS capture for fixed development episodes, retaining raw per-child evidence without claiming controller heap attribution.

## 1.3.66 — 2026-12-05

- Record per-update AI resource series and nearest-rank distributions, preserving existing phase scopes and separating collection overhead.

## 1.3.65 — 2026-12-05

- Measure laboratory decision application and movement-lease service separately from native game actions, preserving existing decision timers and policy behavior.

## 1.3.64 — 2026-12-05

- Measure laboratory Search/Reactive recipient projections separately from evaluator-only views, preserving policy behavior and existing timing scopes.

## 1.3.63 — 2026-12-05

- Add opt-in per-seat CPU command-service elapsed costs, separating diagnostics and native output, input-fence and manual-ID operations without changing live AI behavior.

## 1.3.62 — 2026-12-05

- Add opt-in per-seat observation and publication-time route-renewal costs, separating diagnostics and native input admission while preserving live CPU behavior.
- Replace the yanked pin-project-lite 0.2.17 lock entry with compatible 0.2.19, preserving the dependency gate.

## 1.3.61 — 2026-12-05

- Add opt-in worker-job elapsed accounting for cancellation, planning failure and delivery, separating diagnostic exclusions and successful dequeue costs while preserving live controller behavior.

## 1.3.60 — 2026-12-05

- Add opt-in authentic recipient-projection elapsed costs alongside submission accounting, excluding paired evaluator views and preserving live AI behavior.

## 1.3.59 — 2026-12-05

- Add opt-in, per-seat planner-submission elapsed costs with separate setup/running accounting and explicit partial coverage. Keep controller behavior and legacy timing scopes unchanged.

## 1.3.58 — 2026-12-05

- Align offline Search pickup choices with safe progress during the next three committed updates, preserving winning candidates and required escapes. Add bounded pickup/collection traces; record the weaker overall development result and retain the prior best and live Hard70.
- Patch the web/test tooling's Windows command-spawning dependency to cross-spawn 7.1.2.

## 1.3.57 — 2026-12-05

- Evaluate useful visible upgrades before automatic rival pursuit in offline Search. Preserve existing safety limits and record the weaker development result; retain the prior best and live Hard70.

## 1.3.56 — 2026-12-05

- Add opt-in bounded native death-intervention probes with exact control replay and movement alternatives under frozen opponent inputs; keep live AI unchanged.

## 1.3.55 — 2026-12-05

- Add bounded non-plant approach-and-turn candidates to the offline Search experiment when baseline planning has no completed candidate; retain existing work and survival limits.

## 1.3.54 — 2026-12-05

- Add conservative experiment-only finite-wait witnesses and non-exempt stationary classification without changing gameplay.

## 1.3.53 — 2026-12-05

- Expose selected experimental Search programs, expected chain timing and renewal phases without changing policy decisions.

## 1.3.52 — 2026-12-05

- Prevent the optional reactive opponent from stalling at cramped spawns when a safe bomb escape is not yet available. Preserve complete planting escapes under a distinct frozen v2 identity.

## 1.3.51 — 2026-12-05

- Add three-opponent offline league infrastructure, shared ordinary input admission, frozen source/binary identity and per-reference reporting. Preserve the first reactive policy's high-refusal result as negative evidence; live Hard70 is unchanged.

## 1.3.50 — 2026-12-05

- Add a bounded longer experimental planting escape with explicit chain-detonation binding and fresh observed-hazard revalidation. Live Hard70 is unchanged.

## 1.3.49 — 2026-12-05

- Extend the offline CPU model with origin-aware own-bomb hazards and accepted placement matching, preserving canonical planting commitments and the shared work ceiling. Live Hard70 is unchanged.
- Renew validated experimental escapes across supported opponent counter-bombs using bounded public birth evidence, preserving the existing four-bomb combined simulation limit and native temporary overlap grace.
- Preserve experimental escapes through assisted turns using the observed heading, and validate recovery through every admitted hazard's lifetime rather than only the earliest bomb.

## 1.3.48 — 2026-12-05

- Extend the optional challenger to jointly model supported foreign bombs, flames and new planting, preserving phase ordering, canonical escape commitments and the shared work ceiling. Live CPU behavior is unchanged.
- Require a complete own-bomb escape even when the experimental forecast predicts an earlier opponent death, retaining the actual terminal value separately.
- Reuse admitted stationary-bomb predictions during experimental escape planning and revalidation, with bounded alignment turns and complete hazard checks beyond predicted opponent deaths.

## 1.3.47 — 2026-12-04

- Add an opt-in equal-delivery CPU league with authentic reference controllers, reproducible reports and bounded public-policy/physical diagnostics. Retain the current live AI while challenger promotion gates remain unmet.

## 1.3.46 — 2026-12-04

- Retain and revalidate multi-leg experimental bomb escapes across observations, using confirmed ordinary admissions and public hazards. Live CPU behavior is unchanged.

## 1.3.45 — 2026-12-04

- Add optional joint bomb-cycle prediction, rival-response hypotheses, visible basic-upgrade modeling and reachable farming goals. Rank actual three-update progress before imagined late movement; live CPU behavior is unchanged.

## 1.3.44 — 2026-12-04

- Add an optional test-only output sink that preserves authentic reference CPU controllers while recording ordinary human actions for fair laboratory comparisons. Live CPU behavior is unchanged.

## 1.3.43 — 2026-12-04

- Add an optional fair tactical-model foundation with bounded accepted-input history, fixed-point motion, swept reservations and guarded bombing candidates. Production CPU behavior is unchanged.

## 1.3.42 — 2026-12-04

- Add isolated, hash-locked local PPO tooling, hard training/process limits and a frozen development screen. Record the initial three-seed result without promoting a new live CPU.

## 1.3.41 — 2026-12-04

- Add an opt-in fair-observation learning bridge with bounded local JSON requests, exact capped game steps and accepted-input replay checks. Live CPU difficulty is unchanged.

## 1.3.40 — 2026-12-04

- Add an opt-in, replay-checked CPU challenger reference benchmark with fair observations, bounded action leases and retained source/binary reports. Live difficulty is unchanged.

## 1.3.39 — 2026-12-04

- Add visible Play again/Main menu actions after matches and confirmed Restart/Exit controls during play, preserving custom rules on restart.
- Load validated Polish dictionaries as bounded static assets while keeping immediate English fallback and the existing JavaScript budget.

## 1.3.38 — 2026-12-03

- Fix mobs freezing between tile centers when a newly planted bomb interrupts sight pursuit.

## 1.3.37 — 2026-12-03

- Fix mobs reversing or stalling while escaping bomb corridors, including uncertain remote/mine hazards and newly changed blast deadlines.
- Guarantee a basic upgrade drop for every mob death, respecting the extra-bomb drop multiplier and protecting loot until the killing flames clear.

## 1.3.36 — 2026-12-03

- Update the ESLint, TypeScript ESLint and SonarJS tooling chain to remove all reported npm advisories in the web and browser-test projects.

## 1.3.35 — 2026-12-02

- Keep long Polish inventory labels readable on compact screens and refresh complete-match acceptance for generator7 and non-overlapping players.

- Limit monster pursuit to visible players in clear rows or columns, and patrol when sight is blocked.
- Retain bomb/spike avoidance and archived replay behavior while selecting sight-patrol navigation for new matches.

## 1.3.34 — 2026-12-02

- Expand the match arena across the viewport while keeping inventory, effect timers and controls visible.
- Move the active-match roster and settings into a keyboard-accessible side panel without resetting the renderer on recovery or round changes.

## 1.3.33 — 2026-12-01

- Redesign the game interface with a slate-and-brass palette, clearer play options, compact scores and binding-aware key hints.
- Fit the arena to its available space, keep inventory growth bounded, and improve settings, keyboard navigation and small-screen layouts.
- Refresh runtime OS packages and audited URL, process-spawning and WebSocket dependencies for current security advisories.

## 1.3.32 — 2026-11-05

- Prevent monsters already in their target cell from selecting a blocked neighbor and becoming permanently stuck against a wall.
- Preserve timed bomb/spike escapes and archived navigation while binding navigation4 to private replay40 with unchanged CPU policies.

## 1.3.31 — 2026-11-05

- Bind personal admission encoding to the prepared authoritative seat, removing the redundant recipient argument.
- Verify armed Remote Bomb survival, action high-water and exact replay across actual transport loss and restoration.

## 1.3.30 — 2026-11-05

- Let Hard prefer a substantially nearer productive farming route over a distant fresh opponent pursuit, while preserving nearby pressure and item opportunities.
- Preserve earlier planner identities and physical safety proofs; select Hard70 with Easy68/Standard62 through private replay39.

## 1.3.29 — 2026-11-05

- Do not renew Hard CPU strategic progress solely because a rival or approach moves closer while the CPU remains stationary.
- Preserve archived goal semantics and all physical proof limits; select Hard69 with Easy68/Standard62 through private replay38.

## 1.3.28 — 2026-11-05

- Refresh the runtime OS layer to install available Debian apt security fixes.

- Restore a bounded Easy pause after actual certified ordinary navigation completion and stopped confirmation, with fresh hazard checks and immediate bypass for danger.
- Keep Easy62 archived, select Easy68 alongside Standard62/Hard67 through private replay37, and measure actual cadence coverage in the live comparison.

## 1.3.27 — 2026-11-05

- Add a 48-case live Easy/Standard/Hard comparison with independent seed axes, real owner inputs and exact accepted-input replay.
- Measure living movement, bomb/pickup events, intent, complete planning costs and natural versus censored outcomes through bounded test-only tracing.

## 1.3.26 — 2026-11-05

- Let Hard CPU use spare capacity for a second useful bomb from a confirmed refuge while an owned timed bomb remains live.
- Preserve both blast horizons, bind combination authority to the exact handoff and Hard67 profile, and retain previous policies and physics.
- Bind the combination planner to a distinct runtime family and private replay36.

## 1.3.25 — 2026-11-05

- Let Hard CPU prefer a visibly contested capacity/range upgrade over an equally valuable, equally close uncontested alternative, while retaining valid goals.
- Bound rival-distance comparisons within the existing decision allowance and preserve archived Hard65, Easy/Standard behavior, arena generation and physics.
- Bind the selected Hard66 profile to a distinct runtime family and private replay35.

## 1.3.24 — 2026-11-04

- Let Hard CPU attempt useful wall bombing beside visible stationary rival bombs with a complete nominal escape and fresh assumption checks.
- Reserve bounded planning work for Hard tactics and replan checked escapes after interruption, retaining physical-origin recovery and fresh-publication withdrawal.
- Keep Easy/Standard behavior, arena generation and physics unchanged; distinguish reactive Hard65 with a separate runtime family and private replay34.

## 1.3.23 — 2026-11-04

- Clear connected movement space around each lair and keep spike pits away from its initial exits.
- Preserve configurable weighted item drops through the new deterministic arena construction.
- Keep CPU escape authority through its own bomb's complete flame lifetime and accept crossed route anchors.
- Let Hard CPU reuse a complete ineffective attack proof for a useful visible-wall demolition.
- Bind snapshots, reconnects and private replay33 to the selected construction and CPU family.

## 1.3.22 — 2026-11-02

- Make extra-bomb upgrade selection weight configurable from ×1 to ×10, defaulting to ×5, with unchanged overall concealment and item switches.
- Preserve deterministic archived generation and replay while binding live gameplay21, weighted generator6 and private replay32.

## 1.3.21 — 2026-11-02

- Fit the courtyard and primary actions inside desktop and mobile viewports, with a hideable settings panel and contained item bar.
- Preserve configuration drafts, trap settings focus, restore focus on close, and suspend arena input while settings are open.

## 1.3.20 — 2026-11-02

- Use a 1-second warning and 5-second raised phase for new spike-pit configurations, including quick duel, Solo, custom rooms and restored settings.
- Preserve explicit previous/custom timings and archived replay fixtures; validation bounds, gameplay20, physics and replay identities remain unchanged.

## 1.3.19 — 2026-11-02

- Activate Punch by walking into a bomb, with exact contact arbitration and one attempt per continuous contact for each bomb; preserve flight, fuse and cooldown behavior.
- Remove the Equipment key from live controls and migrate saved bindings without changing movement or Bomb mappings. Keep E available for custom bindings.
- Bind contact activation to gameplay20 and private replay31, preserve archived manual behavior, and certify CPU60/Hard61 movement against the real pre-explosion bomb phases with bounded indexed forecasts.

## 1.3.18 — 2026-11-02

- Let Hard CPUs prefer an equally close approach to the same farming target when its exact visible blast destroys more soft blocks; retain that approach while it remains eligible.
- Reuse the existing pressure search budget and complete planting/escape checks, preserving archived Hard58 behavior and Easy/Standard56; bind Hard59 under private replay30.
- Verify the natural queued-owner route, early useful planting, two destroyed walls and survival through the complete flame window, alongside the unchanged one-wall baseline.

## 1.3.17 — 2026-11-02

- Integrate the supplied pixel-art logo, compact wordmark and browser/touch icons, preserving the original transparent image files in a documented branding directory.
- Keep the header compact with an accessible translated heading, responsive artwork and unchanged language controls; remove the redundant project-root copies.

## 1.3.16 — 2026-11-02

- Let Hard CPUs prefer equally close firing positions whose exact blast covers more of a visible rival’s open adjacent branches, while preserving complete planting and escape proofs.
- Keep the existing shared pressure/decision limits, every rival’s baseline search and archived Hard57 choices; retain Easy/Standard56 and bind Hard58 under private replay29.
- Verify natural range pickup, the changed approach, useful real planting, actual two-branch blast coverage and complete flame survival through the queued owner.

## 1.3.15 — 2026-11-01

- Let CPU farmers choose a lateral, fully certified escape when their usual route points into an indestructible wall, making short clear planting windows useful near arena borders.
- Preserve the existing shared/child work limits, foreign-bomb guard, contact/pit/publication checks and prior controller/replay identities; bind Easy/Standard56 and Hard57 to private replay28.
- Verify natural useful planting and complete blast/flame survival with three active CPUs on every difficulty, retaining the archived no-plant witness.

## 1.3.14 — 2026-11-01

- Prepare the shared escape forecast before optional continuation work, so expensive but supported three-bomb scenes can reach certified movement without raising the work limit.
- Preserve legacy choices and work whenever preparation fits its original allowance; retain contact, pit, Oil and publication guards.
- Select Easy/Standard54 and Hard55 under private replay27. Reproduce the previous three-player range-three deaths, then verify actual blast/flame survival and a closed cohort of later bombs on all difficulties.
- Retain a completed rules10 pulse until a fresh publication can validate its pit state, within the original admission deadline, instead of discarding it between publications.

## 1.3.13 — 2026-11-01

- Prevent CPU players from choosing pit tiles as ordinary routes or pickup, farming and attack approaches; check swept short-pulse footprints before accepting movement.
- Retain complete certified bomb escapes and continuation routes, existing work limits, multi-Teleporter recovery and checked already-on-pit behavior.
- Select Easy/Standard52 and Hard53 under private replay26; preserve all archived policy and replay contracts.

## 1.3.12 — 2026-11-01

- Recover deliberately from multiple exposed Teleporters when every unselected pickup stays outside every living actor’s full proof-window reach, including post-swap movement.
- Reuse one path search/forecast, stable target commitment and existing work limits; demonstrate two real collections followed by useful farming or a winning attack.
- Select Easy/Standard50 and Hard51 with private replay25, preserving previous policy/replay contracts and sharing accepted-input recording/validation.

## 1.3.11 — 2026-11-01

- Fix repeated Teleporter recovery refusals after a player dies; unchanged dead roster members no longer block admitted movement.
- Complete the mandatory Stop handoff when its confirming snapshot arrives later, preserving physical deadlines, safety bounds and strategic progress.
- Select Easy/Standard48 and Hard49 with private replay24 while retaining archived CPU46/47 behavior.

## 1.3.10 — 2026-11-01

- Recover from exposed-Teleporter farming stalls through certified one-update Approach/Collect actions, all-partner swap checks and mandatory physical Stop confirmation.
- Preserve observed-progress deadlines, bounded candidate work, Easy cadence and existing fallback/continuation behavior.
- Select Easy/Standard46 and Hard47 with private replay23; verify real queued collection, useful planting, named block destruction and flame survival.

## 1.3.9 — 2026-11-01

- Continue certified CPU escapes across fresh observation checkpoints after rival bombs invalidate the original route, preserving motion and checked Stop fallbacks.
- Fence held and queued input on missing renewal, changed hazards, stale work or rejected submission; verify both Short Fuse CPUs survive through actual queued execution with lairs enabled and disabled.
- Select Easy/Standard44 and Hard45 with private replay22 while retaining archived planning, work limits and ordinary fallback behavior.

## 1.3.8 — 2026-11-01

- Fix CPU farming refusals when every possible monster birth stays blocked by retained soft walls, while preserving full plant and scene proofs.
- Gate the refinement behind Easy/Standard42 and Hard43 with private replay21; retain CPU40/41 and no-lair behavior unchanged.

## 1.3.7 — 2026-11-01

- Let CPUs certify useful ordinary bomb plants when retained walls keep naturally spawned mobs outside the complete escape, with plant-bound scene and contact renewal checks.
- Retain existing planning and candidate work limits, preserve archived and no-lair behavior, and bind Easy/Standard40 and Hard41 to private replay20.

## 1.3.6 — 2026-11-01

- Remember eligible refused farming approaches for a bounded interval in lair-enabled CPU planning, so a different wall target cannot immediately reuse the same failed bomb position.
- Keep movement/plant proofs unchanged, preserve no-lair and archived behavior, and bind Easy/Standard38 and Hard39 to private replay19.

## 1.3.5 — 2026-11-01

- Add bounded alternate-refuge candidates for CPU wall farming, retaining complete bomb escape, target-usefulness and monster-contact proofs.
- Select Easy/Standard36 and Hard37 with private replay18; retain archived policies and Hard's certified second-bomb handoff.

## 1.3.4 — 2026-11-01

- Allow Hard35 to make one optional, fully certified second-bomb attempt from a stopped refuge while retaining the original hold.
- Retain all urgent-job ordering, bounded worker/queue/work limits, and complete survival, contact and usefulness proofs.
- Bind live Easy/Standard33 and Hard35 to private replay17 while retaining replay16's CPU33/34 identities.

## 1.3.3 — 2026-11-01

- Fix escape guidance at the traversable-cell footprint boundary while retaining all lethal/contact/admission guards.
- Retain centered full-footprint and ConditionalStationary recovery limits without hidden facts, faster physics or proof waivers.
- Bind live Easy/Standard33 and Hard34 to private replay16 while retaining replay15's CPU31/32 identities.

## 1.3.2 — 2026-11-01

- Fix rules10 CPU oscillation just outside pickup collection by allowing a fully certified
  one-update pickup handoff, followed by Stop and fresh observation.
- Keep full hazard, spike/storm and mob-contact proofs and existing Teleporter/Diarrhea exclusions;
  preserve Easy cadence and archived CPU policies.
- Bind Easy/Standard31 and Hard32 in private replay15 while retaining prior replay identities.

## 1.3.1 — 2026-11-01

- Let Hard CPUs certify useful counter-pressure against visible unpaused timed bombs in
  globally clear arenas, while retaining complete escape, contact and target-usefulness proofs.
- Require a completed running update before Teleporter-enabled Hard planting and preserve
  conservative bomb-motion refusals and supported empty-bomb farming.
- Bind current Hard29 and retained Easy/Standard27 in private replay14; keep Hard28/replay13 immutable.

## 1.3.0 — 2026-11-01

- Add a room-wide Hard CPU tier to Solo and custom matches, keeping Standard as the default
  and Easy's existing decision cadence.
- Give Hard bounded range-aware firing goals, stronger opponent pressure and persistent
  distant-rival pursuit while preserving full escape, contact and target-usefulness proofs.
- Pair gameplay19 server/web upgrades with checked Hard metadata, immutable archived contracts
  and private replay13 bindings for CPU27 Easy/Standard or CPU28 Hard.
- Verify current profiles through deterministic all-board/lair episodes and real-worker
  scheduling diagnostics without treating legitimate safety refusals as test failures.

## 1.2.5 — 2026-11-01

- Let CPU players certify useful bomb placement with persistent burning Oil, while retaining
  Teleporter, visible-bomb, flame, full escape and mob-contact safety boundaries.
- Add production-paced worker/admission diagnostics and bind live CPU27/navigation3 in private replay12.

## 1.2.4 — 2026-11-01

- Let mobs escape across multiple future blast cells before stationary timed bombs detonate,
  using bounded time-aware routes, whole-footprint deadlines and conservative chain forecasts.
- Preserve older navigation policies and bind the new live navigation3 policy in private replay11.

## 1.2.3 — 2026-11-01

- Add random 900ms zoom-in, zoom-out and left/right camera transitions at genuine round starts
  and observed round/match results, with an exact return to the normal framing.
- Latch snapshot-free countdowns before React updates and keep reconnect, recovery and
  reduced-motion boundaries free of replayed camera effects.

## 1.2.2 — 2026-10-31

- Adopt the owner-supplied spike-pit and fire artwork with bounded palettes and seamless
  flame joins, preserving the sprite layout and character art.
- Add quiet retro footsteps and special-bomb cues, reduce overlapping sound volume and
  provide a persistent sound-effects volume control.

## 1.2.1 — 2026-10-31

- Light nearby terrain and characters from public fire, with a bounded pool and static
  reduced-motion presentation.
- Add six-frame flames, local ignition flares, rising embers and smoke to the shared artist
  sheet while preserving all previous artwork.
- Restore terrain, sprites, shadows and clear colour after WebGL context loss.
- Reduce current gameplay validator code size while retaining exact canonical compiler
  parity and unchanged historical validators.

## 1.2.0 — 2026-10-31

- Add contact-triggered spike pits with configurable warning and raised durations, normal
  Shield/Heart protection, 3D phase tiles and default-on shared lobby controls.
- Teach CPU26 and lair mobs to respect pit timing and contact; retain bounded planning,
  exact input replay and closed historical gameplay contracts; prevent planting work
  exhaustion when storms and pits are enabled together.
- Activate paired gameplay18/rules10 clients and rooms, including checked reconnects,
  immutable round layouts and shared Rust/browser conformance.

## 1.1.8 — 2026-10-31

- Add explicit opt-in rules10 spike-pit simulation, preserving older profiles: phased contact
  damage, protection, mob respawns, destination-only teleport contact and atomic tick rollback.

## 1.1.7 — 2026-10-31

- Add dormant spike-pit timing, contact and symmetric placement primitives, with checked
  deadlines, bounded configuration and no changes to existing game rules or generation.

## 1.1.6 — 2026-10-31

- Leave small cosmetic blood pools at visible player and mob deaths after knockout sprites
  disappear; retain bounded per-round decals without changing gameplay or hidden-position privacy.

## 1.1.5 — 2026-10-31

- Adopt the owner-supplied retro arena textures: tan sandstone floors, bolder stone and brick
  maps, and distinct lair surfaces, preserving every non-material sprite and manifest entry.

## 1.1.4 — 2026-10-31

- Keep characters visible beneath compact Remote Armed and Invisible Bombs badges instead
  of covering their uniforms with full-size item sprites.
- Restore recognizable 3D lairs with upright barred entrances and distinct stone bodies,
  replacing overlapping ordinary pillar geometry at their cells.

## 1.1.3 — 2026-10-31

- Adopt the owner-supplied polished arena sheet: refined 3D surface maps and death poses,
  preserving dimensions, anchors, animation contracts and directional character artwork.

## 1.1.2 — 2026-10-31

- Keep knockout sprites readable over ordinary blast flames and burning Oil while preserving
  ground shadows and visible hazards around the body.

## 1.1.1 — 2026-10-31

- Add four-frame knockout animations for all four player uniforms and mobs, with short static
  reduced-motion cues, recipient-safe positions and no replay across admission/reset boundaries.
- Append twenty editable death poses to the shared sheet, preserving existing sprites and
  material maps; validate their palettes, alpha, anchors and native playback/expiry.

## 1.1.0 — 2026-10-31

- Replace production arena drawing with Three.js/React Three Fiber: textured, chamfered 3D
  terrain, grounded pixel-art billboard characters, lighting and restrained retro finishing.
- Add ten artist-editable material texture slots to the shared sheet while preserving all
  previous frame pixels and contracts; retain Pixi as an isolated artwork/reference tool.
- Preserve recipient visibility, snapshot-only timing, controls, reduced motion and graphics
  lifecycle; add native 3D colour, removal, reset and context-recovery acceptance.

## 1.0.6 — 2026-10-31

- Fix CPUs remaining at a farming approach tile when a safe bomb cannot currently be
  certified. Reposition using certified movement and temporarily defer the unproductive
  target, with CPU25 identity and archived CPU24 behavior retained.

## 1.0.5 — 2026-10-31

- Add CPU24 strategic objectives with exact subjects, explicit phases, stable commitment,
  bounded progress deadlines and intent retained through safe route replanning.
- Direct farming/combat bombs at the committed subject; collecting an upgrade no longer
  permits unrelated opportunistic bombing to replace the objective.
- Add operator-enabled, participant-authenticated CPU intent diagnostics and an opt-in EN/PL
  developer overlay, with recipient privacy and no gameplay protocol change.

## 1.0.4 — 2026-10-31

- Improve CPU goal persistence and cycle avoidance, seek productive crate-clearing positions,
  and consider more certified bomb opportunities before falling back to navigation.
- Fix mobs repeatedly reversing back into a dangerous tile instead of completing their escape.
  Preserve archived mob navigation and CPU policies with explicit AI identities and private
  replay9; public gameplay17 and rules9 geometry remain unchanged.

## 1.0.3 — 2026-10-31

- Fix CPUs stopping beside exposed pickups by retaining their checked one-update movement
  lease, then stopping and replanning from the collected item state. Cover lairs enabled and
  disabled; identify the corrected policy as CPU22 and retain CPU21 replay8 compatibility.

## 1.0.2 — 2026-10-31

- Limit each lair to one living mob; start its replacement delay after that mob dies and
  display occupied versus waiting lairs without a multi-mob capacity setting.
- Make living players solid across movement, turns, Bracelet shoves and Teleporter swaps,
  with deterministic contention and CPU navigation that respects visible player blockers.
- Make CPUs seek safe firing positions against every visible rival, including other CPUs,
  using the equipped bomb geometry while preserving checked escape routes and bounded work.
- Adopt the supplied stone-wall sprite sheet inside the existing atlas layout, retaining all
  frame IDs, anchors, player variants and animation definitions.
- Make mines extra single-use weapons that occupy no ordinary bomb slot and cannot refund or
  increase ordinary capacity when triggered or destroyed.
- Activate gameplay17/rules9/CPU21 together, with private replay8 and closed historical
  contracts retained for deterministic compatibility.

## 1.0.1 — 2026-10-30

- Fix CPUs becoming stranded on their own bombs when concurrent rival planting invalidates
  their escape routes; replan movement with fresh bomb, storm and mob-contact checks, including
  prompt short escapes on compact boards and guidance that avoids occupied bomb cells.
- Retain contact leases across scheduled CPU stops and preserve valid bomb-origin recovery
  when contact checks invalidate movement. Identify the corrected live CPU as policy20 while
  retaining accepted-input replay compatibility with archived policy19 records.

## 1.0.0 — 2026-10-30

- Publish the first 1.0 milestone: two-to-four-player human/CPU arena matches, three board
  sizes, all 22 requested items, animated pixel art, storm clouds and pursuing lair mobs.
- Promote the verified v0.3.118 gameplay as the 1.0 baseline, retaining gameplay16/rules8/CPU19
  compatibility and the existing in-memory session, upgrade and rollback limits.

## 0.3.118 — 2026-10-29

- Activate gameplay16/rules8/CPU19 across all supported boards and human/CPU lineups, with
  lairs enabled by default alongside the storm cloud and complete item catalogue.
- Add atomic lobby lair interval/cap controls and integrate all-on/off, restore and classic
  presets while retaining disabled choices and the first-start editing lock.
- Render indestructible lairs and authoritative moving/frozen mobs with directional sprites,
  recipient privacy, reconnect/rematch cleanup and reduced-motion support.
- Bind client rule changes and reconnect baselines to monotonic settings revisions.
- Retire new post-result transport losses without extending reconnect grace or invalidating
  the remaining players' room; preserve reservations established before the final result.

## 0.3.117 — 2026-10-29

- Add checked gameplay16 lair configuration, publication, recipient observations and native
  Rust/browser conformance while keeping the live endpoint on gameplay15.
- Add bounded CPU19 mob/spawn contact leases beside bomb escape proofs, pickup handoffs and
  conservative Teleporter landing guards, retaining closed historical policies.
- Add atomic rules8 roster settings and private replay7 with deterministic mob reconstruction
  from accepted player inputs, retaining closed historical replay formats.
- Append a lair tile and four directional mob sprites without changing prior source pixels or
  atlas metadata; include validated artist guides and provenance.

## 0.3.116 — 2026-10-29

- Add dormant rules8 lairs with configurable spawn intervals and living-mob caps, deterministic
  layouts, bounded pursuit, shared bomb avoidance and fixed-point collision.
- Compose NPC contact with Shield/Heart, Bracelet, teleportation, mines, Stopwatch, fire and Oil;
  preserve old profiles and rollback the full state on timer/entity exhaustion.

## 0.3.115 — 2026-10-29

- Enable gameplay15 and rules7 for every supported human/CPU lineup and board, with the
  roaming storm cloud enabled by default and controlled by forming-lobby feature presets.
- Render authoritative weather with an independent slowdown timer, recipient privacy and
  reduced-motion support; append the cloud to the artist sheet without changing earlier frames.
- Publish explicit settings-editing grants and preserve the first-start lock across rematches;
  reject archived protocol clients before credential claim.
- Restore pre-match human-seat replacement after explicit leave or reservation expiry while
  retiring old capabilities and preserving the original creator's authority boundary.

## 0.3.114 — 2026-10-29

- Add dormant gameplay15 environment contracts with checked lifecycle, recipient privacy,
  physical-world binding and shared Rust/browser conformance fixtures.
- Pair rules7 with bounded CPU18 observations, storm-aware movement and escape certificates,
  ordinary clear-board pickup navigation, and the established Easy cadence.
- Add private replay6 and atomic environment settings/recovery adapters while retaining closed
  historical profiles. Live gameplay remains v14 until paired presentation activation.

## 0.3.113 — 2026-10-29

- Add dormant rules7 storm-cloud simulation with deterministic nonblocking motion, independent
  randomness and swept contact that refreshes a three-second, nonstacking half-speed effect.
- Compose cloud slow with existing curses while preserving residual movement, overflow
  atomicity, rollback and all legacy live/protocol/replay profiles.
- Expose headless environment getters and shared physics for paired consumers; keep live
  activation disabled until the new contract, CPU certificate and presentation are ready.

## 0.3.112 — 2026-10-29

- Add four-pose walking cycles for every direction and uniform, retaining the established
  heads, colors and foot anchors while animating passing legs and counter-swinging arms.
- Add three timed-bomb shell drawings selected from the authoritative fuse phase, with
  neutral paused/reduced-motion states and unchanged remote/contact handling.
- Extend the shared artist sheet with 38 append-only frames; preserve all 111 previous frame
  rectangles and keep generated runtime artwork within the existing texture budget.

## 0.3.111 — 2026-10-28

- Pulse timed bomb shells faster as their authoritative fuse approaches detonation, including
  Short Fuse and Long Fuse; preserve static paused, remote, landmine and reduced-motion states.
- Keep shell motion independent of shadows, pause cues and collision, with real WebGL
  comparisons at both device pixel ratios and unchanged canonical sprite-sheet pixels.

## 0.3.110 — 2026-10-28

- Enable custom 11×9, 13×11 and 15×13 boards for two-to-four-player human/CPU lineups;
  retain 15×13 defaults for quick duel and Solo, with immutable room geometry.
- Route smaller rooms through rules6, generator4 and policy17 while preserving existing
  15×13 profiles and exact historical behavior.
- Adapt CPU forecasts, routing, Power/Punch geometry and work accounting to board size;
  certify complete private/world/event coordinates before recipient filtering.
- Add strict private replay format5 through shared replay machinery, preserving literal
  format4/5 version identities and keeping production recording/export disabled.

## 0.3.109 — 2026-10-28

- Add checked arena geometry for the existing 11×9, 13×11 and 15×13 board presets while
  preserving the legacy 15×13 constructor and historical simulation profiles.
- Apply board dimensions to authoritative movement, public views, Power blasts and wrapped
  Punch landings; introduce generator 4 without changing generators 1–3.
- Keep live room creation on 15×13 until CPU, checked publications and clients are paired.

## 0.3.108 — 2026-10-28

- Activate live two-to-four-player human/CPU lineups on gameplay v14, with at least one
  human, per-seat private admissions, CPU policies, reservations, results and rematch.
- Preserve two-player rules/policy behavior through checked v14 encoding and one shared
  capacity-limited registry; keep legacy live entrypoints test-only.
- Add configurable lobby controllers, distinct four-player HUD/uniforms and real browser
  tests for higher-seat movement, reconnect, canonical scoring and consensual rematch.
- Version diagnostics to v2 with a truthful four-player match ceiling while preserving
  the exact closed v1 archive and the separate 16-connection diagnostic limit.

## 0.3.107 — 2026-10-28

- Add a test-only format-4 recorder/replayer for configured multiplayer accepted inputs,
  checked policy-17 provenance and independently derived per-round simulation randomness.
- Verify exact 2–4-player state/RNG replay, departures, grace/rematch transitions, admission
  and input fencing, physical-round markers, memory bounds and incomplete construction.
- Keep production replay recording/export disabled and historical formats 1–3 unchanged.

## 0.3.106 — 2026-10-28

- Add rules-aware private CPU observations for two-to-four actors and up to 32 bombs,
  preserving historical two-actor/16-bomb behavior and archived observation contracts.
- Add explicit multiplayer policy v17 Easy/Standard controllers with isolated planning,
  cancellation, memory and RNG; keep live policy v16 profiles and semantics unchanged.
- Certify multiplayer Punch and Bracelet tactics against every relevant rival, hidden
  uncertainty, third-party blockers and counter-shoves, with participant-four regressions.

## 0.3.105 — 2026-10-28

- Add a dormant roster lifecycle and server runtime with two-to-four-seat inputs, checked
  v14 publications, personal admissions, creator authority and per-seat CPU intent fences.
- Preserve truthful reservations, original participants, physics-first departure settlement,
  three-update snapshot batching, atomic CPU/human publication and frozen shutdown outcomes.
- Derive private per-round simulation seeds from an independent, redacted OS root with
  pinned versioned ChaCha20 vectors; live two-player routing remains unchanged.

## 0.3.104 — 2026-10-28

- Define dormant gameplay v14 with checked two-/three-/four-seat room configuration,
  canonical roster/scores, bounded messages and generated browser contracts.
- Certify complete private simulation facts before recipient filtering, including cloak,
  Invisible Bombs, Oil, timed effects, forced movement and individual Teleporter history.
- Keep live gameplay on v13 until paired runtime/browser activation; archived contracts remain closed.

## 0.3.103 — 2026-10-28

- Enable multiplayer Punch and disjoint Bracelet shoves with common-world arbitration,
  explicit pusher/victim reports and strict archived-capture compatibility.
- Complete the 22-item headless multiplayer profile with independently seeded, replayable
  Teleporter selection, bounded unbiased sampling and redacted private randomness.
- Add canonical inactive-participant round construction and atomic same-tick departure
  elimination while preserving completed physics, owned bombs and historical duel behavior.

## 0.3.102 — 2026-10-28

- Enable 19 shared optional-item mechanics in three-/four-player headless states, with direct
  higher-seat action, effect, damage, contention and recipient-privacy regressions.
- Add deterministic generator v3 with reflected terrain/items, four protected corner exits,
  round-based three-player corner omission and bounded same-roster fallback.
- Add checked immutable human/CPU roster and board-size domain contracts while preserving
  two-player live rooms and explicitly rejecting unavailable generation sizes.

## 0.3.101 — 2026-10-28

- Add checked two-/three-/four-participant headless state, canonical seat ordering,
  participant-sized simulation storage and survivor-based outcomes under dormant rules v6.
- Rotate simultaneous-action priority across real participants; reject nonparticipant input
  before mutation and publish event audiences to the configured headless roster.
- Keep historical two-seat protocol/lifecycle entry points closed, rejecting unsupported
  seats and reports explicitly; additional live rooms and optional-item activation are separate.

## 0.3.100 — 2026-10-28

- Adopt the owner-supplied third/fourth-player uniform redraw, preserving all existing atlas
  geometry and the original 95 frame pixels while matching the established character style.
- Document a bounded 48-color artist palette and retain transparency, frame and color-family
  regressions; remove the duplicate source PNG from the repository root.

## 0.3.99 — 2026-10-28

- Make CPU seat identity explicit through controller memory, recipient validation and ordinary
  runtime input, retaining the current two-seat solo behavior and authority boundary.
- Add forest-green and plum-purple uniform appearances, with directional walk frames and
  distinct headgear, to the shared artist atlas; preserve all existing artwork and anchors.
- Prepare the atlas and diagnostics for four appearances without activating additional live seats.

## 0.3.98 — 2026-10-27

- Add Easy and Standard solo selection with server-owned profile metadata and reconnect/rematch retention.
- Give Easy a bounded pause between ordinary clear-board navigation decisions while sharing
  hazard checks, escape execution and planning limits with Standard.
- Introduce gameplay wire v13 for difficulty metadata, retaining the Standard-only v12 archive
  and historical accepted-input replay profiles.

## 0.3.97 — 2026-10-27

- Let the CPU seek Punch or Bracelet when unequipped or holding Kick, below useful upgrades
  and buffs in its goal priorities.
- Retain held tactical equipment through deliberate navigation, allowing duplicates and
  preserving Heart and Wall Pass protections.
- Identify the policy as UtilityV15; retain V1–V14 accepted-input replay and wire v12.

## 0.3.96 — 2026-10-27

- Add a checked held-Punch tactic with one common escape for successful relocation and
  no-op outcomes, preserving the bomb's actual identity and fuse.
- Derive a narrow recipient-footprint barrier from bomb collision rules, keeping lethal
  checks and permanent exit consumption intact.
- Schedule certified Equipment actions at their exact checked tick and select the unchanged
  branch when input is rejected, without retrying or entering legacy Bomb escape mode.
- Identify the policy as UtilityV14; retain V1–V13 accepted-input replay and wire v12.

## 0.3.95 — 2026-10-27

- Add a bounded held-Bracelet tactic that attempts ordinary contact shoves into existing
  visible fire, backed by a certified safe CPU movement pulse.
- Carry the tactic's public-fact guard through admission and execution; rival invisibility,
  countershove equipment, bombs or exposed pickups withdraw the tactic.
- Identify the changed policy as UtilityV13, retaining V1–V12 accepted-input replay identities
  and the unchanged v12 room protocol.

## 0.3.94 — 2026-10-27

- Align ordinary CPU navigation before perpendicular turns outside the configured tolerance,
  preserving its target and using normal movement rules and bounded pulses.
- Add physical-progress regressions for both recorded queued-driver stalls, with deterministic
  traces and exact accepted-input replay.
- Identify the steering change as UtilityV12; retain V1–V11 accepted-input replay identities
  and the unchanged v12 room protocol.

## 0.3.93 — 2026-10-27

### Fixed

- Resume CPU goal decisions after a stationary hazard route observes a real clear gap,
  requiring validated pose, confirmed Stop and fully visible expired danger before completion.
  Keep movement, planting and origin recovery on their existing execution paths.

### Changed

- Identify clear-gap route completion as UtilityV11; retain V1–V10 accepted-input replay
  and the unchanged v12 wire shape.

## 0.3.92 — 2026-10-27

### Added

- Add a separate full-round Solo reference matrix through natural results or the existing
  round limit, while retaining the unchanged opening workload.
- Verify generated CPU episodes by replaying accepted inputs through the existing engine,
  keeping replay checks separate from planner timing and preserving journal limits.

## 0.3.91 — 2026-10-27

### Fixed

- Recognize an exact certified placement for fresh escape recovery when an unrelated item
  appears in the first confirmation snapshot, retaining whole-scene route invalidation.
- Guide recovery toward a stable legal exit with strictly improving pulse endpoints,
  allowing turn alignment without repeated reversal or wallward movement.

### Changed

- Identify observed placement and directed escape as UtilityV10; retain V1–V9 accepted-input replay
  and the unchanged v12 wire shape.

## 0.3.90 — 2026-10-27

### Fixed

- Recover from interrupted confirmed planting with fresh bounded escape proofs, preserving
  narrow origin provenance until exit while retaining ordinary scene invalidation.

### Changed

- Identify confirmed-origin recovery as UtilityV9; preserve V1–V8 accepted-input replay
  and the unchanged v12 wire shape.

## 0.3.89 — 2026-10-27

### Added

- Add deterministic Solo evaluation against fixed human input scripts through actual queued
  planning, ordinary admission and generated arenas, with bounded work and independent seeds.
- Add an isolated release evaluation command reporting reproducible progress and work separately
  from planner timings; retain human playtesting and measured difficulty as follow-up work.

## 0.3.88 — 2026-10-27

### Fixed

- Resume CPU goal decisions after finite flame hazards instead of retaining an unnecessary
  full-horizon wait; keep the complete hazard forecast and existing execution safeguards.
- Allow ordinary CPU movement around static unlit Oil while preserving its collision checks.

### Changed

- Identify bounded responsiveness as UtilityV8, retaining V1–V7 input replay and wire v12.

## 0.3.87 — 2026-10-27

### Added

- Use enabled held Wall Pass for intact soft-block navigation and certified starts/traversal,
  retaining unknown-content fences after predicted destruction and strict dynamic hazards.
- Preserve useful Wall Pass equipment, legal planting openings and private concealed contents.
- Add native all-items CPU pickup/gear acceptance through the existing host-only seed fixture.

### Changed

- Identify known-block phasing as UtilityV7 while retaining V1–V6 input replay and wire v12.

## 0.3.86 — 2026-10-27

### Added

- Use held Piercing and Power charges with one escape proved against placed and absent
  outcomes, exact blast confirmation and presence-aware single-use consumption.
- Value supported weapon pickups with explicit duplicate and replacement behavior;
  score useful blasts through shared geometry, including Power diagonals and Piercing blocks.

### Changed

- Identify timed-weapon tactics as UtilityV6 while preserving V1–V5 input replay and
  the unchanged v12 wire shape.

## 0.3.85 — 2026-10-27

### Changed

- Score reachable useful pickups and goals with bounded static navigation, including
  detours and category-aware avoidance of curses, unsupported weapons and harmful replacement.
- Preserve harmless pickup transit and revalidate remembered movement against the same policy.
- Identify the navigation policy as UtilityV5 while retaining V1–V4 recorded-input replay
  and the unchanged v12 wire shape.

### Fixed

- Validate the authoritative Solo winner, survivor, score and status instead of assuming
  a particular winner against independently randomized CPU and arena seeds.

## 0.3.84 — 2026-10-27

### Added

- Prove one complete ordinary-bomb escape against both placed and absent outcomes,
  with temporal placement, consumed origin grace and absolute range/fuse modifiers.
- Retain early planting decisions until their exact admission update and continue the
  checked route after public placement confirmation or ordinary Bomb rejection.

### Changed

- Identify certified planting as UtilityV4 while retaining V1/V2/V3 accepted-input
  replay identities and the unchanged v12 wire shape.

## 0.3.83 — 2026-10-27

### Added

- Plan complete bounded CPU movement/waiting routes across exact execution-time lanes,
  using the shared pulse motion kernel and fixed stopped intervals between moves.
- Execute committed routes without further worker results; distinguish predicted scene
  evolution from new hazards and invalidate missed or rejected scheduled commands.

### Fixed

- Reject escape certificates that rely on temporary obstacle clipping when WallPass,
  soft-block destruction or Oil ignition lets the actual actor travel farther.

### Changed

- Identify the route policy as UtilityV3 while preserving recorded UtilityV1/UtilityV2
  inputs and the unchanged v12 wire shape. Broader planting proofs remain separate.

## 0.3.82 — 2026-10-26

### Added

- Share authoritative blast geometry with bounded recipient-visible forecasts of timed
  chains, separate burn intervals, bomb uncertainty and persistent Oil fire.
- Check short CPU movement/waiting pulses through their stopped safety window, with
  modifier-expiry arithmetic, explicit stationary assumptions and fresh-snapshot invalidation.

### Fixed

- Resume planning after invalidated bomb escapes and correctly confirm Stop after movement
  that ended between publications. Reject stale planting proofs when public facts change.

### Changed

- Identify the updated opponent as UtilityV2 while preserving UtilityV1 replay input support
  and the existing v12 wire shape. Multi-leg survival and broader planting remain future work.

## 0.3.81 — 2026-10-26

### Added

- Add a private solo match against an initial Standard CPU, with shared settings, automatic
  CPU readiness/rematch consent, running reconnect grace and human-owned room cleanup.
- Add bounded utility planning and committed bomb-escape execution through ordinary game
  input, preserving recipient privacy and independent randomness under worker contention.
- Add gameplay v12 mode/controller contracts and solo replay format-3 provenance while
  retaining archived wire contracts, replay formats 1/2 and disabled production recording.
- Add English/Polish Solo controls, CPU labels and browser acceptance for result, rematch,
  reconnect, authority isolation and narrow-screen accessibility.

### Changed

- Require explicit human-duel/solo mode when creating a gameplay room; server and browser
  must upgrade together. Keep existing rules, items, generation and two-human behavior.

## 0.3.80 — 2026-10-26

### Added

- Add pure CPU observation/intent contracts, bounded memory/work accounting, independent
  seeded randomness and separate world/decision identities for single-player integration.
- Derive CPU observations from the current recipient-filtered v11 projection, preserving
  cloak and Invisible Bombs privacy; exercise ordinary accepted inputs through replay fixtures.
- Define internal human/CPU controller profiles and document start, rematch, reconnect and
  permanent-departure policy. Playable solo admission and planning remain the next increment.

## 0.3.79 — 2026-10-26

### Changed

- Import the used Mantine stylesheet dependency closure in canonical order, preserve rendered UI, and ratchet the CSS gzip budget after measured savings.
- Record real React publication measurements and the decision to retain the current subscription model.

## 0.3.78 — 2026-10-26

### Changed

- Share equivalent expanded frame-bound builders, open-border test arenas and timed-effect browser helpers while preserving assertions, seeds and scenario identities.

## 0.3.77 — 2026-10-26

### Changed

- Enable exact optional-property semantics in web and tooling TypeScript, omit absent request/UI properties, and use correctly typed diagnostic and test events.

## 0.3.76 — 2026-10-26

### Changed

- Add optional pinned shell/workflow linting, verified dependency/tool cache reuse, selected terrain acceptance, narrow hidden-artifact uploads and the controlled OS-refresh policy.

## 0.3.75 — 2026-10-26

### Changed

- Bound Compose application memory/PIDs and Kubernetes ephemeral storage; reject weakened effective security contexts and invalid resource quantities in deployment checks.

## 0.3.74 — 2026-10-26

### Added

- Validate shared Rust-produced server frames across retained protocols and the browser, including recipient privacy and metadata mutation controls.

## 0.3.73 — 2026-10-26

### Added

- Exercise competing stable-capability resumes, canceled admissions and live socket takeover fencing in both submission orders.

### Fixed

- Fail early on invalid coverage caches and isolate official reports to the complete Cargo-selected instrumented executable set.

## 0.3.72 — 2026-10-26

### Added

- Share expanded client conformance fixtures across retained Rust parsers, schemas and the browser; add deterministic malformed-frame mutations and boundary regressions.

## 0.3.71 — 2026-10-26

### Changed

- Add reproducible registry/entropy admission measurements and real non-reading WebSocket recovery and shutdown regressions; preserve production locking and timeout policy.

## 0.3.70 — 2026-10-26

### Changed

- Use the canonical typed locale registry for stable raw game copy and i18next for
  interpolation, preserving current EN/PL text and timer/stack notation.

## 0.3.69 — 2026-10-26

### Changed

- Replace 24 equivalent Compose seed overlays with one explicit file selector; reject missing host seed files without creating directories, while preserving browser scenarios and fixture acknowledgements.

## 0.3.68 — 2026-10-26

### Changed

- Disable unused production replay journal allocation and replay-only capture work; retain
  explicit recorded fixtures, replay compatibility and complete exhaustive assertions.

## 0.3.67 — 2026-10-26

### Changed

- Add named admission projection and personal metadata inputs for v8–v11, preserve legacy
  Rust wrappers, and migrate the live caller without changing wire validation or ownership.

## 0.3.66 — 2026-10-26

### Changed

- Derive reserved item identities, bits, pickup declarations and total mappings from one
  private specification while preserving generation order, activation subsets and replay values.

## 0.3.65 — 2026-10-26

### Changed

- Name shared CSS color roles while preserving every resolved visual value, selector and layout.

## 0.3.64 — 2026-10-26

### Added

- Add an optional dry-run-first helper for aligned Cargo versions and dated changelog entries,
  with validation before writes and no hidden Git, publishing or check execution.

### Changed

- Reuse locked Cargo registry, Git and platform-specific target caches in Docker builds while
  rebuilding workspace targets to prevent stale source reuse.
- Add static OCI title, source and documentation metadata to runtime images.

## 0.3.63 — 2026-10-25

### Changed

- Separate authenticated commands from authentication at the server dispatch boundary and
  share equivalent per-frame send policy while retaining outer final-delivery deadlines.

## 0.3.62 — 2026-10-25

### Changed

- Reuse the existing Pixi scene mock in Diarrhea, Slow Foot and Reverse Controls tests,
  preserving their assertions and specialized renderer/atlas mocks.

## 0.3.61 — 2026-10-25

### Changed

- Capture production startup settings through a typed configuration, with redacted address/
  origin errors, preserved lazy database and OS-native paths, and an explicit empty-origin warning.
- Document standalone/container defaults and align Docker logging with Compose and Kubernetes.

## 0.3.60 — 2026-10-25

### Added

- Enable every configurable item by default in new live rooms; add All on/All off draft controls
  and restore all available items with match defaults, preserving existing and recorded settings.
- Show a recipient-only item bar with upgrade totals, equipment/weapon slots, active effect and
  Slow Foot stack timers, damage grace, and recent pickup announcements in English and Polish.

## 0.3.59 — 2026-10-25

### Changed

- Generate each retained browser gameplay item catalog from its own schema and reuse it in
  live settings and validation while preserving archived activation subsets.

## 0.3.58 — 2026-10-25

### Fixed

- Apply one shutdown deadline to HTTP serving and application drain so incomplete requests
  cannot keep the process waiting before the game/session drain budget starts.

### Changed

- Replace the adopted arena sheet with a Napoleonic redraw: an orange-and-white shako grenadier
  and a blue bicorne grenadier, repainted terrain, bombs, flames, Oil, pickups and status cues.
  The manifest, frame rectangles, pivots, anchors and texture budget are unchanged; the Oil
  Barrel scenario now pins the new Oil palette.
- Refresh gameplay documentation captures with the Napoleonic arena art.

## 0.3.57 — 2026-10-25

### Changed

- Move shared Rust wire-item types, effect validation, item projection mappings and bounded-number
  input into neutral protocol modules while retaining versioned public APIs and replay behavior.

## 0.3.56 — 2026-10-25

### Changed

- Share the common gameplay Playwright configuration while retaining each suite's exact
  timeouts, artifact paths, browser defaults and trace privacy policy.

## 0.3.55 — 2026-10-25

### Changed

- Share native desktop/mobile browser-context setup across equivalent acceptance scenarios,
  preserving independent sessions, viewport differences, reduced motion and scenario assertions.

## 0.3.54 — 2026-10-25

### Changed

- Apply the source-size guard to all current and future `e2e/*-tests` trees, with boundary,
  discovery and exclusion regressions wired into the repository gate.
- Aggregate simulation test declarations without changing production modules, private access,
  full test names or the executed test inventory.

## 0.3.53 — 2026-10-25

### Added

- Add bounded peer admission alongside process-global limits, strict opt-in immediate-proxy
  identity, outstanding-session quotas and credential-free aggregate denial telemetry.

### Changed

- Replace the adopted arena sheet with a full AI-generated redraw: chibi-proportioned actors with
  pompom/feather caps and flame/star marks, new terrain, bombs, gap-free flames, Oil, pickups and
  status cues. The manifest, frame rectangles, pivots, anchors and texture budget are unchanged.
- Run atlas gameplay parity on the packed procedural baseline so artist redraws no longer change
  its expectations; the production-renderer lifecycle checks still load the bundled source.

## 0.3.52 — 2026-10-25

### Added

- Enforce a static browser content policy after real HTTP/WS and HTTPS/WSS trials, using
  Pixi's static compatibility implementations and preserving Mantine's inline styling.
- Add executable CSP probes, directive-only observers and an isolated TLS browser relay;
  verify diagnostic context restoration and actual artist export-button downloads.

## 0.3.51 — 2026-10-25

### Changed

- Precompile the live gameplay and diagnostic browser validators while preserving schema,
  semantic/privacy and complete error behavior; check generated code/declaration drift before builds.

## 0.3.50 — 2026-10-25

### Fixed

- Add browser response hardening and revalidate HTML while caching content-hashed assets
  immutably; preserve API/WebSocket no-store responses.
- Keep throttled room operations connected, isolate create/join/resume budgets, and recover
  seats using bounded same-socket retries with an absolute ten-second client deadline.
- Return no-store problem responses for unknown API paths and unsupported methods, preserve
  route-specific `Allow` headers, and handle WebSocket HEAD requests without response bodies.
- Isolate diagnostic WebSocket connection and upgrade-rate limits from gameplay, enforce
  strict Origin/inbound/write guards, and drain both connection pools during shutdown.
- Show a localized recovery screen for application rendering failures.
- Run previously orphaned workflow/coverage-runner tests through the relevant local gates
  and reject stale installed web/E2E dependency versions before checking code.

- Patch the aligned Vitest/coverage tools and transitive URI parser; full npm audits report zero findings.
- Replace copied rate-bucket and browser semantic mechanics with shared implementations while
  retaining separate budgets and per-version contracts; retire the unused v3 browser application.
- Correct stale native Equipment-error coverage and make the socket-flood regression deterministic.

### Added

- Contributor/item-development guides, ADR index, retention policy and separate historical records.
- API convention/mutation guards, validated contract inventory and mapped browser scenario checks.
- Measured compressed-bundle limits and application-only coverage floors: Rust 90% lines,
  web 90% lines / 88% statements, functions and branches.
- Grouped routine dependency proposals with explicit entropy/generator pin rationale.

## 0.3.49 — 2026-10-25 (published)

- Use the canonical artist PNG/JSON for gameplay terrain, actors, pickups, bombs, flames and Oil.
- Reuse the validated pixel pipeline and shared scene behavior; preserve cached terrain,
  animation, reduced motion, visibility and renderer resource ownership.
- Fade completed status icons once, normalizing the previous per-stroke overlap blending while
  retaining pulse clocks and status visibility.
- Bundle artist inputs in normal web/Docker builds without requiring Chromium at build time.
- Add real-Pixi gameplay parity and lifecycle acceptance alongside the artist tooling suite.

## 0.3.48 — 2026-10-24 (published)

- Add the canonical editable arena PNG and stable-ID manifest covering 91 baseline drawings,
  four reserved entries, animation timing, pivots, aliases and compositions.
- Add reproducible template/export commands, optional individual slices, strict pixel/metadata
  validation, and a single padded/extruded nearest-neighbour Pixi atlas.
- Add an EN/PL artist workbench with composed arena proof, desktop/narrow reduced-motion
  checks, context restoration and export lifecycle regressions.
- Keep gameplay on the existing renderer pending the bounded v0.3.49 adoption. The baseline
  flame-frame gap is documented for the artist; this release preserves the existing drawings.

## 0.3.47 — 2026-10-24 (published)

- Add opt-in Oil Barrel arena objects with an eight-site lifetime cap, private delayed revelation,
  solid unlit collision, and passable fire that persists until the round ends.
- Preserve immutable explosion planning, typed Wall Pass exit grace, shared fire hazards, replay,
  terminal freeze and new-round reset without adding an inventory slot, timer, event or audio cue.
- Activate gameplay v11 with a 22-item catalog and all 4,194,304 settings masks, English/Polish
  presentation and a repeating-byte-31 browser scenario. Full checks and 32 scoped same-image
  Compose/Kubernetes cases pass, including persistent fire, real reconnect and silent restoration.
  Gameplay v11 requires older browser clients to reload. [Publish v0.3.47](https://github.com/liveweird/grenadiers/releases/tag/v0.3.47)
  from source `494f620cf5eb13f0f18d0bf13d91bc74291bb51b` and promote the accepted image locally.
- Optimize assertion-enabled test compilation while retaining overflow checks, exhaustive masks
  and official coverage accounting. The full 4,194,304-mask gate takes 7m53s; Rust coverage is 93.07%.

## 0.3.46 — 2026-10-24 (published)

- Allow applying the entire advertised item catalog by deriving the client limit from the authoritative room catalog.

- Add opt-in Bracelet equipment: moving into the other player shoves them at most one tile along
  the attempted direction, clamped by authoritative collision and hazard checks.
- Require separation and a fixed 30-tick cooldown after a successful shove while keeping the
  cooldown marker and forced-movement report private across admission, resume and replay.
- Extend gameplay v10 to 21 lobby switches and all 2,097,152 settings masks, with English/Polish
  presentation and a deterministic production-seed browser scenario. Integration with the
  published v0.3.45 parent is complete; scoped native acceptance and final checks are complete on
  the exact image. [Publish v0.3.46](https://github.com/liveweird/grenadiers/releases/tag/v0.3.46) from source
  `7b4b47cfdd7dea9efec9d3c2f2fd61f2c232ce54` and promote the accepted image locally.

## 0.3.45 — 2026-10-24 (published)

- Add opt-in Punch equipment: the remappable Equipment action moves the adjacent facing bomb to the
  next open three-cell wrapped landing while preserving its identity, ownership, blast and fuse.
- Keep the fixed 12-tick success cooldown and Punch history private across capture, admission,
  resume and replay; archived protocols reject those facts and no new wire field or event is added.
- Extend gameplay v10 to the twentieth lobby switch and all 1,048,576 settings masks, with
  English/Polish presentation and deterministic production-seed browser source on the published
  v0.3.44 parent. Local native acceptance completed on the exact image
  `sha256:3f13b26f7a4a41ba2e90b8cc9261c9e95a60eceeddf49504341e65258eb7d37d`: 26 Compose cases plus
  one Kubernetes case (27 total), all with zero retries. The same image is promoted locally.
  Published source `5be42456cee80e06e2f138bdfd458ef821bb34c2` has tree
  `94f83a7650e2c57955103d91060af10b1a2f439c` and annotated tag object
  `0e6224643ce85bf8f0a77894dcb929ab2655e397`.

## 0.3.44 — 2026-10-24

- Add opt-in Kick equipment: walking into a stationary Timed or Remote bomb starts authoritative
  one-cell motion on the next update and every ten updates until blocked; Contact mines never move.
- Preserve bomb identity, owner, blast and fuse while keeping motion and stopped Kick history private
  across capture, admission, resume and replay; archived protocols reject that provenance.
- Extend gameplay v10 to the nineteenth lobby switch and all 524,288 settings masks, with
  English/Polish presentation and deterministic production-seed browser source.
- Source `cb70cba891ed972380f30f52133622ce36fd9ee8`, tree
  `5be27219ba749d2811396d6f84af7d31f528a692`, passes fresh source-bound gates: each Rust profile
  passes 763 core and 210 server tests with four documented ignores, all 524,288 masks complete,
  and the web gate passes 1,059 tests across 66 files with 57 static scenarios. Configured security
  passes with three affected moderate packages, six GHSA advisories and no high or critical
  findings. Fresh image `sha256:8ff3005861127f8ac57cc32f7e6c72ce5fa996fe628ad48426dbb8cf133e1af9`
  passes 56 Compose plus 56 Kubernetes cases with zero retries or carried results: 54 reports, 126
  PNGs, 44 runtime records, 22 Kubernetes identities, 21 fixtures and 42 seed records. Independent
  audit, result/binding review and durable post-seal review are clear under seal
  `94c60dac44c639f7e9a214061e9daf9475628126d15526346ed7be2ce4c9a947`.
- Publish source `f32fd86d8f0c7c4bebba8fa60d1c66c65d1a174a`, tree
  `a0f2addb9204c40b4b30be2830fde4df368f019c`, through annotated tag object
  `c5b1ab6d4cad94ba2f16614103903067745c5179`, and promote the accepted image locally.

## 0.3.43 — 2026-10-24

- Add opt-in Wall Pass equipment for movement through breakable blocks while hard walls, bombs,
  contact, fire and placement rules remain authoritative.
- Preserve private per-block exit grace across equipment replacement and reconnect without adding
  a wire marker, timer or public concealed-content cue.
- Extend gameplay v10 to the eighteenth lobby switch and all 262,144 settings masks, with pinned
  archive rejection, English/Polish presentation and deterministic production-seed browser source.
- The published v0.3.42 source parent is integrated. Fresh source-bound gates pass on source
  `11d0dc7e39e8e2cafcf70c1548be339f52c740ab` (tree
  `655c7d8a80b4dd3fdd3b232534c2cbaa45b054cc`): every debug, release and coverage profile passes
  711 core and 209 server tests with four historical ignores, the web gate passes 797 tests across
  64 files, all 56 scenarios pass, and all 262,144 masks complete in each Rust profile. Rust line
  coverage is 92.358954%; web statement/branch/function/line coverage is 95.24/90.88/96/97.66%.
- Correct the Zod advisory by pinning 4.6.6 in the web and E2E lockfiles. Parallelize only the
  independent English match-result inspections, preserving all 43 assertions, three screenshots,
  fixtures, cases and budgets. CI-only fixes complete bounded procfs metadata reads and create the
  coverage export parent when `CARGO_TARGET_DIR` is external; they do not claim a Chrome I/O cause.
- Correct GHSA-834v-8h66-3h79 in candidate `5dbcd58e920f852a8036c4bf741e26517793b072`
  by updating the development-only Happy DOM dependency from 20.14.5 to 21.0.4. The fresh web gate
  passes 797 tests across 64 files with unchanged coverage, and the complete configured security
  gate passes with three moderate development advisories and zero high or critical findings. The
  first PR #104 head (`98dffe5`) failed security in push run `40050321682` and PR run
  `40050338206`; that failure is preserved as history and superseded by the published delivery.
- At the `2026-10-24 01:00 UTC` native checkpoint, exact image
  `sha256:577abb32958e45912f35a7f6ae68dd624deb6515d2b4d55519942c44436a2a01`
  passes all 55 Compose plus 55 Kubernetes cases with zero retries or carried passes: 52 reports,
  122 PNGs, 42 runtime records, 21 Kubernetes identities, 20 fixtures, 40 seed records and all 80
  latency samples below 250 ms. Independent audit `25e48638872f7b61fd64c28af30abf5e44910cf29e3e8356246236991819380e`
  and result review `c8652f4e67852002db9e49e2766481e6c58b071d3e93bbb7866bfd6c5194848d`
  are clear. Binding review `7c6eda746a703f599ced928798750f05478b78dbf5fc387d03fbe5adac551d46`
  is clear. Sealer root `96118` completes with consumed exit zero; final manifest
  `3ac5e05ccee94c7716376ca9383c75acc924b772447499c6a0dbd857f68ec15c` authenticates 2,665
  payloads, while seal `31fe5eef2900a0229d002e45b5a310888f3915829db0aaf23bc3535a8eea5e2c`
  is durable. Independent post-seal review
  `5d253559ba95a9d30fc83f16fd0786a6d283356d892f26abed3611771588d33f` is clear. Eighteen requested items are native
  verified; Kick, Punch, Bracelet and Oil Barrel remain.
- Publish source `c086f719ea470b9fe24963adef84b5e3bdf3e17a`, tree
  `d74fad8a1c870f2834fca48f80ea4e38f0c512d9`, as
  [v0.3.43](https://github.com/liveweird/grenadiers/releases/tag/v0.3.43) through annotated tag
  object `c8395fd7dcc5701842644967802e61c76211931c`. Candidate push/PR runs `40051959641` and
  `40051963999`, master run `40053637247`, and tag run `40055400664` pass all ten jobs, 55 browser
  cases and 262,144 masks per Rust profile on their first attempts. Promote accepted image
  `sha256:577abb32958e45912f35a7f6ae68dd624deb6515d2b4d55519942c44436a2a01`
  in container `d7f68cc89bfc87d06c202fbedae78c1892f54ea3ccdc6571fee0d1c5ea2f4240`.
  The 110 native passes remain attributed to `11d0dc7`; reviewed artifact equality bridges
  corrected `5dbcd58` to the published source through eight documentation-only changes without
  claiming unchanged Docker inputs, a new Rust compilation or new native execution. Eighteen of
  22 requested items are published.

## 0.3.42 — 2026-10-23

- Add opt-in Teleporter pickups that atomically swap both living players only when both complete destination footprints are safe; unsafe pickups are consumed without moving either player.
- Publish a persistent nullable `lastTeleportTick` position epoch in gameplay v10 so clients snap an authoritative swap without fabricating walking or audio.
- Add the seventeenth lobby switch, all 131,072 settings masks across debug, release and coverage profiles, replay and archived-v9 guards, English/Polish cues, and a deterministic production-seed browser scenario. Source checks cover 689 core, 208 release server and 657 web tests.
- At `2026-10-23 04:37 UTC`, source `880fff7c67269f2886746b45239cd888576832f4` and image `sha256:8ae9818d27c4345bceec6dad77f02e21ee7148626efded48c421d86421285477` pass all 54 Compose plus 54 Kubernetes cases with zero retries or carried passes. Independent audit `0dbb15b27d5a23eae680ca9cfa2d9766a7e64e173f5f8652fd753b4611135521` and result review `cf3380353ca06f36cc61f67c8898ed766d6263bdc6108e003a0a9ac17da4923c` are clear; durable manifest `d81c0923f5a3d0a50208fe43a12412f60ca09e2fddfc1c6aabfb793779676b7f` authenticates the sealed evidence. Hosted candidate, merge, tag, publication and promotion checks remain pending at that native checkpoint.
- Publish merge `0ff1512c5a8fdbd1e1b16583ae7791e668bf070b` (tree `b4201abe9546d22b26b3231506d1e2ab6b1d3613`) as [v0.3.42](https://github.com/liveweird/grenadiers/releases/tag/v0.3.42) through annotated tag object `ea3930a3490fb483de46692e1009743e20c61648`. Master run `39982027955` and tag run `39984896509` independently pass all nine jobs, 54 browser cases and 131,072 masks on their first attempt. Promotion root `84311` exits zero and serves the exact accepted image in container `0a3bcbac08bc2c2cf46365917a3719d3c5e522c4555234da8e1f661f6edcf214`.

## 0.3.41 — 2026-10-23

- Add opt-in Invisible Bombs with a 600-physical-tick refreshable curse that hides every live bomb from the affected recipient while preserving collision, capacity, chains and public flames.
- Capture placement and detonation audiences at emission, intersecting Cloak ownership privacy with blinded seats, including events visible to neither recipient.
- Add the sixteenth lobby switch, all 65,536 v9 settings masks, replay and archived-v8 guards, English/Polish cues, and a deterministic production-seed browser scenario.
- Correct Chromium startup evidence handling with a bounded complete-line endpoint parser, redacted diagnostics and cleanup that preserves the original launch failure. Startup, visibility and shutdown deadlines, Chromium flags, retries and gameplay assertions are unchanged.
- Source `eb0b756df43fdd896cf87573a5224e4eb5f659a3` passes fresh repository, E2E, scenario, startup-parser, server-mask, mirror and current security checks. A single headed diagnostic passes with zero accepted cases. The typed gate assembly retains authenticated Rust/web computations from original source `035c6a1` under an independently reviewed input-equivalence proof; it does not relabel them as executions on the new source.
- Source-bound native root 40405 completed with consumed exit zero: all 53 Compose plus 53 Kubernetes cases, 48 reports, 114 PNGs, 38 runtime records, 19 Kubernetes identities, 18 fixtures and 36 seed-mode records pass with zero retries or carried passes. The facts bind image `sha256:d063462c3130e3c8653734da72e8dfd6785b0c036e9579d9046cee884ccd9f82`; independent audit and result review are clear under SHA-256 values `b0c72b1ff651257930f0db8df9db3cfc1274bd6882f142336e508e699c41097e` and `0cff7c9dd3bd4895cfcb426f340eca146b8c9627a55bac04c01111819b9008be`. The durable seal byte-verifies 2,503 payloads, 2,504 files and 272 directories under final manifest `25e8d3753b24a5dca94028880922b220afd26a6a8035ac5f14c4db619269d813`; independent seal review is clear. PRs 89 and 90 contribute zero hosted cases, and no v0.3.41 publication or deployment is claimed at that historical checkpoint.
- Add bounded CI-only process observations for the headed visibility check and preserve Xvfb error output in failure artifacts. Post-merge run 39870771097 failed before CDP startup; its cause remains unknown. The observer does not change browser flags, assertions, retries or deadlines. Native evidence remains bound to original source `eb0b756`; fresh hosted checks are required for the observer revision.
- Prepare the installed full Chromium distribution with one bounded file pre-read immediately before the headed visibility check, and collect bounded fault, I/O, memory and pressure diagnostics. This targets observed kernel page waits without changing browser invocations or test budgets; the underlying file/storage cause remains unproven.
- Publish commit `f5c4adf66f8af9a5ef66b48f9230d17aea14f1d5` as prerelease tag `v0.3.41`. Distinct post-merge run `39879618476` and tag run `39881306987` each pass all nine jobs, 53 browser cases and 65,536 settings masks. The sealed native image `sha256:d063462c3130e3c8653734da72e8dfd6785b0c036e9579d9046cee884ccd9f82` is promoted locally with consumed exit zero.

## 0.3.40 — 2026-10-21

- Add opt-in Stopwatch with a 180-physical-tick refreshable effect that freezes the living opponent's voluntary actions while ordinary simulation and network clocks continue.
- Pause every Timed bomb once per affected update using checked captured-fuse provenance; preserve untimed Remote and Contact bombs, fire chains, Diarrhea and transactional rollback.
- Add the fifteenth lobby switch, all 32,768 v9 settings masks, replay and archived-v8 guards, English/Polish cues, and a deterministic two-window production-seed browser scenario. At the 21 October 2026 20:56:41 UTC native checkpoint, corrected source `fa25467` passed full debug/release/coverage gates and fresh 52 Compose plus 52 Kubernetes cases with zero retries or carried passes. Independent raw audit is clear and 2,434 payloads are durably sealed; hosted CI, PR/merge, publication, tag verification and promotion remained pending at that checkpoint.

## 0.3.39 — 2026-10-21

- Check responsive result geometry atomically in stable running state before movement or bomb placement; preserve both grids, bounds, viewports and all accessibility assertions.

- Add the paired gameplay-v9 server/browser contract. Visible actors now require
  `voluntaryActionsFrozen`, published as `false` until Stopwatch activation; hidden actors retain
  their exact privacy-preserving shape.
- Preserve Expanded-v5/generated-v2/journal-v2 identity, all fourteen available items, all 16,384
  masks and existing simulation behavior. Gameplay-v8 remains archived and rejects v9 connections.
- Integrate published v0.3.38 accepted raw parent `04c070c5` and its exact tree `d1dc83fc` while
  retaining the reviewed gameplay-v9 foundation byte-for-byte outside the eight parent
  documentation/capture paths.
- At the 21 October 2026 18:44:23 UTC native acceptance checkpoint, source `272b950` and image
  `9a4dc108` passed 51 Compose plus 51 Kubernetes cases with zero retries or carried passes.
  Independent raw audit is clear and the evidence is durably sealed. v0.3.39 had not yet been
  normalized, pushed, merged, published or promoted; candidate, post-merge and tag CI remained
  pending.

## 0.3.38 — 2026-10-21

- Add opt-in Invisibility Cloak with a 600-physical-tick refreshable actor-privacy effect.
- Publish exact hidden actors and event-time private attributable cues while retaining public bombs, hazards, elimination and results.
- Add the fourteenth lobby switch, checked asymmetric v8 publication, replay coverage, English and Polish cues, and a deterministic compositor-based browser scenario. Corrected source `1c6724f` passes a fresh 51 Compose plus 51 Kubernetes matrix with zero retries or carried passes; the independent raw audit is clear and 2,298 evidence payloads are sealed and durably byte-verified.
- Preserve the 20-minute browser-job limit by dividing complete coverage between item and classic jobs using one verified image. The complete 320px HUD layout proof now runs in stable Running before gameplay and restores 390px afterward. No timeout, threshold, sample count, retry policy or product behavior was relaxed. At the 21 October 2026 16:47 UTC native acceptance checkpoint, both seven-job candidate workflows, merge/post-merge CI, publication, exact-image promotion and tag CI remained pending; v0.3.38 was not published.

## 0.3.37 — 2026-10-21

- Correct Remote/Landmine rolling-history assertions using causal placement IDs; preserve Piercing/Power CI diagnostics. Fresh corrected-source acceptance passes 100/100 Compose/Kubernetes cases, independently audited and sealed; both new five-job candidate workflows and the five-job post-merge workflow pass all 50 browser cases; PR 83 is merged, v0.3.37 is published, and its accepted image is deployed locally.
- Add opt-in Landmine as a passable, untimed Standard bomb that detonates on swept actor contact after per-actor exit grace.
- Preserve movement ordering and immutable explosion planning: accepted contact wins, while fire and other blasts silently destroy untriggered mines without extending rays.
- Add the thirteenth lobby switch, checked v8 state and events, replay coverage, English and Polish pressure-plate cues, and a deterministic production-seed browser scenario. Fresh same-image acceptance passes 50 Compose and 50 Kubernetes cases with zero retries; the raw audit is clear and evidence sealed. Both candidate workflows and post-merge CI pass five jobs and all 50 browser cases; v0.3.37 is published and its accepted image deployed locally.

## 0.3.36 — 2026-10-21

- Add opt-in Remote Bomb as a one-charge weapon whose placed bomb waits without a fuse for its owner's next manual bomb action.
- Preserve fire and chain detonation, transactional action resolution, one armed bomb per owner, and independent replacement weapons.
- Add the twelfth lobby switch, checked v8 state and events, replay coverage, English and Polish cues, and a deterministic production-seed browser scenario. Fresh same-image native acceptance passes all 49 Compose and 49 Kubernetes cases with zero retries; the evidence audit is clear and sealed. Both five-job candidate workflows and the five-job post-merge workflow pass all 49 browser cases; PR 82 is merged, the source release is published, and the accepted image is deployed locally.

## 0.3.35 — 2026-10-20

- Pin Vite 8.3.4 and its locked build dependencies to fix newly reported launch-editor advisories while retaining the security audit thresholds.

- Prepare opt-in Power Bomb as a one-charge weapon consumed only by a successful manual placement.
- Capture an immutable Manhattan-area blast that ignores obstruction, preserves hard walls as holes, and chains every bomb in range from the pre-explosion world.
- Add the eleventh lobby switch, checked v8 state and events, replay coverage, English and Polish pixel cues, and a deterministic production-seed browser scenario. Fresh same-image native acceptance passes all 48 Compose and 48 Kubernetes cases; independent evidence review, final sealing, both candidate CI runs and the five-job post-merge run pass. PR 81 is merged, [v0.3.35](https://github.com/liveweird/grenadiers/releases/tag/v0.3.35) is published as a source prerelease, and its accepted image is deployed locally.

## 0.3.34 — 2026-10-20

- Prepare opt-in Piercing Bomb as a one-charge weapon consumed only by a successful manual placement.
- Capture an immutable Piercing blast that crosses breakable blocks while retaining ordinary bomb stops, range accounting, chaining, and transactional placement failures.
- Add the tenth lobby switch, checked v8 state and events, replay coverage, English and Polish pixel cues, and a deterministic production-seed browser scenario. Fresh same-image native acceptance passes all 47 Compose and 47 Kubernetes cases; independent evidence review, candidate CI and post-merge CI pass. v0.3.34 is published as a source prerelease.

## 0.3.33 — 2026-10-20

- Add opt-in Slow foot: each pickup adds an independent 600-tick stack and halves movement speed, up to six exact stacks.
- Preserve fixed-point residuals, hazards, collision rules, Reverse Controls input semantics and deterministic pickup arbitration while allowing eligible rivals to bypass capped actors.
- Add the ninth lobby item switch, English and Polish grouped timers, pixel cues, checked v8 publication, deterministic replay and a production-seed browser scenario. Fresh same-image acceptance passes 46 Compose and 46 Kubernetes cases after reviewed browser-route and movement-window corrections; required candidate and post-merge CI pass, and v0.3.33 is published as a source prerelease.

## 0.3.32 — 2026-10-20

- Add opt-in Diarrhea: collection forces at most one ordinary bomb-placement intent per physical tick for 600 ticks, beginning after collection and ending at the exact expiry boundary.
- Resolve manual and automatic requests together with existing capacity and same-cell conflict rules while preserving manual action IDs, stored weapons, captured stats, and transactional overflow behavior.
- Add the eighth lobby item switch, English and Polish pixel cues, checked v8 publication, deterministic replay, and a production-seed browser scenario. Fresh same-image acceptance passes 45 Compose and 45 Kubernetes cases; final CI and publication remain separate gates tracked in `docs/verification.md`.

- Establish one rendered, running, synchronized client baseline before latency measurement, with complete startup diagnostics and eleven new regression cases; retain all twenty observations, the 250 ms shaped limit and zero retries.

## 0.3.31 — 2026-10-18

- Add opt-in Reverse Controls: collecting the curse reverses raw held directions for exactly 600 physical ticks while preserving deterministic movement and input state.
- Clear pending turn assistance when inversion starts or expires, retain refresh behavior, and restore ordinary movement on the exact expiry tick.
- Add the seventh lobby item switch, English and Polish pixel presentation, checked v8 publication, replay coverage, and a deterministic browser scenario. Fresh same-image acceptance passes 33 Compose and 33 Kubernetes cases; final CI/publication are recorded in `docs/verification.md`.

## 0.3.30 — 2026-10-18

- Add the opt-in Long Fuse curse: generated pickups double the fuse captured by newly placed bombs for 10 seconds.
- Keep planted bomb schedules immutable and make simultaneous Short Fuse and Long Fuse effects cancel for new placements while their timers remain independent.
- Add Long Fuse lobby controls, English and Polish HUD presentation, protocol validation, and focused automated scenarios. Same-image native acceptance and exact-head CI passed; v0.3.30 is published as a source prerelease.

## 0.3.29 — 2026-10-18

- Add opt-in Short Flame curses: ten seconds of refreshable range-one captures for newly
  planted bombs, overriding Golden Flame while retaining independent effect timers.
- Preserve base upgrades, existing bomb ranges, Heart-only defaults and every previous
  seeded item-pool path; add settings, pixel cues, English/Polish text and acceptance scenario.

## 0.3.28 — 2026-10-18

- Add opt-in Short Fuse pickups: ten seconds of refreshable half-length fuses for newly
  planted bombs, independent of other effects and preserving every captured bomb schedule.
- Validate only ordinary or enabled short schedules, rejecting overdue frozen bombs before
  zero-remaining observations can alias another duration; retain archived contracts and defaults.

## 0.3.27 — 2026-10-18

- Add opt-in Golden Flame pickups: ten seconds of refreshable maximum blast range for newly
  planted bombs, independent of Shield and Heart; existing bombs retain their captured range.
- Preserve Heart-only defaults and every prior seeded item-pool path; add independent settings,
  localized guidance and distinct pixel artwork while retaining the gameplay-v8 contract.

## 0.3.26 — 2026-10-18

- Add opt-in Shield pickups: five seconds of refreshable immunity, independent of Heart equipment,
  with exact expiry before damage and at most one prevention event per player per physical tick.
- Add independent Heart/Shield lobby switches, a pixel shield glyph and current protection ring,
  matching EN/PL guidance, deterministic generation and quiet reconnect/replay support.
- Preserve Heart-only defaults and prior empty/Heart-only seeded arenas; add a separate ordinary-control
  browser scenario for generated Shield collection, immunity and later unprotected elimination.

## 0.3.25 — 2026-10-18

- Add the first optional pickup: Heart replaces the equipment slot and absorbs one lethal
  blast, followed by exactly 60 physical ticks of damage grace.
- Introduce Expanded v5 rooms and generator v2 with Heart enabled by default; expose its
  toggle and an explicit Classic settings preset while preserving archived gameplay.
- Move the coordinated live contract to gameplay-v8, retaining recipient validation,
  transactional publication, deterministic replay and bounded messages.

## 0.3.24 — 2026-10-18

- Migrate the live server and browser together to gameplay-v7, with checked Classic room
  projection, personal admission and two prepared recipient perspectives.
- Route every publication and retained closing notice by the authenticated seat; preserve
  transactional admission, reconnect action floors and private replay behavior.
- Add explicit visible-actor presentation and inventory/effect status while retaining Classic
  gameplay and empty optional item availability. Heart activation remains the next increment.
- Wrap player HUD labels and values, with two columns on narrow screens and four on desktop;
  verify all eight labels remain visible inside their own cells without overlapping.

## 0.3.23 — 2026-10-18

- Validate complete physical world and event observations before recipient filtering; keep
  future-item projection fixtures separate from strict Classic room certification.
- Capture event audiences at emission and prepare both recipient encodings atomically,
  preserving authoritative capacity counts and exact physical-clock effect observations.
- Retain active gameplay-v6, archived replay behavior and disabled optional pickups; live
  server/browser migration and Heart activation remain separate increments.

## 0.3.22 — 2026-10-18

- Fix connected takeover in production release builds by executing the binding-fence update
  outside debug assertions; verify replacement commands and stale-connection cleanup.
- Require both debug and release workspace test suites in the server gate.
- Guard reconnect accessibility audits to one document while preserving rule coverage,
  screenshots, deadlines and zero retries; retain bounded browser phase diagnostics.
- Avoid redundant actor pose visibility changes on unchanged frames and moving snapshots.
- Cache immutable terrain at the initialized renderer's resolution with nearest sampling;
  refresh on terrain changes, new worlds and WebGL restoration while keeping dynamic layers live.
- Retain one arena renderer across room and reconnect transitions; suspend and clear it
  between authoritative worlds, then paint the new baseline before revealing the canvas.
- Stage a dormant gameplay-v7 contract for inventory, timed effects, typed bombs, hidden
  actors and shared manual-action IDs, while keeping the active v6 endpoint unchanged.
- Add checked item masks, effect multiplicity and contextual availability validation with
  shared Rust/browser fixtures; distinguish structural schema checks from semantic checks.
- Bound event windows and encoded frames for the expanded contract. Canonical projections,
  recipient filtering, runtime migration and playable item activation remain follow-up work.

## 0.3.21 — 2026-10-18

- Represent domain bomb triggers explicitly as timed, remote or contact, without invented
  deadlines for untimed variants. Current rules still accept timed bombs only.
- Keep legacy snapshot/event wire records unchanged and reject unsupported triggers as a
  whole projection failure; preserve complete events and publication atomicity.
- Retain Classic physics, archived replay outcomes and gameplay-v6 compatibility. No remote
  bomb, landmine or other new item is activated by this foundation.

## 0.3.20 — 2026-10-18

- Retain accepted manual bomb actions in bounded ordered queues through server admission
  and core input processing, ready for later remote-bomb commands.
- Preserve Classic simultaneous placement claims, raw-core Clear cancellation, server
  movement-before-actions ordering, reconnect action IDs and private replay completeness.
- Keep new items disabled and preserve gameplay-v6, existing rules and journal formats.
- Add bounded, secret-free reconnect probe diagnostics with unchanged deadlines and assertions.

## 0.3.19 — 2026-10-17

- Establish independent replaceable equipment/weapon slots and bounded timed effects in the
  deterministic core, with exact expiry, refresh and independently expiring Slow-foot stacks.
- Derive temporary range/fuse/speed capabilities separately from base upgrades; unify flame
  damage resolution with Shield priority, consumable Heart protection and exact damage grace.
- Document the optional expanded-item activation sequence and interaction/visibility policies.
  Items remain unavailable in live rooms; Classic rules and public contracts are unchanged.

## 0.3.18 — 2026-10-17

- Replace smooth placeholder geometry with original detailed pixel art: weathered courtyard
  floors, mossy masonry, layered brick blocks, grenades, connected flames and beveled pickups.
- Add distinct gold/blue directional character poses and bounded walking/spark/flame frames.
- Keep crisp responsive pixel scaling, authoritative interpolation, reduced-motion static
  frames and retained-object cleanup; simulation and gameplay contracts are unchanged.
- Fix pre-existing browser acceptance races by correlating retained round results; serialize
  CI browser workers within the two-player reference while preserving assertions and deadlines.

## 0.3.17 — 2026-10-17

- Add shared, creator-managed lobby settings for starting speed, corner tolerance, wins to
  finish and bomb fuse, with validated choices and EN/PL controls.
- Bind readiness to the accepted settings revision; genuine changes clear readiness, match
  rounds retain settings, and rematches allow editing again.
- Activate configurable rules v4 and gameplay v6; carry exact settings through room views,
  personal admission and private replay while preserving archived profiles.

## 0.3.16 — 2026-10-17

- Double lane-centering tolerance from one eighth to one quarter tile in classic-v3 rooms,
  allowing turns from natural wall stops while retaining swept collision, flame damage and
  the normal movement budget. Preserve classic-v1/v2 physics for deterministic replay.
- Activate gameplay v5 so older browser contracts are rejected before credential binding;
  retain archived schemas, shared match/reconnect semantics and private replay provenance.
- Add native keyboard acceptance for a 192-unit off-center turn visible to both players.
- Record the requested settings, pixel-art, equipment, buff, curse and weapon backlog.

## 0.3.15 — 2026-10-17

- Add original procedural bomb placement/detonation, pickup and elimination cues, default muted,
  with explicit gesture activation, validated non-secret preferences and localized sound controls.
- Bound voices and discard old event history across admission, rounds, mute and visibility;
  hidden return requires a fresh gesture. Keep all essential information visual.
- Verify real Chromium audio context/node activity and hidden/visible resume without replay;
  fix StrictMode engine ownership and stale asynchronous activation with behavioral regressions.

## 0.3.14 — 2026-10-17

- Add bounded reliable ordered WebSocket delay with deterministic 50±10ms jitter per direction.
- Measure native input through actual page delivery, enforce causal moving/stable witnesses and
  public collision clearance, and retain only sanitized timing/public-state evidence.
- Record the corrected two-CPU-affinity reference and fixed 250ms observed envelope; invalidate
  earlier pre-delay observer results and keep twenty-sample, WAN and human-playability limits clear.

## 0.3.13 — 2026-10-17

- Add localized, accessible keyboard remapping with validated persistent non-secret preferences,
  dynamic instructions, capture/cancel/reset, and unchanged arrow/WASD/Space defaults.
- Stop held input before mapping changes or settings, keep old physical keys fenced until key-up,
  and preserve unrelated shortcuts and native focus navigation.
- Add real custom-key movement/bomb, reload persistence, reset, and desktop/320px Polish acceptance.

## 0.3.12 — 2026-10-17

- Add real headed Chromium hidden/visible acceptance with native held-input clearing, continued
  authoritative time, stable transport, no replay on return, and fresh movement recovery.
- Use a natural default browser context without forced focus emulation; keep CDP private,
  traces disabled, and owned browser/profile cleanup bounded through TERM/KILL escalation.
- Run the visibility scenario against the same matches-fixture image in browser CI.

## 0.3.11 — 2026-10-17

- Add optimized reference measurements for the real runtime, journal, projection and encoding,
  plus real-clock one/eight-room owner profiles and separately isolated queue pressure.
- Record exact source, binary, image and environment provenance; reject ambiguous artifacts and
  unpinned Node before measurement. Keep observed cadence/queue/memory limits explicit.
- Select runtime and publication-lag budgets; retain M7 playtesting and network scope separately.

## 0.3.10 — 2026-10-17

- Close integrated baseline rule coverage for explosion-order independence, disconnected-player
  vulnerability through the original bomb fuse, and safe assisted turns into active fire.
- Publish a 42-rule traceability matrix with concrete assertions and explicit evidence limits.
- Keep production behavior unchanged; measured M7 playtest and latency work remains separate.

## 0.3.9 — 2026-10-17

- Activate gameplay v4 with private reserved-seat capabilities, strict ten-second grace, full
  state recovery, stable bomb-action floors, and generation-fenced connected takeover.
- Settle physics, batched departures, and expiry before publication/admission; hold completed
  worlds across canceled countdowns and preserve scoring/forfeit precedence.
- Capture profile-2 grace, restore/replacement, expiry, and report flushes for deterministic
  private replay; retain the archived profile-1 adapter and explicit truncation/incompleteness.
- Activate localized reconnect/grace UI with bounded fresh-session retries, truthful disabled
  controls, explicit leave handling, and usable terminal recovery.
- Add real browser live-world/bomb recovery, takeover, late dual rejection, and privacy checks.
  Keep stable capabilities out of persisted Playwright traces and public diagnostics.

## 0.3.8 — 2026-10-17

- Stage the v4 browser with private in-memory seat capability, bounded fresh-session retries,
  generation fences, full admission baselines, and preserved bomb-action high-water.
- Present localized connection/grace/held-result status and disable controls before recovery.
- Retain authority after rejected leave and return to a usable lobby after terminal recovery.

The panel remains dormant; active gameplay switches with the coordinated server release.

## 0.3.7 — 2026-10-17

- Stage private, independently minted resume capabilities with bounded collision retries and
  redacted diagnostics, plus exact connection/generation binding fences.
- Verify entropy/collision failure atomicity and stable seat capability matching.

Helpers remain test-compiled until coordinated owner/socket activation.

## 0.3.6 — 2026-10-17

- Check v4 room projection against actual lifecycle connectivity, grace, scores, and history.
- Validate physical state epochs for held/canceled rounds and final outcomes, plus private
  admission identity, full-state nullability, and bomb-action high-water context.

These APIs are dormant; active gameplay remains v3 until coordinated reconnect activation.

## 0.3.5 — 2026-10-17

- Stage the closed gameplay-v4 reconnect contract with distinct redacted resume capabilities,
  personal admitted baselines/action high-water, shared room updates, and connection status.
- Add strict Rust/AJV conformance, three-version generated-type drift checks, physical v3
  parity, and maximal complete-frame bounds for snapshots and private admissions.

The contract is dormant. Active gameplay remains v3 until checked projection and coordinated
server/browser reconnect activation are verified.

## 0.3.4 — 2026-10-17

- Integrate reserved-seat grace into the pure match lifecycle with atomic two-seat loss and
  expiry settlement, strict resume boundaries, and eligible-participant forfeits.
- Hold completed rounds through disconnects, cancel inter-round countdowns without consuming
  actual rounds, and start fresh countdowns after return.
- Preserve round scoring before expiry, third-win finality, terminal reservations, and rematch
  reset while retaining the legacy v3 transport-loss interruption path.

The new APIs remain inactive in the network adapter until the v4 server/browser switch.

## 0.3.3 — 2026-10-17

- Capture accepted production match operations in private bounded in-memory journals.
- Preserve immediate input fences, TTL refreshes, actual round seeds, and atomic shutdown/
  departure ordering; rejected commands never enter the journal.
- Mark construction failures incomplete and capacity exhaustion truncated without changing
  gameplay. Replay refuses to certify either as a complete record.

Journals are process-local evidence, released with their owner. Replay/inspection are test-only;
there is no public export, durable storage, credential recording, or reconnect activation.

## 0.3.2 — 2026-10-17

- Add a private, bounded semantic replay journal and runner using the real match runtime.
- Validate format/rules/generator versions, command chronology and bounds, exact round seeds
  and assignments, missing/extra starts, and explicit truncation.
- Compare full private world, lifecycle, input, reports, and revision checkpoints through real
  generated draws, wins, rematch, cancellation, interruption, and immediate input fences.

This runner is test-only. Live accepted-operation capture follows separately; no replay
endpoint, durable storage, credential recording, or reconnect activation is introduced.

## 0.3.1 — 2026-10-17

- Add a pure bounded two-seat reconnect-grace model with checked 600-tick deadlines.
- Reject expired/stale resumes atomically, retain original duplicate-loss deadlines, and expose
  batched expiry facts without deciding match outcomes.

This is a reconnect foundation. Active gameplay v3 still interrupts on transport loss;
credential, lifecycle, server, and browser activation follow separately.

## 0.3.0 — 2026-10-17

- Activate authoritative two-player first-to-three matches over gameplay protocol 3.
- Carry scores and completed-round history through automatic result holds, fresh worlds,
  alternating spawns, and inter-round countdowns; draws award no score.
- Add consensual rematches with withdrawable votes, fresh scores/readiness, and retained
  connection sequencing; distinguish round results from final forfeits and interruptions.
- Activate localized accessible match scores, phase clocks, final outcomes, and rematch controls.
- Drain upgraded game and diagnostic sockets explicitly on shutdown, delivering the final
  checked match view before close within a bounded deadline.
- Add an isolated generated-map browser fixture for a real draw, three wins, and rematch.

## 0.2.13 — 2026-10-17

- Add the dormant bounded match owner with generation-fenced admissions, two-seat departure
  batches, fixed-tick scheduling, lobby/rematch deadlines, and final-match retirement.
- Signal shutdown independently of the command queue and retain one checked final publication
  with actual vacancy, pending reports, and preserved match finality.
- Reject canceled admissions before mutation and settle overloaded prematch leaves promptly.

Production registry/socket wiring and coordinated browser activation follow in v0.3.0.

## 0.2.12 — 2026-10-17

- Stage the protocol3 browser client, match scores/timers, completed-round and final-match
  presentation, and authoritative two-player rematch consent.
- Accept newer-epoch snapshots even when intermediate room views are coalesced; reset
  controls/action IDs while preserving transport sequencing.
- Share the existing Pixi arena and preserve authoritative vacancy over frozen actors.

The new client/panel remains dormant until the bounded owner and coordinated activation land.

## 0.2.11 — 2026-10-17

- Add a dormant authoritative adapter for real multi-round simulation and checked v3 publication.
- Build fresh worlds and input state per actual assignment, flush bounded report windows,
  and freeze physics during result/rematch holds while retaining the authoritative room clock.
- Fence stale input before action IDs, preserve private generation records, and publish
  truthful interruptions when round construction fails.

The adapter is test-only until the bounded owner and coordinated browser/server switch land.

## 0.2.10 — 2026-10-17

- Add checked v3 room projection from actual match lifecycle facts.
- Validate canonical seats, readiness phases, score/history budgets, epoch chronology,
  result holds, rematch eligibility, and independent forfeit/interruption outcomes.
- Reject impossible unanimous-consent snapshots and occupied forfeit losers.

This adapter is dormant; production gameplay remains v2 until runtime/browser activation.

## 0.2.9 — 2026-10-17

- Stage a self-contained gameplay-v3 contract for truthful match scores, actual round count,
  completed-round records, automatic countdowns, match results, and rematch votes.
- Add namespaced Rust DTOs and generated TypeScript, strict conformance/physical-parity
  checks, and dual-version generation/drift checks.
- Guard the new metadata/frame budget with a 44,742-byte maximal-body fixture.

This contract is dormant. Live gameplay remains protocol v2 and diagnostics v1; checked
projection, real adapters, and coordinated activation follow separately.

## 0.2.8 — 2026-10-17

- Add a pure match lifecycle with initial and automatic inter-round countdowns, result holds,
  actual-round assignment, first-to-three termination, and consensual rematch reset.
- Separate prematch interruption from post-start match outcomes, batch same-tick departures,
  retain the global clock, and make transition failures transactional.
- Invalidate departed players' rematch consent and reject consensus with a vacant opponent.

The lifecycle is staged alongside the live single-round runtime. Gameplay v2 remains active;
truthful v3 contracts/adapters and coordinated activation follow separately.

## 0.2.7 — 2026-10-17

- Add bounded headless first-to-three match-series facts: scores, actual round assignment,
  immutable latest completed round, and a separate final match outcome.
- Preserve result holds, batched forfeit/abandonment/interruption precedence, and finality.
- Add idempotent, withdrawable two-player rematch votes after the 180-tick hold, with retained
  command-epoch/time high-water checks and atomic overflow failures.

Live generated gameplay remains the single-round v2 preview. Automatic orchestration, v3
contracts, browser match UI, and full first-to-three acceptance follow as focused increments.

## 0.2.6 — 2026-10-17

- Activate private generated-v1 arenas with classic-v2 pickups and upgrades in live rooms.
- Draw fresh round entropy only at an actual start; retain private generation records and
  keep authentication/discovery randomness independent.
- Add a strict read-once operator seed-file mode that fails startup on invalid configuration.
- Prove generated-map smoke behavior and deterministic keyboard collection in real browsers,
  including simultaneous old-range/new-range bombs and both authoritative upgrade HUDs.

The two-player preview still supports a single round. Complete match scoring/rematch is M5.

## 0.2.5 — 2026-10-17

- Draw exposed capacity, range, and speed items as distinct retained Pixi graphics, with
  owned-resource cleanup on replacement, removal, and room reset.
- Show authoritative available bombs, capacity, range, and speed levels for both players;
  distinguish alive/eliminated status from lobby readiness in English and Polish.
- Exercise actual HUD updates and bounded layouts down to 320 pixels in the rendered duel.

Generated live rounds and real pickup collection acceptance follow in the activation release.

## 0.2.4 — 2026-10-17

- Coordinate gameplay protocol v2 across schema, Rust, server, and browser authentication.
- Transmit exposed typed pickups and collection events with checked rules/map identifiers;
  preserve bounded frames and keep concealed/pending contents and seeds private.
- Bind construction and publication labels to an immutable room profile; retain the fixed
  classic-v1 live preview until generated-room activation.

Gameplay v1 clients must reload with the matching v2 server. Diagnostics remain protocol v1.

## 0.2.3 — 2026-10-17

- Collect exposed pickups after damage using final actor positions and deterministic ties.
- Apply permanent capacity/range upgrades up to eight and five speed levels; preserve
  placement-time bomb range and movement residuals. Consume items even at the cap.
- Add explicit round-number spawn and tie-priority assignment, independent of canceled
  countdown attempts. Keep classic-v1 and the fixed live preview unchanged.

Gameplay wire support, browser items, and generated-room activation follow separately.

## 0.2.2 — 2026-10-17

- Replace inert pickup cells with checked typed concealed, pending, and exposed layers.
- Reveal destroyed-block contents after flames clear; burn exposed items without shielding
  downstream blasts, and preserve revealing-blast immunity for pending contents.
- Add generated-world construction with separate private generation records and exposed-only
  public domain views. Freeze every pickup transition after a result.

Collection, upgrades, wire/client support, and generated network rounds follow separately.
The fixed-map playable preview remains unchanged.

## 0.2.1 — 2026-10-17

- Add a versioned deterministic arena API with canonical mirrored soft blocks and typed
  concealed upgrades, clear spawn openings, and validated first-bomb escape routes.
- Pin ChaCha20 initialization and bounded unbiased draw semantics; use a deterministic
  empty fallback on validation or random-draw exhaustion.
- Keep generation records and concealed locations outside public snapshots and redact
  sensitive debug output. Promote the already-locked rand_chacha 0.9.0 dependency.

This M4 groundwork does not activate generated network rooms or pickup behavior. The playable
fixed-map preview remains unchanged while those dependent features are implemented.

## 0.2.0 — 2026-10-17

- Make the fixed-map two-player duel playable through Create/Join, readiness, countdown,
  keyboard movement, bombs, destruction, elimination, and a shared round result.
- Render the authoritative arena with pinned PixiJS 8.22.0 alongside the React/Mantine HUD,
  English/Polish controls, reduced motion, scoped keyboard focus, and retained diagnostics.
- Validate incoming gameplay frames, fence stale async connection work, and keep credentials
  in tab memory. Release graphics contexts, tickers, observers, and listeners on teardown.
- Verify actual WebGL pixels and desktop/narrow layouts in a complete two-browser duel.

This completes M3’s first playable preview. It requires a keyboard and supports one fixed-map
round; generated upgrades, complete match scoring, touch controls, and reconnect follow later.

## 0.1.14 — 2026-10-17

- Run real two-player rounds with readiness, exact countdown, authoritative 60 Hz updates,
  and checked public snapshots/events published at 20 Hz.
- Bind logical movement and bomb actions to the current seat/attempt; expire stale held
  input, reject duplicate bomb IDs, and bound each player’s admitted work per update.
- Preserve completed results, interrupt live rounds on departure or overload, and retire
  terminal rooms after a fixed retention window.

The protocol now supports a full fixed-map round through native sockets. The playable
browser interface and real graphics acceptance follow in the duel preview.

## 0.1.13 — 2026-10-17

- Add bounded room creation and code-based joining with two authenticated seat owners.
- Publish personalized admission and shared membership views, reject full/stale bindings,
  and acknowledge explicit departures before allowing another room on the same connection.
- Bound discovery, actor queues, identifiers, and waiting lifetime; release registry entries
  even when an owner task is canceled before its first poll.

Rooms remain in Waiting in this increment. Readiness, authoritative simulation scheduling,
public snapshots, and the browser game interface follow separately.

## 0.1.12 — 2026-10-17

- Add authenticated gameplay WebSockets with compatibility checks before credential lookup,
  atomic single-owner claims, and credential revocation when the owning connection ends.
- Share the existing connection limit with diagnostics and bound upgrades, input, frames,
  buffers, sends, authentication, inactivity, and absolute unseated lifetime.
- Reject replayed command sequences and expose typed unseated command errors without
  fabricating rooms or gameplay state.

Room ownership/admission and authoritative gameplay scheduling follow separately. This
preview does not support reconnecting with a previously claimed credential.

## 0.1.11 — 2026-10-17

- Add a pure headless two-seat room lifecycle for occupancy, readiness, the exact 180-tick
  countdown, running updates, results, and preview interruptions.
- Fence canceled countdowns with increasing round attempts, clear readiness consistently,
  and preserve terminal outcomes after either explicit departure or transport loss.
- Precheck clock/deadline/attempt arithmetic so errors leave lifecycle state unchanged.

This domain API does not create networked rooms. Authenticated gameplay sockets and room
ownership/routing follow separately.

## 0.1.10 — 2026-10-17

- Add `POST /api/v1/game/session` for anonymous 256-bit credentials, with exact Origin checks,
  closed no-store responses, a bounded in-memory registry, and five-minute unclaimed expiry.
- Limit issuance bursts/rate, handle entropy failures and collisions safely, and omit query
  strings from HTTP tracing.
- Document the real HTTP operation and exercise it through deterministic server tests and
  blackbox browser requests.

Tokens do not yet authenticate a gameplay socket or reserve a room/seat. Gameplay WebSocket
handlers follow in the next increment; existing diagnostic transport remains available.

## 0.1.9 — 2026-10-17

- Add explicit fallible conversion from public simulation state to bounded gameplay wire DTOs.
- Reject invalid clocks, dimensions, identities, ownership counts, ordering, positions,
  upgrades, deadlines, and outcomes without exposing private simulation bookkeeping.
- Convert up to three consecutive update reports into stable indexed events, preserving
  same-tick placement/detonation and accepting legitimate frozen result snapshots.

Authenticated session issuance and gameplay transport follow separately. This adapter
introduces no network route, room, or browser gameplay.

## 0.1.8 — 2026-10-17

- Define bounded public snapshots for the fixed arena, two actors, owned bombs, and flames
  in Rust, JSON Schema, and generated TypeScript.
- Include indexed placement, detonation, elimination, and round-end events without private
  simulation bookkeeping or concealed future contents.
- Validate full nested messages, collection/scalar limits, and actual encoded frame sizes.

This completes the snapshot/event wire shape. Checked domain conversion, authenticated
transport, rooms, and browser play follow separately.

## 0.1.7 — 2026-10-17

- Define strict gameplay authentication, room control, movement/bomb intent, lifecycle,
  result, and typed error messages in one JSON Schema with Rust and generated TS types.
- Add canonical identifiers, bounded integer parsing, required nullable movement, token
  Debug redaction, payload-free errors, and message byte limits.
- Check gameplay type drift in the shared web gate and compare Rust/AJV conformance.

This is the control/lifecycle contract foundation. Snapshot/event wire types and gameplay
endpoints follow separately; the existing diagnostic protocol remains unchanged.

## 0.1.6 — 2026-10-17

- Support bounded strings, Unicode regular-expression patterns, bounded arrays, and
  uniqueness constraints in the explicit realtime type generator.
- Reject malformed, reversed, unsafe, or misplaced constraints while preserving existing
  fail-closed schema handling and byte-identical diagnostic types.
- Add nested contract compilation and validation regressions for gameplay credentials
  and bounded snapshots. Runtime AJV validation continues to enforce these constraints.

This tooling prerequisite starts M3; gameplay endpoints and browser play follow separately.

## 0.1.5 — 2026-10-17

- Add explicit public-state DTOs for the arena, players, bombs, flames, timer, and result,
  excluding private input, movement bookkeeping, collision grace, and allocator state.
- Emit deterministic placement, detonation, elimination, and round-end events in actual
  phase order, preserving placement and explosion within the same tick.
- Complete the headless M2 combat boundary for the future gameplay transport.

Networked rooms and browser gameplay follow in M3. Domain DTOs are independent of
wire schemas and do not serialize the internal world directly.

## 0.1.4 — 2026-10-17

- Add swept contact damage from existing fire and final-footprint damage from new explosions.
- Prevent eliminated players from moving or planting; keep their existing bombs active
  until the round resolves.
- Decide sole-survivor wins, mutual-elimination draws, and the exact 10,800-update timeout
  after all same-tick damage, with elimination taking precedence over timeout.
- Freeze gameplay after a result while the absolute simulation clock continues.

This remains headless: public gameplay projections and events are the last M2 slice;
networked rooms and the playable browser arena follow in M3.

## 0.1.3 — 2026-10-17

- Execute bomb fuses and same-tick chains against one immutable occupancy snapshot.
- Stop cardinal blast rays at walls, soft blocks, and other bombs; remove hit soft blocks
  after planning the complete chain.
- Add 30-tick flames with exclusive expiry, overlapping lifetime extension, and bomb ignition.
- Release bomb capacity once, available for placement on the following tick.

This headless increment adds explosions and flames. Player damage, round outcomes,
public gameplay snapshots, and browser play follow separately.

## 0.1.2 — 2026-10-17

- Add owned bomb placement after movement, one live bomb per player, captured range,
  and 180-tick detonation deadlines. Fuse execution follows in the next increment.
- Resolve eligible simultaneous placements deterministically; failed requests consume
  no capacity or entity ID and never carry into another tick.
- Preserve collision grace for every overlapping player until they leave the bomb.
- Replace the unused ownerless obstacle API with `InputAction::PlaceBomb`.

This remains a headless engineering prerelease. Explosions, damage, and browser play
are not implemented yet.

## 0.1.1 — 2026-10-17

- Verify the Rust/React foundation, locked builds, coverage, dependency/image scans,
  Docker Compose, and local Kubernetes operation.
- Add the deterministic headless arena/movement model, turn assistance, logical input
  priority, swept collision, bomb exit exemptions, and repeatable state comparisons.
- Specify the classic two-player rules and phased implementation plan.
- Select PixiJS for future arena rendering alongside the React/Mantine interface.

This engineering prerelease has no playable browser arena or combat yet. The browser
continues to expose transport diagnostics. See `docs/verification.md` for observed results.
