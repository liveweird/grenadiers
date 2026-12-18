# Solo match against the CPU

Choose **Play solo against CPU** in the lobby to create a private match (Standard by default). You occupy
seat One and the server controls seat Two. Select Easy, Standard (the default) or Hard before creation;
the chosen difficulty stays fixed through reconnect and rematch. Solo uses the same arena, movement, bombs, item rules,
round target and damage as a human duel. All available items start enabled.

## Difficulty

Standard retains the existing decision cadence. Easy adds a bounded 12-tick pause after an
ordinary certified movement pulse completes and physical Stop is confirmed. Initial decisions
remain immediate. The deadline cannot be extended by repeated observations. Committed escapes,
Stops and manual confirmation remain immediate; newly observed danger or unavailable bomb
knowledge bypasses the pause. Distant spikes and storm clouds do not disable safe pauses. All levels share permitted observations, physics and
planning limits. Hard uses range-aware firing positions and prioritizes certified
opponent pressure over routine wall farming. Among equally close supported firing positions, Hard
favors blasts covering more of a visible rival’s open adjacent branches; valuable pickups can still
take priority. For the same selected visible block, Hard also favors an equally close eligible
approach whose existing blast geometry reaches more visible soft blocks. It does not inspect
concealed drops or choose a farther origin merely for greater wall yield.

Hard may use explicit stationary-bomb assumptions to plant beside visible rival timed bombs.
It still checks a full nominal escape and useful wall contribution. An attacking CPU can clear
a forward wall while keeping its opponent goal. After interruption it may prove a fresh escape
for an already planted bomb, including safe waiting when movement is unnecessary. Newly
published contradictions withdraw authority again. Unknown actions or drops can invalidate
those predictions; the [reactive planning contract](cpu-contracts.md#reactive-hard-planning)
defines the limits. The labels describe policy choices, not a measured strength ranking;
balance still needs human playtesting.

Hard counts strategic progress only when the CPU actually moves and meets its existing progress
test. An opponent or approach moving closer cannot restart a stationary CPU's deadline.
Expired progress still triggers normal target deferral.

When choosing a fresh goal, Hard may clear a much nearer visible block before pursuing a distant
opponent. Immediate attacks, eligible item opportunities and existing commitments retain their
normal treatment. This can produce an earlier useful opening bomb; it grants no new planting or
escape capability and does not guarantee a win against a person.

When a new farming opportunity would place Hard within reach of an imminent mob birth,
it can choose another reachable block-opening position with more clearance. The comparison
uses the visible lair schedule and current bomb fuse, and each movement and bomb still
needs its usual safety checks.

When a mob approaches and the usual move would enter a dead end, Hard can choose a clear
corridor with an onward turn. Every move is checked against the current board and hazards.
If the bot is stopped and a visible mob is approaching an open intersection one turn behind
it, Hard can move forward and follow the escape through the next junction while the steps
remain safe.
A short departure that stays in the same tile must also pass an extra stopped-safety check.
After finishing a movement and stopping, Hard can recheck the same escape waypoint if the
arena changes. Any further move requires a fresh safety check.
With a mob close behind, Hard can keep going toward another nearby junction if turning
would bring it into a second mob's sightline. The onward corridor and movement still
have to pass the safety checks.

## Settings, start and rematch

Configure the match before marking yourself Ready. The CPU acknowledges the current settings
automatically; your readiness starts the normal countdown. Settings changes clear readiness
and the CPU acknowledges the new revision. The interface labels the CPU and omits an invitation
code because another player cannot join this room.

Round results and the configured match target work normally. After the result hold, the CPU
consents to a rematch while you are connected. Choose Play again to return to Waiting with the
same rules, then Ready to start the next match. The visible [match controls](match-controls.md)
also provide a confirmed restart with preserved rules and an exit to the main menu.

## Reconnect and departure

A running transport interruption clears human input while physics and the CPU continue through
the existing reservation grace. Resume restores your human seat and preserves CPU memory and
randomness. A new physical round resets its round memory. Before the first start, a transport
loss releases the human immediately; it is not a paused or resumable solo room.

Explicit leave or grace expiry settles the ordinary outcome before closing the room. A newly
disconnected human after the final match result is released immediately. The CPU cannot retain
an empty room. Restarting the server ends solo and human-duel matches alike.

## Initial opponent behavior

The CPU scores reachable useful upgrades, Heart, beneficial buffs, block-opening positions and
visible rival pressure. It can take a detour rather than chase an unreachable nearer item, and
avoids deliberate travel through known curses or unsupported weapons. Capped upgrades and
harmless duplicates can still be crossed; held Heart is protected against equipment replacement. It
avoids known hazards and plants an ordinary bomb only when its restricted observation supports
a checked escape. Accepted movement and manual actions use the same validation as humans.
Difficulty tuning remains provisional; human playtesting should assess pressure and fairness.

Around observed hazards, the CPU forecasts timed blasts, chains, flame expiry and persistent
Oil fire. It can plan several movement pulses and waits through a clear interval, including
Slow Foot and Reverse Controls expiry. A committed route continues without another planning
job, using short stops between moves and checking fresh observations against its schedule.
When complete route planning fails, a checked single-pulse fallback can still make progress;
that fallback does not guarantee completion of a later escape under worker delay.

When only finite flames remain, a committed route covers their expiry and its execution
margin, allowing a fresh decision afterward. Unlit Oil elsewhere does not suspend ordinary
goal movement; its own cell remains an obstacle. Active bombs and burning Oil retain the
longer conservative planning window.

For useful ordinary, Piercing and Power bombs, the CPU can check a complete escape against both
successful placement
and no placement. It accounts for movement before planting, range/fuse modifiers and effect expiry,
then confirms the actual visible bomb or the absent outcome. The same committed escape continues
without another worker. A rejected Bomb action is not retried. Conservative limits can still
refuse a useful bomb; the earlier restricted planting fallback remains available.

At a committed farming approach, the CPU can try a sideways escape when the usual retreat
faces an indestructible wall or lair. It still needs a complete safe route and contact proof
before planting. This can make short clear windows useful near arena borders; existing bombs
and flames retain their conservative support checks.

If another observed bomb interrupts a confirmed planting escape while the CPU still overlaps
its own origin, it stops the old route and first tries a complete certified continuation toward
a stable legal exit. The continuation is delivered in fresh three-update grants, with a safe Stop
proved after every update and the observed scene rechecked between grants. If that complete proof
is unavailable, the existing checked short-pulse recovery remains available. The original
placement record lasts only while its bomb, pose and player state remain valid; leaving the origin
ends that exception, and accepting the first continuation input prevents the old record from being
restored. Recovery uses ordinary movement without planting another bomb.

Outside confirmed-origin recovery, the CPU can deliberately clear exactly one exposed Teleporter
when the complete living roster and the surrounding scene are visible and supported. It first
uses ordinary checked navigation to reach a stable neighboring approach, then advances through
one-update Approach or Collect steps. Every such step is followed unconditionally by Stop on the
next physical update and a fresh observation proving that the CPU is physically stopped before
planning or movement can continue. Collection may swap with any living player; the proof checks
both resulting endpoints while leaving the other player's held input untouched.

This recovery requires visible empty bombs, no flames or Oil, and no Bracelet, unsupported forced
effects, immediately usable Remote or Landmine, or reachable pickup that could invalidate the
motion proof. It supports both lair settings and checks mobs, pits, mines and storm bounds, but
only promises the CPU's safety under observed supported facts. It does not promise the swap
partner's future survival or predict unseen enemy actions. Unsupported scenes retain the prior
ordinary decision or Stop; clearing one Teleporter does not make curses ordinary pickup goals or
solve broader farming and contact stalls.

Bomb motion remains partially unknown. Short conditional pulses may explicitly assume a bomb
has stayed stationary; observing it move withdraws that assumption. Complete conditional routes
retain the same explicit assumptions. Pauses and remote/contact triggers cannot use this
exception. Continuation is initially limited to visible, unpaused standard timed bombs, completed
running updates, supported effects and scenes without Oil, exposed Teleporter or Diarrhea.
The short continuation paths retain their initial-flame restriction; Hard's separately checked
OwnEscape may include observed finite flames. Unknown bomb visibility, unsupported collision grace or an unavailable
safe action produce Stop. New hazards can invalidate an active grant or pulse. Both lair-disabled
and lair-enabled rooms use their corresponding checked contact model; this does not extend support
to broader item scenes. The normal game still applies automatic curses and other effects.

Clear-board pickup collection and the restricted ordinary-bomb escape remain separate from
hazard pulses. Ordinary clear-board movement retains its accepted hold and can meet new hazards
before the next decision. Checked hazard movement avoids pickup-changing paths. Piercing and
Power charges use the same checked escape and consumption rules; Remote and Landmine are held.
This opponent does not predict new enemy actions or promise
survival against hidden facts.

Held Wall Pass lets the CPU route through known intact soft blocks. It keeps that equipment
rather than replacing it while relying on the passage. Known Oil remains conservatively avoided;
newly destroyed blocks stay fenced until their contents can be handled from fresh information.
Wall Pass never grants permission to plant inside a block or ignore fire, bombs or hard walls.

Ordinary navigation aligns within its current cell before attempting a turn outside the configured
turn tolerance. It keeps the chosen next cell, then decides the turn from a fresh stopped pose.
Alignment uses the normal movement speed and collision rules.

With Bracelet already held, the CPU can attempt a contact shove into visible existing fire.
It checks a straight approach and an open victim sweep, then certifies its own movement and
stopped suffix. This narrow tactic requires visible empty bombs, no exposed pickups and a
visible rival without Bracelet; changed facts withdraw the tactic. It uses ordinary movement
without a manual action. The rival may move away, and private cooldown or contact history may
prevent a shove. The CPU does not relocate bombs for this tactic.

Without equipment or while holding Kick, the CPU can seek Punch or Bracelet below useful buffs
and upgrades in its goal priorities. Once it holds either, it can cross a duplicate but avoids
replacing it with Kick or the other tactical equipment. Heart and Wall Pass retain their
existing protection and priority; collecting equipment does not guarantee an opportunity to
use its restricted tactic.

Archived ManualV1 CPU profiles can check one stopped Equipment action against a single adjacent,
unpaused Standard timed bomb. Their complete relocation/cooldown-failure escape proof and scene
restrictions remain frozen for replay compatibility. Live CPU68/62/70 intentionally emit no manual
Equipment action and do not currently use an intentional contact-Punch tactic. ContactV2 can
activate Punch through movement, so their route guard declines forward bomb contact that could
cause an unmodelled relocation. Exact retained origin grace permits safe departure from an overlap;
it is not an exception that activates Punch. This adds no planting proof or hidden bomb knowledge;
fresh observations can invalidate the route and require a new decision.

The [CPU contracts](cpu-contracts.md) explain execution and privacy; the
[accepted design](single-player-cpu.md) specifies the broader model. Remaining work and tuning
belong only in the [backlog](../../BACKLOG.md#single-player).
