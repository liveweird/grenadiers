# Local CPU learning tools

Use this isolated environment for the approved offline pilot. It is not a production dependency.
Python 3.12 and Apple Silicon macOS 14+ match the checked wheel set; other platforms need a
separately resolved and reviewed lock. Follow the [bridge contract](BRIDGE.md) and
[experiment limits](../../docs/game/cpu-challenger.md).

```sh
UV_CACHE_DIR="$PWD/target/cpu-learning-uv-cache" uv venv --python 3.12 .local-checkpoints/cpu-learning-venv
UV_CACHE_DIR="$PWD/target/cpu-learning-uv-cache" uv pip install --python .local-checkpoints/cpu-learning-venv/bin/python --require-hashes --only-binary=:all: -r experiments/cpu-learning/requirements.lock
.local-checkpoints/cpu-learning-venv/bin/python -B -m unittest discover -s experiments/cpu-learning
```

The Gymnasium adapter validates features and distinguishes natural termination from measurement
truncation. Its JSON-lines transport has bounded responses, deadlines and task-owned process
cleanup. Unit tests use short-lived local child processes and fake environment responses; these
checks do not establish Rust integration, training throughput or learned strength.

Pins: Stable-Baselines3 2.9.2, PyTorch 2.15.0 and their hash-locked dependencies. Regenerate for the
same target with `MACOSX_DEPLOYMENT_TARGET=14.0 uv pip compile --python-version 3.12 --python-platform
aarch64-apple-darwin --generate-hashes --only-binary=:all:` followed by the lock output/input paths.
Use the [supported custom environment interface](https://stable-baselines3.readthedocs.io/en/v2.9.2/guide/custom_env.html),
[Gymnasium termination contract](https://gymnasium.farama.org/api/env/) and
[uv platform-target settings](https://docs.astral.sh/uv/reference/cli/). Prefer the maintained
PPO implementation to a new optimizer implementation. Keep model/checkpoint/output files under
ignored target/ paths; never load an untrusted checkpoint.

## Run the initial pilot

Build the opt-in server tests once and copy the selected test executable before running a
long experiment; concurrent Cargo work must not replace the executable used by the learner.
The reference measurement wrapper records the test-binary path and SHA-256:

```sh
python3 -B scripts/measure-cpu-challenger.py --release --output target/cpu-learning-build.json
.local-checkpoints/cpu-learning-venv/bin/python -B experiments/cpu-learning/check_training.py --help
```

Run `experiments/cpu-learning/check_training.py --engine-binary <copied-test-binary>` using the
isolated interpreter to exercise three short real-engine seeds and reload their checkpoints.
Then start the bounded initial tranche from the repository root:

```sh
.local-checkpoints/cpu-learning-venv/bin/python -B experiments/cpu-learning/train.py --engine-binary <copied-test-binary> --output target/cpu-learning-pilot --seconds 600 --samples-per-seed 100000
```

The output path must be new. A parent process-group watchdog hard-limits the entire worker;
parent clock deadlines include imports and model startup. Every engine input reserves a decision
slot, every optimizer step checks time, and checkpoint acceptance follows verified engine exit.
Exit 125 preserves an incomplete tranche; 124 records a hard deadline. Neither is completion.
The canonical cohort and its frozen hash are mandatory; alternate/relabeled splits are rejected.
Actor/environment RNG seeds are separate. Heldout maps are never used by this trainer.

Training outcomes and structural actor-operation estimates do not establish strength or live
worker-budget acceptance. Evaluate frozen checkpoints independently before any promotion.

## Inspect the frozen initial screen

`screen.py` reloads the completed initial tranche at its canonical ignored `target/` path and
compares its three checkpoints with fresh same-seed policies on the frozen development cases.
It verifies the engine and checkpoint hashes, refuses existing output files, and never opens
held-out maps. Run it with the isolated interpreter after the initial tranche; retain its JSON
and log together. The [dated pilot record](../../docs/history/cpu-learning-pilot-2026-12-04.md)
explains the measured limits. Raw stationary time and owned-bomb-count increases are descriptive
metrics, not non-exempt stalls or useful bombing.

## Inspect program12 exploration

`ProgramEnvironment` executes a separate fixed vocabulary through ordinary primitive exchanges.
It is not a Gym training adapter and cannot reinterpret existing ten-action checkpoints. The
[program contract](../../docs/game/cpu-learning-bridge.md#program12-v1-exploration-contract)
defines its clocks, early endings and sampling limits.

The opt-in, training-free screen requires the preserved v1.3.71 bridge executable and its
provenance file; it deliberately rejects a different binary. From the repository root:

```sh
.local-checkpoints/cpu-learning-venv/bin/python -B experiments/cpu-learning/screen_programs.py \
  --run --engine-binary target/cpu-action-program71/bridge-server-tests \
  --engine-provenance target/cpu-action-program71/bridge-provenance.json \
  --output target/cpu-program12-exploration
```

The output directory must be new. The fixed screen has eight development maps, two sampling
arms, 1200-update episode caps and one 120-second watchdog. `screen.json` distinguishes complete
coverage from incomplete or censored cases; retained logs and partial records remain available.
Exit 124 means deadline; 125 means another incomplete run. Its movement and command-frequency
results establish neither learned strength nor permission for another training tranche.

## Inactive PPO interface

For an already configured `ProgramEnvironment` with the actual 10800-update cap,
`ProgramTrainingEnv(program_env)` provides 3177-value macro history and duration-aware rewards.
Keep primitive budget/evidence wrappers inside `program_env`. See the
[aligned-cap contract](../../docs/game/cpu-learning-bridge.md#inactive-aligned-cap-ppo-interface).

`cpu_learning.program_policy` exposes `build_program_policy`, `save_program_policy` and
`load_program_policy` for separately identified, CPU-only models. Checkpoints require an explicit
`.zip` suffix; the paired `.zip.metadata.json` binds compatibility fields and checkpoint bytes.
Loading validates metadata/hash before calling PPO and checks the restored model afterward.
Save rejects a changed architecture or serialization recipe before writing. Load only trusted
local checkpoints; metadata does not make an untrusted checkpoint safe.

The legacy `train.py`, `worker.py`, `check_training.py` and checkpoint tools retain their original
ten-action interpretation. They are not wired to this interface. A future runner must account
primitive exchanges and actual updates; PPO's macro `num_timesteps` is not that budget unit.
Current acceptance uses fake environments, untrained inference/save/reload and rollout-buffer
checks, without `.learn()` or policy optimizer steps.

## Inactive bomb-survival task

`OwnedBombSkillEnv(program_env, prelude_id="east-bomb")` provides a separate public-observation
skill task; `south-bomb` is its mirrored prelude. Each reset executes and charges 72 native
updates before returning the actual post-prefix frame. Native and policy clocks, task success
and native game outcomes remain separate. See the
[skill contract](../../docs/game/cpu-learning-bridge.md#inactive-owned-bomb-survival-skill).

The opt-in conformance checker uses the same preserved native executable as the exploration
screen. It runs exactly four fixed positive/negative controls, with no training or seed search:

```sh
.local-checkpoints/cpu-learning-venv/bin/python -B experiments/cpu-learning/check_owned_bomb_skill.py \
  --run --engine-binary target/cpu-action-program71/bridge-server-tests \
  --engine-provenance target/cpu-action-program71/bridge-provenance.json \
  --output target/cpu-owned-bomb-conformance
```

Use a new output directory. Retain the report, public traces and worker log together. A failed
prelude or positive witness stops the check; do not retry with different geometry or seeds.
Exit 124 means deadline; 125 means incomplete conformance. Success demonstrates this bounded
task interface, not learned strength or permission to extend the training pilot.

## Inspect full-footprint reference controls

`check_owned_bomb_clearance.py` uses the separately identified
`owned-bomb-clearance-control-v1` protocol. It requests perpendicular movement until the
measured full footprint clears the threatened spawn cell, with at most three escape programs,
then idles and rechecks clearance. Its negative controls reuse the idle action patterns under
the new manifest. The prior two-move experiment retains its failed identity and evidence.

```sh
.local-checkpoints/cpu-learning-venv/bin/python -B experiments/cpu-learning/check_owned_bomb_clearance.py \
  --run --engine-binary target/cpu-action-program71/bridge-server-tests \
  --engine-provenance target/cpu-action-program71/bridge-provenance.json \
  --output target/cpu-clearance-conformance
```

Use a new output directory and retain `owned-bomb-clearance.json`, progress and worker logs.
Keep the fixed map, seeds, case order, 360 native updates per case, 480 primitive reservations
and 120-second watchdog; there are no tuning knobs.
The [reference-control contract](../../docs/game/cpu-learning-bridge.md#full-footprint-reference-control)
defines integer position decoding, corridor bounds and failure rules. This controller supplies
no policy training, training-map acceptance or general safety guarantee.

## Inspect the first training fixture

`check_owned_bomb_training_support.py` fixes canonical `trainingMaps[0] == 80` and uses the
unchanged accepted clearance controller. It requires the retained v1.3.75 report and independent
audit at their canonical `target/cpu-clearance-control75/` paths, checking their frozen hashes
and the canonical cohort before launching an engine. Unit tests use isolated fixtures.

```sh
.local-checkpoints/cpu-learning-venv/bin/python -B experiments/cpu-learning/check_owned_bomb_training_support.py \
  --run --engine-binary target/cpu-action-program71/bridge-server-tests \
  --engine-provenance target/cpu-action-program71/bridge-provenance.json \
  --output target/cpu-training-support
```

Use a new output directory. Retain `owned-bomb-training-support.json`, progress and worker logs.
The fixed four-case preflight stops on its first failed witness without a substitute map or
automatic retry. See the [support contract](../../docs/game/cpu-learning-bridge.md#first-training-fixture-support-preflight).
Support on this fixture grants no training allowance or generalization claim.

## Compose alternating tasks

`AlternatingOwnedBombTaskEnv(factory)` in `cpu_learning.alternating_task` alternates the two
accepted prefixes on actual resets. `factory(prelude_id)` must return a fresh configured
`OwnedBombSkillEnv`, with primitive accounting inside it. The scheduler finalizes the old child
before creating another, preserves its local generation and clocks, and adds a run-level episode
ID. Factory failures must clean their construction resources before returning control.

See the [scheduler contract](../../docs/game/cpu-learning-bridge.md#inactive-alternating-task-scheduler)
for failure ownership and maintained vector-autoreset behavior. An automatic reset incurs the
next child's prelude and must be charged by any future collector.

`NativeOwnedBombTaskFactory(binary, provenance, budget)` in `cpu_learning.native_task_factory`
provides the inactive native assembly layer. Initialization validates the fixed bridge/cohort;
calling it creates one managed child for the requested prelude. Pass the same external primitive
budget across children. The factory refuses another child until clean native finalization,
and construction or cleanup failures block reuse of a dirty engine slot.

## Precheck native alternating tasks

The [integration precheck](../../docs/game/cpu-program12-pilot.md#required-native-factory-integration)
uses the preserved bridge to verify two scripted task completions plus the second completion's
automatic reset. Freeze the exact inputs into an unused directory, record the printed SHA-256,
then run the frozen check once with that digest.

```sh
.local-checkpoints/cpu-learning-venv/bin/python -B experiments/cpu-learning/check_native_task_integration.py \
  freeze target/cpu-native-integration target/cpu-action-program71/bridge-server-tests \
  target/cpu-action-program71/bridge-provenance.json
.local-checkpoints/cpu-learning-venv/bin/python -B experiments/cpu-learning/check_native_task_integration.py \
  run target/cpu-native-integration "$PRECHECK_MANIFEST_SHA256"
```

Set `PRECHECK_MANIFEST_SHA256` to the digest from the freeze command. Keep `manifest.json`,
`worker.json`, `result.json` and `worker.log` together for review. A failed or interrupted run
consumes the attempt and retains the available evidence. The script runs fixed reference
actions on map 80.

## Inactive Program12 pilot runner

The [pilot design](../../docs/game/cpu-program12-pilot.md) specifies one fresh CPU policy seed,
two direct development evaluations, one alternating training environment, and shared native
accounting. The internal runner validates earlier prechecks and the bridge before creating
an engine. It stages a potential checkpoint only after clean finalization and a positive
post-evaluation. The parent records acceptance in `pilot-result.json` after verifying the
frozen inputs, outcomes, counters, deadline and staged bytes. Partial worker and optimizer
progress have their own records.

Run the optional unit suite to verify the inactive runner. These checks use scripted Gym
environments and a fake optimizer, including with the pinned SB3 collector. Executing the
actual pilot requires separate approval under the [historical budget record](../../docs/history/cpu-learning-budget-2026-12-06.md).
