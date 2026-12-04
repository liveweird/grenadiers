"""Supervised initial PPO tranche with separate policy and environment randomness."""
from __future__ import annotations

import hashlib
import importlib.metadata
import json
import platform
import os
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

from .config import Config, engine_command, load_cohorts, parse_config
from .supervision import DEADLINE_MONOTONIC, DEADLINE_WALL, supervise


def digest(path: Path) -> str:
    value = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            value.update(chunk)
    return value.hexdigest()


def write_json(path: Path, value: dict) -> None:
    temporary = path.with_suffix(path.suffix + ".tmp")
    temporary.write_text(json.dumps(value, indent=2, allow_nan=False) + "\n")
    temporary.replace(path)


def tools_manifest(config: Config) -> dict:
    base = Path(__file__).resolve().parents[3]
    result = subprocess.run(["git", "rev-parse", "HEAD"], cwd=base, capture_output=True,
                            text=True, check=True)
    files = sorted(Path(__file__).parent.glob("*.py"))
    dirty = subprocess.run(["git", "status", "--porcelain"], cwd=base, capture_output=True,
                           text=True, check=True).stdout.strip()
    return {
        "startedAt": datetime.now(timezone.utc).isoformat(),
        "toolsCommit": result.stdout.strip(), "toolsDirty": bool(dirty),
        "pilotBudgetSeconds": config.seconds, "samplesPerSeed": config.samples_per_seed,
        "toolFiles": {p.name: digest(p) for p in files},
        "engineBinarySha256": digest(config.engine_binary),
        "cohortsSha256": digest(config.cohorts),
        "requirementsSha256": digest(Path(__file__).parents[1]/"requirements.lock"),
        "python": sys.version, "platform": platform.platform(),
        "packages": {name: importlib.metadata.version(name)
                     for name in ("torch", "stable-baselines3", "gymnasium", "numpy")},
    }


def worker_main(argv=None) -> None:
    from stable_baselines3.common.callbacks import BaseCallback
    from .budget import PilotBudget
    from .control import BudgetedEnv, BudgetStop, guard_optimizer
    from .environment import GrenadiersEnv
    from .evidence import EvidenceEnv
    from .history import ProposalHistory
    from .policy import actor_work, build_policy
    from .transport import RustEngine

    config = parse_config(argv)
    cohorts = load_cohorts(config.cohorts)
    env_seeds = cohorts["trainingEnvironmentSeeds"]
    budget = PilotBudget(
        seconds=config.seconds, max_samples=3 * config.samples_per_seed,
        parent_deadline_monotonic=float(os.environ[DEADLINE_MONOTONIC]),
        parent_deadline_wall=float(os.environ[DEADLINE_WALL]),
    )
    summaries = []

    class Limit(BaseCallback):
        def _on_step(self):
            at_complete_rollout = self.num_timesteps % self.model.n_steps == 0
            return budget.time_available() and (
                self.num_timesteps < config.samples_per_seed or at_complete_rollout
            )

    for seed, environment_seed in zip(cohorts["trainingSeeds"], env_seeds, strict=True):
        if not budget.available():
            break
        started = time.monotonic()
        measured = EvidenceEnv(ProposalHistory(GrenadiersEnv(
            RustEngine(engine_command(config)), arena_seeds=cohorts["trainingMaps"],
        )))
        env = BudgetedEnv(measured, budget, seed_limit=config.samples_per_seed)
        model = None
        hook = None
        ended_by_budget = False
        try:
            model = build_policy(env, seed=seed)
            # Override SB3's queued environment seed without changing policy RNG or weights.
            model.get_env().seed(environment_seed)
            hook = guard_optimizer(model.policy.optimizer, budget)
            try:
                model.learn(total_timesteps=config.samples_per_seed, callback=Limit())
            except BudgetStop:
                ended_by_budget = True
        finally:
            if hook is not None:
                hook.remove()
            env.close()  # A nonzero Rust exit or failed replay prevents checkpoint acceptance.
        if model is None:
            raise RuntimeError("policy initialization failed")
        checkpoint = f"seed-{seed}.zip"
        model.save(config.output/checkpoint)
        summary = {
            "seed": seed, "environmentSeed": environment_seed, "checkpoint": checkpoint,
            "checkpointSha256": digest(config.output/checkpoint),
            "measurement": measured.summary(), "collectedTransitions": model.num_timesteps,
            "optimizerEpochs": model._n_updates, "actorWork": actor_work(model),
            "seconds": time.monotonic() - started, "endedByBudget": ended_by_budget,
            "engineFinalized": True,
        }
        summaries.append(summary)
        write_json(config.output/f"seed-{seed}.json", summary)
        print(json.dumps(summary), flush=True)
    write_json(config.output/"worker.json", {
        "schemaVersion": 1, "seeds": summaries, "reservedDecisionSlots": budget.samples,
        "seconds": budget.elapsed(), "allThreeSeedsComplete": len(summaries) == 3 and all(
            seed["collectedTransitions"] == config.samples_per_seed for seed in summaries),
        "scope": "training outcomes only; no heldout or production strength claim",
    })


def complete_tranche(report: dict, config: Config) -> bool:
    if report.get("schemaVersion") != 1 or report.get("allThreeSeedsComplete") is not True:
        return False
    seeds = report.get("seeds")
    expected = load_cohorts(config.cohorts)["trainingSeeds"]
    if not isinstance(seeds, list) or len(seeds) != 3:
        return False
    if [seed.get("seed") for seed in seeds if isinstance(seed, dict)] != expected:
        return False
    for seed in seeds:
        if seed.get("engineFinalized") is not True \
                or type(seed.get("collectedTransitions")) is not int \
                or seed["collectedTransitions"] != config.samples_per_seed \
                or seed.get("measurement", {}).get("decisions") != config.samples_per_seed:
            return False
        checkpoint = seed.get("checkpoint")
        if not isinstance(checkpoint, str):
            return False
        path = (config.output/checkpoint).resolve()
        if not path.is_relative_to(config.output) or not path.is_file() \
                or digest(path) != seed.get("checkpointSha256"):
            return False
    return True


def main(argv=None) -> int:
    arguments = list(sys.argv[1:] if argv is None else argv)
    config = parse_config(arguments)
    load_cohorts(config.cohorts)
    config.output.mkdir(parents=True, exist_ok=False)
    manifest = tools_manifest(config)
    write_json(config.output/"manifest.json", manifest)
    worker = Path(__file__).resolve().parents[1]/"worker.py"
    supervision = supervise([sys.executable, "-B", str(worker), *arguments],
                            seconds=config.seconds, log_path=config.output/"worker.log")
    worker_report = config.output/"worker.json"
    try:
        completed = json.loads(worker_report.read_text()) if worker_report.exists() else {}
    except (ValueError, OSError):
        completed = {}
    if not isinstance(completed, dict):
        completed = {}
    complete = supervision["returncode"] == 0 and not supervision["timeLimitReached"] \
        and not supervision.get("remainingGroupKilled", False) and complete_tranche(completed, config)
    result = {"schemaVersion": 1, "manifest": manifest, "supervision": supervision,
              "seeds": completed.get("seeds", []), "worker": completed, "complete": complete}
    write_json(config.output/"pilot.json", result)
    print(json.dumps({"output": str(config.output), "supervision": supervision,
                      "completedSeeds": len(result["seeds"]), "complete": complete}), flush=True)
    if supervision["timeLimitReached"]:
        return 124
    return supervision["returncode"] or (0 if complete else 125)
