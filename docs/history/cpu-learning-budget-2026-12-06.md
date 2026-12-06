# Retained policy-training timing evidence — 2026-12-06

## Scope and limitation

The retained records establish **169.924577582 seconds of known optimizer-bearing wall
intervals**. They do not establish total historical use or remaining headroom under the original
two-hour pilot limit. The first three-seed × 512 validation has no retained timing in the audited
prefixes; wider aborted or partial runs cannot be ruled out from missing files.

A bounded inventory and targeted search of retained small training/pilot summaries found no
additional trustworthy non-overlapping interval. This is incomplete accounting, not proof that
no other training occurred. A later concrete trial must acknowledge this uncertainty rather
than infer `7200 - known` or silently receive another two-hour allowance.

## Known intervals

| Record | Wall seconds | Accounting treatment |
| --- | ---: | --- |
| Initial three-seed × 100000 pilot | 161.01191016599842 | Parent supervision interval once; embedded worker/seed times overlap |
| Optimizer benchmark | 4.792114333002246 | Learner interval; weights discarded |
| Discarded three-seed × 512 packaging validation | 4.120553083001141 | Parent interval once; separate from the first untimed validation |

The sum is 169.9245775820018 seconds before rounding. These are intervals containing policy
optimization, not isolated optimizer-kernel timings. The benchmark's separate engine preflight
is 11.855583917000331 seconds and is recorded separately. Its 100002 running updates do not
belong in the optimizer interval. Development evaluation covers 96 games across six candidates,
eight maps and two streams; those dimensions are not additional multipliers.

Frozen retained records, verified against their recorded SHA-256 values:

- `target/cpu-learning-pilot-2026-12-04-initial/pilot.json`:
  `fe405b6cc9f7dae2ebc0c815a762f11c6d2e0f7a00496745026fe91a0523e28b`.
- `target/cpu-learning-tools/preflight.json`:
  `20dea79325ad4463dfe4234d4739fe83f5ece66463891b4485f3bb6ca928ebe2`.
- `target/cpu-pilot42-real-integration.log`:
  `aca7b430b4dd98f45c0cb28502a5e585ef0d5271efeae98a7db201c5f0e467d6`.
- `target/cpu-learning-tools/development-screen.json`:
  `ae2ca38855bf0608280a227e882c5cc796453c7eca4624127a6efa8ea994950e`.

The initial pilot uses native binary `f2d8828bba227ee0d6af34609abd46d44f18d89acdb10401b76687acdff9a8c8`;
the benchmark/preflight uses `c2d161a30f373940449166de89d4cf161f4d1eddad79d0eb90fdb9c692f6dabb`.
Neither is the later preserved Program12 bridge binary.

## Exclusions and interpretation

Fake CLI regression outputs with `supervision.seconds: 0.1`, no completed seeds and
`complete: false` are test fixtures, not retained training runs. Python test-suite duration,
native conformance/evaluation and production image checks remain separate evidence. The full
suite includes an existing scalar SGD guard test; it is not a new policy-training tranche.
The later inactive task/controller/scheduler work introduces no policy optimization and
does not renew the historical compute allowance.

The [bounded pilot design](../game/cpu-program12-pilot.md) specifies how a future small trial
can record complete phase accounting. Work status and any execution decision belong in
[BACKLOG.md](../../BACKLOG.md#single-player).
