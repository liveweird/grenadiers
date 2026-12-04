# Initial local PPO pilot — 2026-12-04

The approved AI experiment compared a small maintained learning implementation with the existing
headless game boundary. This record covers feasibility and the initial training tranche;
strength requires separate frozen-checkpoint evaluation.

## Setup and controls

Use Python 3.12.14, Stable-Baselines3 2.9.2, PyTorch 2.15.0 and Gymnasium 1.4.0 from the
hash-locked optional environment. The actor is a CPU MLP with two 16-unit hidden layers and
10 ordinary movement/Bomb actions. Its 3,162 inputs contain two fair recipient feature frames
and the previous requested action. Actor and critic receive the same permitted features.

The 15x13 duel uses real queued Hard70, rules10/ContactV2, navigation7/reward1 and accepted-input
Replay43. Optional items and environmental hazards are disabled; normal basic upgrades remain.
Every decision advances at most three running updates, respecting exact caps and natural results.
The learning seat is human-controlled in the harness, so delivery/spawn asymmetry limits comparisons.

Training maps 80–143, eight development maps and 32 held-out maps are disjoint and frozen in
`experiments/cpu-learning/cohorts.json`. The CLI pins the canonical file/hash. Policy RNG and
environment RNG have separate explicit seeds. Rewards are unshaped public outcomes: win +1,
loss -1, draw 0. Requesting a bomb earns nothing.

## Verification and resource measurement

The adapter/trainer checks pass 37 cases, including malformed data, reward integrity, process
exit verification, exact decision limits, optimizer deadlines, frozen cohorts, abnormal descendant
cleanup and incomplete-run rejection. Three short real-engine seeds each collect 512 transitions,
finalize/replay successfully, save checkpoints and reload for inference. Independent review
closed four trainer findings before the initial tranche started.

A quiet-host preflight processed 100,002 running updates in 11.856 seconds, and 10,000 learner/
environment exchanges including 156 optimizer epochs in 4.792 seconds. Peak resource observations
were 320.6 MiB for Python and 15.3 MiB for child processes. Structural actor accounting is 51,008
multiply-accumulates; it is an estimate, not live-worker WorkBudget admission.

## Initial tranche

The three-seed run completed within its 600-second process-group watchdog in
161.012 seconds. Engines finalized, checkpoint hashes validated and
`complete=true`; no deadline or descendant-cleanup fallback occurred.

| Policy seed | Environment seed | Transitions | Running updates | Wins | Losses | Bomb requests |
| --- | --- | --- | --- | --- | --- | --- |
| 1001 | 4001 | 100,000 | 296,784 | 0 | 1,608 | 46,841 |
| 1002 | 4002 | 100,000 | 296,764 | 0 | 1,618 | 56,560 |
| 1003 | 4003 | 100,000 | 296,776 | 0 | 1,612 | 50,677 |

All recorded completed training episodes were losses. These counters do not attribute death
causes or establish useful bombing. The tranche does not demonstrate improved playing strength;
it also does not establish that reinforcement learning cannot work. The accepted extension rule
requires a reproducible development signal before a larger tranche.

Tool source commit recorded by the run: `0cfc739a8fc0f434ad922946c3741f8e5d9089a8`. The tree was dirty from
concurrent experimental core work; the copied engine, tool-file hashes, package versions, cohort
hash and checkpoint hashes are retained in the manifest. Engine SHA-256:
`f2d8828bba227ee0d6af34609abd46d44f18d89acdb10401b76687acdff9a8c8`.

## Frozen development capability screen

Reload the three trained checkpoints and construct three fresh comparators with matching policy
seeds. Each runs the same eight development maps with two simulation streams: 96 natural results
in total, no cap-only censoring. No held-out maps, rotation, equal-delivery league or confidence
intervals are used. The simulation-stream pairs produced duplicate trajectories; grouping is
explicit (eight terrain groups, 45 recipient-trajectory groups), so 96 is not an independence claim.

| Candidates | Wins | Losses | Natural draws | Raw stationary fraction |
| --- | --- | --- | --- | --- |
| Three trained policies | 0 | 32 | 16 | 99.968% |
| Three fresh comparators | 0 | 48 | 0 | 97.846% |

Training converted some losses into draws, so it produced a measurable survival change. However,
near-total idling and no wins do not demonstrate useful tactical behavior. This tranche does not
justify the optional larger raw-PPO extension or live promotion. It does not show that PPO or
reinforcement learning cannot work; action abstractions, curriculum and visible-progress reward
design would constitute a separately measured variant.

Independent review recomputed summaries, checked all artifact/source/checkpoint hashes, and
confirmed trained parameters differ from fresh same-seed policies. The complete Python suite
passes 45 tests. Owned-bomb-count increases are labeled a lower bound, not placement or usefulness.
The screen report SHA-256 is `ae2ca38855bf0608280a227e882c5cc796453c7eca4624127a6efa8ea994950e`.

## Isolated release acceptance

The optional tool candidate is `2b8250c631c4b1e7493b22840f4bcaf48fcdce16`; later changes add this
release record. Independent trainer and screen reviews pass. The isolated checkout passes all
45 Python tests and repository gates. A fresh integration against the accepted bridge source
runs three discarded 512-transition validation seeds, verifies engine finalization and reloads
all checkpoints. This validates packaging; it is not an extension of the measured training tranche.
The copied clean-bridge test binary SHA-256 is
`eb8ba9cdc42ce8626125a447ca03e8ec2b4e3b4a7cf27a1726606fc1c1feda07`.
The hash-locked optional Python environment has zero known advisories in the retained dependency audit.

Production image: `sha256:d81c523a45e6659b95b263ff453e216231525f6b07adfa2877d6a41945715728`.
Server SHA-256: `f9409313675d6e3f7463b516d20e5316e45a9cbe2553e2becaf3b5e9f5e6bad8`.
Exact-image health/readiness, native multiplayer 2/2, isolated Kubernetes probes/image/binary
identity and pinned Trivy 0.74.0 scan pass (zero fixable HIGH/CRITICAL). All ten web assets equal
v1.3.41; reuse its unchanged Rust/bridge/Linux/frontend/browser/dependency acceptance. Python is
not a production dependency and the live CPU remains Hard70. Temporary runtime previews and the
Kubernetes namespace are removed. Artifact files are under `target/cpu-pilot42-*`.

Artifacts remain under `target/cpu-learning-pilot-2026-12-04-initial/` and
`target/cpu-learning-tools/`. Work status and future decisions belong in [BACKLOG.md](../../BACKLOG.md#single-player).
