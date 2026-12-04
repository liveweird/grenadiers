"""Deterministic development-only capability screen for the completed local pilot."""
from __future__ import annotations

import hashlib
import importlib.metadata
import json
import os
import platform
import sys
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

import numpy as np

from cpu_learning.environment import FEATURE_SIZE

DEVELOPMENT_MAPS = (11, 17, 23, 29, 31, 37, 41, 43)
SIMULATION_STREAMS = (101, 211)
POLICY_SEEDS = (1001, 1002, 1003)
OPPONENT_SEED = 31
ROOT = Path(__file__).resolve().parents[2]
PILOT = ROOT / "target/cpu-learning-pilot-2026-12-04-initial"
TOOLS = ROOT / "target/cpu-learning-tools"
COHORTS = Path(__file__).with_name("cohorts.json")
OUTPUT = TOOLS / "development-screen.json"
LOG = TOOLS / "development-screen.log"
INTERACTIVE_TEST = (
    "game::rooms::roster_owner::cpu_challenger::bridge::tests::cpu_lab_v1_interactive"
)


class FixedCaseEngine:
    def __init__(self, engine: Any, *, arena_seed: int, simulation_seed: int,
                 opponent_seed: int = 31) -> None:
        self.engine = engine
        self.case = (arena_seed, simulation_seed, opponent_seed)

    def exchange(self, command: dict[str, Any]) -> dict[str, Any]:
        if command.get("op") == "reset":
            command = dict(command)
            command.update({
                "arenaSeed": self.case[0],
                "simulationSeed": self.case[1],
                "opponentSeed": self.case[2],
            })
        return self.engine.exchange(command)

    def close(self) -> None:
        self.engine.close()


def development_cases(cohorts: dict[str, Any]) -> list[dict[str, int | str]]:
    if tuple(cohorts.get("developmentMaps", ())) != DEVELOPMENT_MAPS \
            or tuple(cohorts.get("evaluationSimulationStreams", ())) != SIMULATION_STREAMS \
            or cohorts.get("initialOpponent") != "Hard70":
        raise ValueError("only the frozen development capability screen is allowed")
    return [
        {
            "caseId": f"development-map-{arena}-simulation-{simulation}",
            "arenaSeed": arena,
            "simulationSeed": simulation,
            "opponentSeed": OPPONENT_SEED,
        }
        for arena in DEVELOPMENT_MAPS
        for simulation in SIMULATION_STREAMS
    ]


def validated_checkpoints(pilot: Path) -> list[dict[str, Any]]:
    pilot = pilot.resolve()
    report = _json_object(pilot / "pilot.json")
    if report.get("schemaVersion") != 1 or report.get("complete") is not True \
            or report.get("worker", {}).get("allThreeSeedsComplete") is not True:
        raise ValueError("pilot is not complete")
    seeds = report.get("seeds")
    if not isinstance(seeds, list) or [item.get("seed") for item in seeds] != list(POLICY_SEEDS):
        raise ValueError("pilot does not contain the three frozen policy seeds")
    accepted = []
    for embedded, seed in zip(seeds, POLICY_SEEDS, strict=True):
        stored = _json_object(pilot / f"seed-{seed}.json")
        if stored != embedded or stored.get("engineFinalized") is not True \
                or stored.get("collectedTransitions") != 100_000 \
                or stored.get("measurement", {}).get("wins") != 0:
            raise ValueError("completed seed report does not match the frozen pilot")
        name = stored.get("checkpoint")
        if not isinstance(name, str):
            raise ValueError("checkpoint path is missing")
        path = (pilot / name).resolve()
        if path.parent != pilot or path.is_symlink() or not path.is_file():
            raise ValueError("checkpoint must be a local file inside the pilot directory")
        actual = digest(path)
        if actual != stored.get("checkpointSha256"):
            raise ValueError("checkpoint hash does not match completed seed report")
        accepted.append({"seed": seed, "path": path, "sha256": actual})
    return accepted


def evaluate_episode(model: Any, env: Any, case: dict[str, Any]) -> dict[str, Any]:
    observation, info = env.reset()
    observation = np.asarray(observation, dtype=np.float32)
    if observation.shape != (2 * FEATURE_SIZE + 10,):
        raise ValueError("policy did not receive the frozen fair-history shape")
    previous = observation[FEATURE_SIZE:2 * FEATURE_SIZE].copy()
    terrain_hash = _array_digest(previous[:2 * 15 * 13])
    trajectory = hashlib.sha256()
    trajectory.update(previous.astype("<f4", copy=False).tobytes())
    stationary = requested_bombs = bomb_increases = decisions = 0
    while True:
        predicted, _ = model.predict(observation, deterministic=True)
        action = int(np.asarray(predicted).item())
        if not 0 <= action < 10:
            raise ValueError("policy predicted an invalid action")
        observation, reward, terminated, truncated, info = env.step(action)
        observation = np.asarray(observation, dtype=np.float32)
        if observation.shape != (2 * FEATURE_SIZE + 10,):
            raise ValueError("policy history shape changed during episode")
        current = observation[FEATURE_SIZE:2 * FEATURE_SIZE]
        stationary += int(np.array_equal(previous[8 * 195:8 * 195 + 2],
                                         current[8 * 195:8 * 195 + 2]))
        requested_bombs += int(action >= 5)
        bomb_increases += int(current[8 * 195 + 14] > previous[8 * 195 + 14])
        decisions += 1
        trajectory.update(bytes((action,)))
        trajectory.update(current.astype("<f4", copy=False).tobytes())
        running_updates = info.get("runningUpdates")
        if type(running_updates) is not int:
            raise ValueError("episode did not report running updates")
        trajectory.update(running_updates.to_bytes(8, "little"))
        previous = current.copy()
        if terminated or truncated:
            break
    outcome = "censored"
    if terminated:
        outcome = "win" if reward > 0 else "loss" if reward < 0 else "draw"
    return {
        **case,
        "outcome": outcome,
        "reward": float(reward),
        "runningUpdates": running_updates,
        "finalPhysicalTick": info.get("physicalTick"),
        "decisionSamples": decisions,
        "rawStationaryDecisionSamples": stationary,
        "requestedBombs": requested_bombs,
        "ownedBombCountIncreaseLowerBound": bomb_increases,
        "bombMetricAssurance": (
            "public owned-live-bomb count increases only; lower bound, not actual placement"
        ),
        "terrainHash": terrain_hash,
        "recipientTrajectoryHash": trajectory.hexdigest(),
    }


def candidate_specs(checkpoints: list[dict[str, Any]]) -> list[dict[str, Any]]:
    if [item.get("seed") for item in checkpoints] != list(POLICY_SEEDS):
        raise ValueError("checkpoints do not match frozen policy seeds")
    trained = [{
        "candidateId": f"trained-{item['seed']}",
        "policySeed": item["seed"], "trained": True,
        "checkpoint": item["path"], "checkpointSha256": item["sha256"],
    } for item in checkpoints]
    untrained = [{
        "candidateId": f"untrained-{seed}", "policySeed": seed,
        "trained": False, "checkpoint": None, "checkpointSha256": None,
    } for seed in POLICY_SEEDS]
    return trained + untrained


def build_results(candidates: list[dict[str, Any]]) -> dict[str, Any]:
    rendered = []
    terrain: dict[str, list[str]] = {}
    trajectories: dict[str, list[str]] = {}
    comparison = {"trained": [], "untrained": []}
    for candidate in candidates:
        episodes = candidate["episodes"]
        summary = _summary(episodes)
        public = {key: value for key, value in candidate.items() if key != "checkpoint"}
        if candidate.get("checkpoint") is not None:
            public["checkpoint"] = str(candidate["checkpoint"])
        else:
            public["checkpoint"] = None
        public["summary"] = summary
        rendered.append(public)
        comparison["trained" if candidate["trained"] else "untrained"].extend(episodes)
        for episode in episodes:
            reference = f"{candidate['candidateId']}:{episode['caseId']}"
            terrain.setdefault(episode["terrainHash"], []).append(reference)
            trajectories.setdefault(episode["recipientTrajectoryHash"], []).append(reference)
    return {
        "candidates": rendered,
        "comparison": {name: _summary(episodes) for name, episodes in comparison.items()},
        "hashGroups": {
            "distinctTerrainHashes": len(terrain),
            "terrain": [{"hash": key, "episodes": value}
                        for key, value in sorted(terrain.items())],
            "distinctRecipientTrajectoryHashes": len(trajectories),
            "recipientTrajectories": [{"hash": key, "episodes": value}
                                      for key, value in sorted(trajectories.items())],
        },
        "confidenceIntervalsComputed": False,
        "statisticalLimitation": (
            "two simulation streams per map are paired diagnostics, not independent samples; "
            "no confidence intervals or promotion inference"
        ),
    }


def validated_engine(command_path: Path, provenance_path: Path) -> tuple[list[str], dict[str, Any]]:
    command = json.loads(command_path.read_text())
    provenance = _json_object(provenance_path)
    if not isinstance(command, list) or not command \
            or any(not isinstance(value, str) for value in command):
        raise ValueError("engine command must be a string array")
    binary = Path(command[0]).resolve()
    expected = [str(binary), INTERACTIVE_TEST, "--exact", "--ignored", "--nocapture",
                "--test-threads=1", "--quiet"]
    if command[1:] != expected[1:] or not binary.is_file() or not os.access(binary, os.X_OK):
        raise ValueError("engine command is not the frozen local interactive test")
    if digest(binary) != provenance.get("binarySha256"):
        raise ValueError("engine binary hash does not match provenance")
    frozen = {"interactiveTest": INTERACTIVE_TEST, "featureVersion": 1,
              "featureSize": 1576, "policyHistorySize": 3162,
              "fixedUpdatesPerDecision": 3}
    if any(provenance.get(key) != value for key, value in frozen.items()):
        raise ValueError("engine provenance does not match bridge v1")
    command[0] = str(binary)
    return command, provenance


def screening_sources() -> tuple[Path, ...]:
    base = Path(__file__).parent
    package = base / "cpu_learning"
    return (
        Path(__file__), base / "test_screen.py",
        *(package / name for name in (
            "config.py", "environment.py", "evidence.py", "history.py", "policy.py",
            "transport.py",
        )),
    )


def evaluate_candidate(spec: dict[str, Any], cases: list[dict[str, Any]],
                       command: list[str]) -> dict[str, Any]:
    import torch
    from stable_baselines3 import PPO
    from cpu_learning.environment import GrenadiersEnv
    from cpu_learning.evidence import EvidenceEnv
    from cpu_learning.history import ProposalHistory
    from cpu_learning.policy import build_policy
    from cpu_learning.transport import RustEngine

    torch.set_num_threads(1)
    torch.use_deterministic_algorithms(True)
    engine = RustEngine(command)
    episodes = []
    model = None
    try:
        for case in cases:
            fixed = FixedCaseEngine(
                engine, arena_seed=case["arenaSeed"],
                simulation_seed=case["simulationSeed"], opponent_seed=OPPONENT_SEED,
            )
            measured = EvidenceEnv(ProposalHistory(GrenadiersEnv(
                fixed, arena_seeds=(case["arenaSeed"],), update_cap=10_800,
            )))
            if model is None:
                model = (PPO.load(spec["checkpoint"], device="cpu") if spec["trained"]
                         else build_policy(measured, seed=spec["policySeed"]))
            episode = evaluate_episode(model, measured, case)
            evidence = measured.summary()
            if evidence["physicsUpdates"] != episode["runningUpdates"] \
                    or evidence["bombRequests"] != episode["requestedBombs"]:
                raise RuntimeError("episode evidence counters diverged")
            episode["engineEvidence"] = evidence
            episodes.append(episode)
    finally:
        engine.close()
    return {**spec, "episodes": episodes}


def run_screen() -> dict[str, Any]:
    from cpu_learning.config import load_cohorts

    if OUTPUT.exists() or LOG.exists():
        raise FileExistsError("development screen outputs must be new")
    command_path = TOOLS / "engine-command.json"
    provenance_path = TOOLS / "engine-provenance.json"
    command, engine_provenance = validated_engine(command_path, provenance_path)
    checkpoints = validated_checkpoints(PILOT)
    cases = development_cases(load_cohorts(COHORTS.resolve()))
    candidates = []
    with LOG.open("x") as log:
        for spec in candidate_specs(checkpoints):
            completed = evaluate_candidate(spec, cases, command)
            candidates.append(completed)
            event = {"candidateId": spec["candidateId"],
                     "summary": _summary(completed["episodes"])}
            log.write(json.dumps(event, allow_nan=False) + "\n")
            log.flush()
    results = build_results(candidates)
    pilot_report = _json_object(PILOT / "pilot.json")
    report = {
        "schemaVersion": 1,
        "generatedAt": datetime.now(timezone.utc).isoformat(),
        "scope": {
            "split": "development", "maps": list(DEVELOPMENT_MAPS),
            "simulationStreams": list(SIMULATION_STREAMS),
            "episodesPerCandidate": len(cases), "opponent": "queued Hard70",
            "opponentSeed": OPPONENT_SEED,
            "capabilityAsymmetry": "human-seat AI versus queued CPU",
            "claim": "development capability screen only; no rotation, production, or strength claim",
            "heldoutUsed": False,
        },
        "provenance": {
            "checkpoints": [{"seed": item["seed"], "sha256": item["sha256"]}
                            for item in checkpoints],
            "pilotComplete": pilot_report.get("complete"),
            "pilotSha256": digest(PILOT / "pilot.json"),
            "engine": engine_provenance,
            "engineCommandSha256": digest(command_path),
            "engineProvenanceSha256": digest(provenance_path),
            "cohortsSha256": digest(COHORTS),
            "sources": {str(path.relative_to(Path(__file__).parent)): digest(path)
                        for path in screening_sources()},
            "python": sys.version, "platform": platform.platform(),
            "packages": {name: importlib.metadata.version(name)
                         for name in ("torch", "stable-baselines3", "gymnasium", "numpy")},
        },
        **results,
    }
    OUTPUT.write_text(json.dumps(report, indent=2, allow_nan=False) + "\n")
    return report


def main(argv: list[str] | None = None) -> int:
    import argparse
    parser = argparse.ArgumentParser(description="Frozen development-only capability screen")
    parser.add_argument("--run", action="store_true", help="run the fixed 96-episode screen")
    args = parser.parse_args(argv)
    if not args.run:
        parser.error("the real development screen is opt-in; pass --run")
    report = run_screen()
    print(json.dumps({"output": str(OUTPUT), "comparison": report["comparison"]},
                     allow_nan=False))
    return 0


def _summary(episodes: list[dict[str, Any]]) -> dict[str, int | float]:
    decisions = sum(item["decisionSamples"] for item in episodes)
    stationary = sum(item["rawStationaryDecisionSamples"] for item in episodes)
    return {
        "episodes": len(episodes),
        "wins": sum(item["outcome"] == "win" for item in episodes),
        "losses": sum(item["outcome"] == "loss" for item in episodes),
        "draws": sum(item["outcome"] == "draw" for item in episodes),
        "censored": sum(item["outcome"] == "censored" for item in episodes),
        "runningUpdates": sum(item["runningUpdates"] for item in episodes),
        "decisionSamples": decisions,
        "rawStationaryDecisionSamples": stationary,
        "rawStationaryDecisionFraction": stationary / decisions if decisions else 0.0,
        "requestedBombs": sum(item["requestedBombs"] for item in episodes),
        "ownedBombCountIncreaseLowerBound": sum(
            item["ownedBombCountIncreaseLowerBound"] for item in episodes
        ),
    }


def digest(path: Path) -> str:
    value = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            value.update(chunk)
    return value.hexdigest()


def _array_digest(values: np.ndarray) -> str:
    return hashlib.sha256(values.astype("<f4", copy=False).tobytes()).hexdigest()


def _json_object(path: Path) -> dict[str, Any]:
    value = json.loads(path.read_text())
    if not isinstance(value, dict):
        raise ValueError(f"expected JSON object: {path}")
    return value


if __name__ == "__main__":
    raise SystemExit(main())
