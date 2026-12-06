# Full-footprint reference control — 2026-12-06

## Separate experimental decision

The [v1.3.74 control](cpu-owned-bomb-skill-2026-12-06.md) remains failed and stopped at its
frozen source. Its first positive entered a target tile but retained approximately 76 units
of footprint overlap with the old row. No later v1.3.74 cases or conditional training-map
preflight are executed.

Architectural review accepts a distinct successor hypothesis: an observation-conditioned
reference control can witness the unchanged task after measuring full-footprint clearance.
New labels alone would not satisfy the prior stop rule. The new contract changes the control
algorithm, keeps the old failure, and explicitly reuses idle negative patterns under its own
manifest. It permits one new, independently reviewed and source-frozen invocation.

`owned-bomb-clearance-control-v1` reads actual public positions under the fixed
`m1-public-footprint-v1` geometry. It checks unique integer decoding, actor-plane agreement,
body/corridor bounds and the exact tangency threshold. Before clearance it requests the
declared perpendicular program, up to three times; afterward it idles and rechecks clearance.
The [bridge contract](../game/cpu-learning-bridge.md#full-footprint-reference-control) owns
the details; [BACKLOG.md](../../BACKLOG.md#single-player) owns work status.

Task reward, observer, native prefix, 3177/25 ABI, legacy trainers and live Hard70 are unchanged.
No policy, optimizer step, model checkpoint, new training allowance or held-out use is included.
Geometric clearance certifies separation from spawn cell `(1,1)` only; the native lifecycle
witness must still be measured separately. No killing-source or playing-strength claim follows.
