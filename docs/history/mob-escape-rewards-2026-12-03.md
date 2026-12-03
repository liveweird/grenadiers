# Mob escape and kill rewards — 2026-12-03

The reported navigation5 regression came from conflicting stages: the timed planner approved a
route across future blast cells, then the off-center movement guard rejected that same hazard
footprint and reversed. Physical mobs oscillated until detonation. Any moving, Remote or Contact
bomb also disabled precise timing globally, leaving the old adjacent-safe-cell fallback unable
to traverse a multi-cell danger corridor.

## Implementation and compatibility

- Navigation6 keeps sight-only pursuit/patrol and introduces private per-leg escape commitments.
  New hard obstructions or earlier destination blast deadlines invalidate them; unchanged escape
  corridors remain traversable. Unknown timing uses bounded current-geometry best effort.
- The existing 8,192 allowance reserves up to 1,958 movement-search units before hazard projection.
  Reservation/reclamation never creates extra work. Navigation1–5 retain their original paths.
- Every actual mob removal creates one seeded, weighted capacity/range/speed reward. The base
  weights are 40×capacity-multiplier : 40 : 20. The bounded sampler falls back to capacity on
  rejection exhaustion, and placement retries never draw again. Disabled rewards consume no RNG.
- Drops are placed once at tick end, after collection and newborn processing: Pending under
  active flame, Exposed otherwise. Legal death cells win; existing pickups, bombs, Oil and pits
  cause deterministic nearby placement. Full boards retain a FIFO obligation instead of dropping
  or overwriting it. The two-lair/minimum-delay/fixed-round bounds allow at most 72 ordinary births
  and reward obligations per round.
- Private Replay42 binds navigation6/rewards1 with gameplay21/rules10, generator7/pit-layout2,
  ContactV2 and unchanged Easy68/Standard62/Hard70. All earlier replays retain disabled rewards;
  Replay41 remains navigation5. Production recording/export remains disabled.
- Snapshot and personal-admission binding receive the expected reward policy from the runtime,
  rather than trusting captured facts. Historical APIs stay default-disabled; explicit v21 APIs
  admit the new policy. No wire fields, controls, sprites or CPU observation privileges changed.

## Verification

Implementation candidate: `78563e2941d53d3bd3d3e7f345d8ec631703d8af`; subsequent changes are docs.
Independent core and runtime reviewers approved the scoped fixes after their findings were resolved.

- Physical RED/GREEN cases cover timed corridors, Remote/Contact/mixed threats, exhausted hazard
  projection, new hard obstacles and advanced mid-leg blast deadlines. A two-deadline fixture
  proves retreat on tick 2 and survival through tick 50; raw deadline ordering was insufficient.
- Actual fire/explosion, raised-pit and natural newborn/death cases validate reward creation,
  flame protection, exposure, collection, deferred placement, duplicate death, weights,
  deterministic draws and complete-tick rollback. Changed exposed pickups invalidate CPU forecasts.
- The existing conservative mob-contact envelope contains two real navigation6 traces through
  bomb escape/patrol over 120 ticks. No hidden target, commitment or reward queue enters observation.
- Binding-policy RED/GREEN rejects mismatched captured/runtime policies. A running
  `prepare_resume` → prepared personal `encode` case fails with the missing policy handoff and
  passes with it. Replay42 checks preserve profiles through settings, later rounds and rematch.
- Strict all-target workspace Clippy, debug, release and instrumented ordinary tests pass:
  **2,095 core + 888 server cases per profile**, plus integration/doc checks. Coverage is
  **86,488/92,825 lines, 93.17%**, above the unchanged 90% floor.
- The unchanged four-million-mask case is rules5 without lairs; the five native timing fixtures
  select archived navigation/disabled rewards. Their prior acceptance is reused instead of three
  redundant cohorts. They remain enabled; no mask range, exclusion, lint rule, floor or budget
  was weakened. Existing ignored cases retain their original status.

This change does not promise survival against arbitrary remote triggering or guarantee that a
capped upgrade increases a player's inventory. Rewards are guaranteed to be created, not to remain
indestructible after exposure. Human playtesting remains authoritative for difficulty and fun.
