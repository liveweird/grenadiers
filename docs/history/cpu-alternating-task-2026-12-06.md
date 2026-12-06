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

## Verification

Verified source: `a4b5351dc89a63033a1641c7d29d4bb481c52a07`.
All 145 optional Python tests pass on Python 3.12.14 in 1.893 seconds. The scheduler's eight
focused tests pass in 0.003 seconds; repository, line-limit and diff gates pass. Independent
source review is clear. Review corrected shifted child Discrete starts, nonboolean/ending
reset metadata and partial nonterminal/truncated macros. Valid partial native termination is
retained, and shared owner constants are reused without a dependency cycle.

Fake children establish deterministic alternation, close-before-create ordering, local versus
run IDs, copied observations, identity/space/clock rejection, idempotent cleanup and permanent
poisoning after collection failures. The maintained `DummyVecEnv` test returns the next child's
reset observation while preserving the previous terminal frame and run ID. Its fake ledger
records **144 prefix updates/48 prefix exchanges plus 12 macro updates** after one requested
terminal vector step. The 48 count is prefix-only; the test does not independently count macro
primitive exchanges. A failed next-child reset raises before the vector step returns a sample,
and both owned children are closed.

No real scheduler/native integration, `.learn()`, policy optimizer step, model work or training
is performed. Existing native/task results remain scoped to their accepted source identities.
The full suite retains its pre-existing scalar SGD deadline-guard unit test.

## Runtime acceptance

Accepted Linux arm64 image:
`sha256:b7694160920a1a93ca8e5ed8fccc7f42cefc88f31ac8818aa480f653a61091c6`.
Server SHA-256: `345f261f8a63b2ce1149c5a3b767ba74d20f8a16c279d5cb4ea1e975da12e500`.
The fresh production build and hardened non-root preview pass health/readiness and all eleven
asset comparisons with v1.3.76. Normative pinned Trivy has zero fixable HIGH/CRITICAL;
the full scan retains sixteen HIGH and one CRITICAL unfixed vulnerabilities and zero secrets.

Compose on localhost:8085 uses the exact image with diagnostics enabled. Deployed image,
server bytes, health/readiness and all eleven assets match acceptance; v1.3.76 remains available
for rollback. Owned preview, source archive and extraction containers are removed. Runtime
evidence remains under `target/cpu-alternating-task77-runtime/`; deployed proof is
`target/cpu-alternating-task77-deployed.json`.

Unchanged Rust/Linux, dependency, frontend/browser and Kubernetes evidence is reused from
v1.3.76. Optional Python checks use the supported macOS environment; no Linux Gymnasium/PyTorch
validation or stronger live opponent is claimed.
