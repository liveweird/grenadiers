# Aligned-cap PPO interface — 2026-12-06

## Inactive interface

v1.3.73 adds a Gymnasium interface and fresh PPO factory above Program12. The input contains
two macro-boundary fair frames and a 25-value requested-program one-hot: 3177 values, with the
separate `program12-history-v1` identity. Primitive budget/evidence wrappers remain inside the
executor; macro selections are not primitive-budget units. Legacy tools and live Hard70 are unchanged.

The actual primitive cap must be 10800 and reset must start at zero. Nonterminal transitions
and accepted truncations are exactly twelve updates; natural termination can end earlier with
zero bootstrap. Partial truncation or collection failure closes the environment without producing
a fabricated transition. Primitive rewards retain their elapsed-time offsets; PPO uses
`.995**4`, GAE `.95**4`, rollout64/minibatch16 and the existing small CPU network.
Nominal time spans match the reference, not complete learning dynamics.

`program12-ppo-v1` metadata binds input/action/history identities, vocabulary, cap and configuration.
Checkpoint sidecars bind the bytes before PPO loading. Fresh models receive independent network
recipes; save/load checks both instantiated layers and the serialized reconstruction recipe.
This is model compatibility, not certification of the collection environment or checkpoint trust.
Only trusted local checkpoints may be loaded.

## Verification

Verified source: `deacfacc0c81efc4c06636b066df55193a9506b5`.

- All 92 isolated Python tests pass on Python 3.12.14, with repository/line-limit/diff checks.
- Fake-environment tests cover all four terminal reward offsets, reset/history/action handling,
  actual cap validation, partial truncation, error poisoning and no-sample failures.
- A 900-macro fake cap exercises `DummyVecEnv`'s final observation versus autoreset. A maintained
  SB3 64-step rollout-buffer smoke retains zero policy updates and unchanged optimizer state.
- Fresh seeded inference, owned untrained checkpoint round trips, stale metadata/hash rejection
  before library loading and changed-model rejection are verified.
- Independent review exposed shared mutable network settings and an unvalidated serialized
  recipe. Both fail against regressions, then pass after correction; final review is clear.

No `.learn()` call, policy optimizer step, real-engine training/validation episode or trainer
wiring is introduced or executed. The full regression suite still includes its existing scalar
SGD deadline-guard unit test. No `check_training.py`, training extension, held-out evaluation or
playing-strength/resource-acceptance claim is included. Idle remains legal and sparse rewards
may still favor idling; this interface does not resolve that learning problem.

## Runtime acceptance

Accepted Linux arm64 image:
`sha256:d78863401457d098dfe1c0862549c4f62d1e471190e566dc22ee1dbe0a0cbdfe`.
Server SHA-256: `3dcfde85a2d1a48b59ec76d90b92353e8cc18e63012bde19aa9685f96a11d745`.
The hardened non-root preview passes health/readiness, and all eleven served/exported assets
match v1.3.72 exactly. Required pinned Trivy scan passes zero fixable HIGH/CRITICAL; the separate
full scan records sixteen HIGH and one CRITICAL unfixed vulnerabilities and zero secrets.
Its zero command exit does not mean zero vulnerabilities.
Compose on localhost:8085 uses this exact image with diagnostics enabled. Deployed image, binary,
health/readiness and all eleven asset hashes agree; v1.3.72 remains available for rollback.
The owned preview container is removed.

Rust behavior, feature tests, frontend, APIs and third-party dependency graphs remain unchanged
apart from local product versions. Reuse v1.3.72's Rust/Linux, dependency, frontend/browser and
Kubernetes evidence. New optional tooling is verified in its supported macOS Python environment;
no Linux Gymnasium/PyTorch environment is claimed. Fresh production/image/preview/security
artifacts are under `target/cpu-program12-learning73-runtime/`; Python logs are under
`target/cpu-program12-learning73/`. Current work belongs only in
[BACKLOG.md](../../BACKLOG.md#single-player).
