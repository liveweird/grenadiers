# ADR 0039: Demonstrate bounded frozen-input rescue witnesses

Status: accepted within the approved CPU experiment.

## Context

Search's map-37 loss now becomes a draw, while the map-29 loss remains. Outcomes alone do not
explain a death. Native elimination events do not identify a causal bomb, and a failed search
does not prove an escape impossible. Add a conservative evaluator probe, separate from policy,
normal league reports and promotion scoring.

## Scope and capture

The probe is opt-in and disabled by default. Admit only the existing two-player laboratory
configuration: expanded items and dynamic environment disabled, basic upgrades allowed,
ordinary unpaused timed bombs, fuse 180 and flames 30. Reject unsupported rules/hazards explicitly.

Keep exactly two rotating `RosterRuntime` checkpoints, every 60 running updates before that
publication's new inputs, after prior trace drains. Clone the mailbox, queued manuals, deduplication,
lifecycle and reports intact. Capture the focal's fair public observation separately for tape
generation; never pass evaluator State or private residual/history to the generator.

Retain ordered ordinary operations since the older checkpoint, at most 120 updates. Use the existing
two drains per update and their 128-operation bound, with publication-slot markers, under an explicit
32,768-operation cap. Overflow or discontinuity invalidates the probe without affecting the game.
On the first focal elimination select the latest checkpoint at least 60 updates before death;
early deaths use round start and disclose shorter lead. Normal lead is 60–119 updates.

## Control and movement intervention

Before alternatives, replay the exact captured suffix from its cloned checkpoint. Require the
original elimination tick/actor and complete `RosterRuntimeInspection` at the sealed death boundary
to match, including mailbox, reports and revision. Retain the original league shadow/Replay43
checks separately. This fork is not a standalone Replay43 journal. Drain each replay operation's
test trace so its inherited recording buffer cannot overflow silently.

Replace only subsequent focal **movement** actions, at recorded publication slots. Preserve both
seats' manual requests, all inherited queued actions, opponent movements, input fences, settlement
ticks/departures and publication flush order. Changed movement may relocate a physical bomb;
report movement-only request semantics without claiming bomb causality. Do not clear the mailbox
to install a tape. Stop uses ordinary `Movement(None)`, never an extra input fence.

Inject the focal movement before the original publication inputs; suppress its later recorded
movement actions while preserving manuals in order. Refresh at cadence three using native
admission and next-update delivery. Unexpected rejection, epoch/world change, departure,
unsupported operation or overflow produces an explicit unsupported result, not skipped input.

The opponent tape ends at the sealed original death boundary. At the first new cadence slot at
or after that boundary, admit ordinary Stop; issue no new opponent manuals. Inherited queued
manuals still execute unless an original recorded fence clears them. This declared extension is
part of the experiment, not a prediction of the opponent's response.

## Bounded alternatives and endpoint

Freeze at most 21 unique tapes: Stop; four cardinal movements for 60 updates then Stop; and up
to sixteen approach-turn tapes from four roots, two perpendiculars and two cadence-rounded times
at the nearest public junction within three cells. The second leg lasts 60 updates, then Stop.
Deduplicate semantically identical tapes, including switch zero. Use public position/speed/terrain
and declared residual bounds 0–59 for heuristic timing, not private residual or Search history.
These are proposals for native validation, not movement certificates or an exhaustive search.

Run the control before the alternatives, stop after the first validated rescue and report every
attempt/outcome under the fixed cap. Validate through checkpoint +360. The last inherited/taped
birth is at most +121; fuse/flame retirement is therefore at most +331. At a nonterminal endpoint,
require the focal alive and no remaining bombs/flames. Reject rules that invalidate this bound.
On natural terminal outcome stop native stepping: focal dead fails, focal alive with a legitimate
terminal result yields a terminal witness. Surviving only the original death tick is insufficient.

## Integration and acceptance

Reuse league operation drains, fair publication observations and native runtime methods. Keep
the existing `run` and report schema unchanged; add an explicit probe entry point and separate
bounded result. Capture errors are diagnostic and must not alter original actions, work, RNG,
physics or reports. Run interventions afterward; measure capture and replay costs separately.
Freeze source and executable identity with the result. No new dependency or live-policy change.

Test checkpoint rotation/early death, original replay mismatch, operation overflow, queued manuals,
same-tick action/fence order, cadence/TTL/deduplication, tape-end Stop, terminal win/simultaneous
death, late hazards, and an alternative that survives the original death but dies later. Compare
probe on/off original actions/work/RNG/physics/replay and all non-timing league fields. Exercise
the selected map-29 case separately; do not run cold held-out maps.

Success means a tested movement tape survived this bounded frozen-input experiment. No rescue
means none of the completed tested tapes demonstrated rescue. Neither establishes reactive
avoidability, inherent unavoidability or self-bomb causality. Status remains in
[BACKLOG](../../BACKLOG.md#single-player).
