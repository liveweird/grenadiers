# Lair and mob simulation

Live rules10/gameplay21 gives each lair exactly one living mob. A lair waits for its mob to die,
then starts a fresh respawn delay. See [the wire contract](protocol-v21.md) and
[CPU boundaries](multiplayer-cpu.md#lair-profile-boundaries).

## Configuration and lifecycle

`RulesConfig::environment_v10(settings, clouds, RespawnLairConfig, SpikePitConfig)` accepts validated
`RespawnLairSettings::new(spawn_seconds)`: 5–60 seconds, default ten. Capacity is fixed at one;
the lobby edits only **Respawn delay**. Disabled tuning retains its delay for re-enabling.

Each empty lair first becomes eligible one delay after round start. Successful spawning suspends
that lair's timer while its mob lives. Death at tick D schedules replacement at D + delay,
independently of the other lair. Repeated fire processing cannot restart this cooldown.
An obstructed eligible spawn retries next tick; it neither adds another delay nor accumulates
births. Spawn-direction priority rotates only after a successful birth.

Spawn cells must be adjacent clear floor outside living actor/mob footprints, bombs, fire and
every Oil state. At most two mobs exist across the two lairs. IDs use the checked world
allocator; newborns first move on the following tick.

The indestructible pillars use `lair_layout_v1(board)`: `(6,6)/(8,6)` on 15×13,
`(6,4)/(6,6)` on 13×11 and `(4,4)/(6,4)` on 11×9. Generator7 clears a connected floor ring around each enabled lair without consuming
randomness. Spike layout2 keeps pits outside that ring and preserves a usable exit. Later bombs,
actors and other dynamic obstacles may still delay a birth. Construction rejects a lair cell
without a hard wall. See [generation](generation.md) and the [live arena example](../screenshots/lair-clearance.png).

## Movement and combat

Mobs move at 1.5 cells/second. Navigation7 chases only a living, uncloaked player in the same
logical row or column with a clear corridor. Walls, soft blocks, bombs and unlit Oil block sight,
including at the target cell. The nearest visible player wins, with round priority for ties.
There is no pursuit around corners or remembered last-seen position. Sight works in both directions.

With no safe direct chase, mobs patrol through local safe exits, avoiding immediate reversal
when a nonreverse exit is available. Choices are deterministic and consume no random draws.
Turns occur at cell centers; an unfinished leg may complete after sight is lost, but no later
turn follows the hidden player. A dynamically blocked leg retreats to an accessible center.
Same-cell targets stop ordinary pursuit while contact damage remains active. Patrol and pursuit
use the same speed and collision constraints. Fire, blast danger, Pending Oil and pits can rule
out movement even when they do not occlude sight.

Bomb escape takes priority over pursuit and patrol. A bounded timed search can cross several
future blast cells to reach refuge, accounting for the whole mob footprint, fuse deadlines and
chain ignition. Navigation7 preserves each authorized movement leg instead of reversing merely
because its next tile lies inside the blast being escaped. A new obstacle or earlier destination
blast deadline invalidates that commitment and triggers retreat/replanning at a reachable center.
If a pursuing mob is caught between centers when a bomb appears, navigation7 evaluates both
reachable leg centers using exact travel time and whole-footprint blast deadlines. It completes
a feasible leg even through future blast cells, then replans toward refuge. Active fire, pits
and hard obstructions still forbid travel; a center must lead to a complete timed escape when
it remains threatened.

When moving, Remote, Contact or fire-triggered bombs make exact timing unavailable, mobs seek
the nearest refuge using current potential blast geometry. This is best-effort escape rather
than prediction of a player's remote trigger. The shared 8,192-work allowance reserves movement
search work before hazard projection, so projection exhaustion cannot consume the entire escape
allowance. Navigation7 reserves up to two bounded center searches per mob; the total allowance
is unchanged. Concealed/Pending Oil remains conservative; Pending cells, active fire, blocked floor
and pits cannot be crossed as an escape shortcut. Unchanged precise-fuse checks still refuse
routes that cannot clear the footprint before detonation.

Under rules10, ordinary mob routing treats spike-pit cells as unavailable. A mob already
overlapping a pit may move outward, but this escape exception does not authorize deliberate
crossings. Raised-pit death schedules exactly one normal replacement delay.

Mobs do not block players or blasts, plant bombs, collect items, use equipment or affect scores.
Swept player/mob contact uses Shield, Heart/grace and elimination rules.
Bracelet travel counts before actions and pickups; teleportation checks destinations without
a connecting sweep. Flames, blasts and burning Oil kill mobs; movement can trigger mines.

Stopwatch freezes mobs while respawn delays advance. Frozen mobs remain vulnerable and
hazardous on contact. Thawing adds no movement credit. Round results freeze simulation.
Checked timer/ID failures restore the complete tick, including simulation randomness.

## Kill rewards

Every actual mob death creates one basic upgrade: extra bomb capacity, blast range or movement
speed. The configured extra-bomb drop multiplier applies to the base weights
`40×multiplier : 40 : 20`. These base upgrades remain available when optional items are switched off; rewards
never select curses, Oil or disabled equipment. An upgrade already at its cap may give no further
increase. Rewards do not alter scoring or round-win conditions.

The death tile is preferred when legal. Existing pickups are never overwritten; occupied or
blocked tiles, bombs, Oil and pit sites cause placement on the nearest eligible floor instead.
If all eligible floor is occupied, the reward waits privately until space becomes available.
Its type is selected once, so placement retries do not consume additional randomness.

Reward placement happens after player collection and all mob-death phases. A reward under an
active flame remains protected in the pending layer until that fire clears; a flame-free reward
is exposed immediately and can be collected from the next update. Later explosions can destroy
an already exposed reward, just like ordinary pickups. Duplicate death processing cannot grant
additional loot. New rounds reset deferred rewards.

## Observations and compatibility

`State::lair_statuses()` exposes rules10 cells, living counts and optional absolute deadlines:
`None` while occupied, `Some(deadline)` while waiting. Gameplay18/19 publish the corresponding
`spawnRemainingTicks`: null while occupied, otherwise 0–delay. Zero means eligible but possibly
obstructed. `State::mobs()` omits pursuit targets, paths and private thaw deadlines.

Rules8 retains its periodic 1–8-mob lifecycle and finite `State::lairs()` view for historical
contracts/replay7. Rules9 and rules10 use the separate view. Mob AI has its own immutable identity: all existing rules
constructors and replay8 retain navigation1; replay9/10 retain navigation2. Live construction
explicitly selects navigation7 and basic reward policy1 through private replay43, with unchanged
CPU68/62/70. Archived replay42 retains navigation6 with basic rewards; replay41 retains navigation5 with rewards disabled; all earlier replay
profiles also keep rewards disabled.
Archived replay40 retains navigation4; replay39 retains navigation3; private replay11 binds CPU26 and replay12 binds CPU27 under gameplay18. Replay13 binds
gameplay19 with CPU27 on Easy/Standard and CPU28 on Hard; replay14 retains navigation3
and advances Hard to CPU29. Replay15 retains navigation3 and binds Easy/Standard31 or Hard32. Replay16 retains navigation3 and binds
Easy/Standard33 or Hard34 with certified one-update pickup handoffs. Replay17 retains navigation3 and binds
Easy/Standard33 or Hard35. Replay18 retains navigation3 and binds Easy/Standard36 or Hard37. Replay19 binds Easy/Standard38 or Hard39 with the same navigation3 identity.
Settings changes, rounds and rematches
preserve that selection. These policies share the same speed, collision/contact and recipient
facts; gameplay18/19 carry no hidden navigation data. Production replay recording remains disabled.

The 3D arena retains the dedicated `terrain.lair` doorway sprite upright on the front of a
taller stone lair, with `material.lair.top` and `material.lair.side` supplying its surface maps.
It replaces the ordinary pillar visual at that cell without changing the indestructible obstacle.

Run `cargo test -p grenadiers-core --locked lair --lib` and repeat with `--release` for focused
lifecycle, movement, death, obstruction, allocation and rollback regressions.

See the [dated escape/reward validation](../history/mob-escape-rewards-2026-12-03.md) for compatibility,
physical movement, projection and runtime acceptance evidence.
