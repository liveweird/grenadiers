# ADR 0041: Align pickup ranking with the committed movement prefix

Status: accepted within the approved offline CPU experiment.

## Context

Selecting a Pickup objective does not make candidate ranking follow that objective. The previous
ranking places demolition and full-rollout upgrade credit before progress during the three
updates actually admitted. In a native alcove fixture, a completed safe movement candidate
approaches a useful visible upgrade, while the selected plant moves away and creates a real
bomb that requires escape. This is a bounded counterexample, not an explanation of every
development loss or evidence that retained safety continuations should be interrupted.

## Decision

For Pickup objectives only, prefer candidates whose worst required branch makes strictly
positive target progress during the committed three updates. Place this boolean preference
after terminal/winning-hypothesis preference and before demolition and full-rollout upgrade
credit. Keep the existing raw progress key in its later position. Reuse the charged terrain-cost
calculation; retain enumeration, work limits, completion and survival requirements. Other
objectives and sets containing no strictly progressing candidate retain the previous ordering.

Keep admitted bomb escapes unchanged. Once a real bomb activates a validated continuation,
safety takes priority over collecting a drop. Add recipient-visible pickup facts and actual
collection identity to the existing opt-in evaluator traces; never feed evaluator state into
the controller. No live Hard70 policy or default report schema changes.

## Acceptance and interpretation

First reproduce the conflicting native choice. Then require public held-three decisions to
advance and physically collect the alcove upgrade with truthful placement/admission history.
Separately force and admit a completed plant to prove its retained escape remains intact.
Cover winning-candidate priority, neutral ranking for non-Pickup objectives, and unchanged
demolition fallback when every Pickup candidate has zero or negative committed progress.

Freeze committed source and executable, compare the development league with retained best
v1.3.55, and validate unchanged reference-only reports outside the established typed timing
fields. Report outcomes, collections, bombing and partial stall/cost evidence together.
Preserve weaker alternatives, do not claim a native fixture proves stronger play, and leave
cold held-out maps untouched. Promotion still requires the separate resource and acceptance
gates. Current work status belongs only in [BACKLOG](../../BACKLOG.md#single-player).
