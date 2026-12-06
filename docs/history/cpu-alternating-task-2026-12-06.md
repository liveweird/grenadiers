# Inactive alternating task scheduler — 2026-12-06

## Bounded component

The complete pilot runner was not a safe deadline-sized increment: it still needs evaluation,
optimizer phase control, checkpoint acceptance and supervision. This slice delivers only the
alternating environment component, after the [accepted first-training-fixture support](cpu-training-support-2026-12-06.md).
The [scheduler contract](../game/cpu-learning-bridge.md#inactive-alternating-task-scheduler)
owns behavior; [BACKLOG.md](../../BACKLOG.md#single-player) owns work status.

The trusted factory returns fresh task children with their existing primitive accounting.
The scheduler finalizes the prior child before creating another, alternates east/south on
actual reset, preserves child-local generation/native clocks, and adds separate run episode
identity. It validates the existing ABI and coherent ending/duration semantics. Collection or
cleanup failure poisons the instance without returning a fabricated transition.

No native factory, optimizer/evaluation runner, model checkpoint, new source-wide pilot deadline,
training allowance, native episode, policy optimizer run or live AI improvement is included.
The underlying task/controller/primitive executor/policies and legacy trainer remain unchanged.
