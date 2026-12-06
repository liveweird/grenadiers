"""Frozen, training-free program12-v1 development exploration screen."""
from __future__ import annotations

import argparse
import hashlib
import importlib.metadata
import json
import os
import platform
import sys
from pathlib import Path
from typing import Any

from cpu_learning.program_screen_metrics import (
    ACTION_SPACE_ID, DEVELOPMENT_MAPS, EXCHANGE_CAP, EXPECTED_BINARY_SHA256,
    EXPECTED_SOURCE, EXPECTED_VOCABULARY_SHA256, INTERACTIVE_TEST, OPPONENT_SEED,
    POLICY_SEED, REQUIRED_PYTHON_SOURCES, SIMULATION_SEED, UPDATE_CAP,
    case_manifest, measure_episode,
)
from cpu_learning.program_screen_report import build_report, finalize_parent_report


WATCHDOG_SECONDS = 120.0


class FixedCaseEngine:
    def __init__(self, engine: Any, case: dict[str, Any]) -> None:
        self.engine = engine
        self.case = case

    def exchange(self, command: dict[str, Any]) -> dict[str, Any]:
        if command.get("op") == "reset":
            command = dict(
                command,
                arenaSeed=self.case["arenaSeed"],
                simulationSeed=SIMULATION_SEED,
                opponentSeed=OPPONENT_SEED,
            )
        return self.engine.exchange(command)

    def close(self) -> None:
        self.engine.close()


def digest(path: Path) -> str:
    value = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            value.update(chunk)
    return value.hexdigest()


def validate_engine(binary: Path, provenance_path: Path) -> tuple[list[str], dict[str, Any]]:
    binary = binary.resolve()
    provenance_path = provenance_path.resolve()
    if not binary.is_file() or not os.access(binary, os.X_OK):
        raise ValueError("engine binary must be an executable local file")
    try:
        provenance = json.loads(provenance_path.read_text())
    except (OSError, ValueError) as error:
        raise ValueError("engine provenance must be readable JSON") from error
    exact = {
        "source": EXPECTED_SOURCE,
        "binarySha256": EXPECTED_BINARY_SHA256,
        "interactiveTest": INTERACTIVE_TEST,
        "featureVersion": 1,
        "featureSize": 1576,
        "policyHistorySize": 3162,
        "fixedUpdatesPerDecision": 3,
    }
    if not isinstance(provenance, dict) or any(
            provenance.get(key) != value for key, value in exact.items()):
        raise ValueError("engine provenance does not match the frozen bridge")
    recorded = provenance.get("binary")
    if not isinstance(recorded, str) or Path(recorded).resolve() != binary:
        raise ValueError("engine binary path does not match provenance")
    if digest(binary) != EXPECTED_BINARY_SHA256:
        raise ValueError("engine binary hash does not match frozen provenance")
    command = [
        str(binary), INTERACTIVE_TEST, "--exact", "--ignored", "--nocapture",
        "--test-threads=1", "--quiet",
    ]
    return command, provenance


def prepare_output(path: Path) -> Path:
    path = path.resolve()
    path.mkdir(mode=0o755, parents=False, exist_ok=False)
    return path


def supervise_worker(command: list[str], seconds: float, log_path: Path) -> dict[str, Any]:
    from cpu_learning.supervision import supervise
    return supervise(command, seconds=seconds, log_path=log_path)


def _native_identity(provenance: dict[str, Any], provenance_path: Path) -> dict[str, Any]:
    return {
        "acceptedBinarySha256": EXPECTED_BINARY_SHA256,
        "provenanceSha256": digest(provenance_path.resolve()),
        "provenance": provenance,
        "command": [
            provenance["binary"], INTERACTIVE_TEST, "--exact", "--ignored", "--nocapture",
            "--test-threads=1", "--quiet",
        ],
    }


def _source_identity(provenance: dict[str, Any], provenance_path: Path,
                     vocabulary: Any, vocab_hash: str) -> dict[str, Any]:
    base = Path(__file__).parent
    return {
        "nativeEngine": _native_identity(provenance, provenance_path),
        "vocabulary": {
            "actionSpaceId": ACTION_SPACE_ID,
            "programActions": [list(row) for row in vocabulary],
            "sha256": vocab_hash,
        },
        "cohortsSha256": digest(base / "cohorts.json"),
        "pythonSources": {name: digest(base / name) for name in REQUIRED_PYTHON_SOURCES},
        "runtimeVersions": {
            "python": sys.version,
            "platform": platform.platform(),
            "numpy": importlib.metadata.version("numpy"),
            "gymnasium": importlib.metadata.version("gymnasium"),
        },
        "policyHistoryUsed": False,
    }


def run_worker(binary: Path, provenance_path: Path, output: Path) -> dict[str, Any]:
    from cpu_learning.budget import PilotBudget
    from cpu_learning.config import CANONICAL_COHORTS, load_cohorts
    from cpu_learning.control import BudgetedEnv
    from cpu_learning.environment import GrenadiersEnv
    from cpu_learning.evidence import EvidenceEnv
    from cpu_learning.program_environment import (
        ACTION_SPACE_ID as provider_id,
        PROGRAM_ACTIONS,
        VOCABULARY_SHA256,
        ProgramEnvironment,
    )
    from cpu_learning.transport import RustEngine

    command, provenance = validate_engine(binary, provenance_path)
    if provider_id != ACTION_SPACE_ID or VOCABULARY_SHA256 != EXPECTED_VOCABULARY_SHA256:
        raise ValueError("program vocabulary identity changed")
    cases = case_manifest(load_cohorts(CANONICAL_COHORTS))
    budget = PilotBudget(
        seconds=WATCHDOG_SECONDS,
        max_samples=EXCHANGE_CAP,
        parent_deadline_monotonic=float(
            os.environ["GRENADIERS_PILOT_DEADLINE_MONOTONIC"]),
        parent_deadline_wall=float(os.environ["GRENADIERS_PILOT_DEADLINE_WALL"]),
    )
    rows: list[dict[str, Any]] = []
    failures: list[dict[str, Any]] = []
    with (output / "progress.jsonl").open("x") as progress:
        for case in cases:
            engine = RustEngine(command)
            base = GrenadiersEnv(
                FixedCaseEngine(engine, case),
                arena_seeds=(case["arenaSeed"],),
                update_cap=UPDATE_CAP,
            )
            evidence = EvidenceEnv(base)
            inner = BudgetedEnv(evidence, budget, seed_limit=EXCHANGE_CAP)
            env = ProgramEnvironment(inner) if case["mode"] == "program25" else inner
            try:
                measured = measure_episode(case["mode"], env, POLICY_SEED)
                summary = evidence.summary()
                if (summary["physicsUpdates"] != measured["actualUpdates"]
                        or summary["decisions"] != measured["primitiveExchanges"]
                        or summary["bombRequests"] != measured["bombRequests"]
                        or inner.reserved != measured["reservations"]):
                    raise RuntimeError("screen and evidence accounting diverged")
                env.close()
                row = {
                    **case, **measured, "nativeFinalized": True,
                    "engineEvidence": summary,
                }
                rows.append(row)
                progress.write(json.dumps({"accepted": row}, allow_nan=False) + "\n")
                progress.flush()
            except BaseException as error:
                try:
                    env.close()
                except BaseException as close_error:
                    error = RuntimeError(f"{error}; native close failed: {close_error}")
                failure = {"caseId": case["caseId"], "error": repr(error)}
                failures.append(failure)
                progress.write(json.dumps({"failure": failure}, allow_nan=False) + "\n")
                progress.flush()
                break
    identity = _source_identity(
        provenance, provenance_path, PROGRAM_ACTIONS, VOCABULARY_SHA256)
    return build_report(rows, failures, identity)


def _worker_main(args: argparse.Namespace) -> int:
    try:
        report = run_worker(args.engine_binary, args.engine_provenance, args.output)
        (args.output / "worker-result.json").write_text(
            json.dumps(report, allow_nan=False) + "\n", encoding="utf-8")
        return 0 if report["complete"] else 125
    except BaseException as error:
        (args.output / "worker-result.json").write_text(json.dumps({
            "complete": False,
            "cases": [],
            "failures": [{"error": repr(error)}],
        }, allow_nan=False) + "\n", encoding="utf-8")
        return 125


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Frozen program12-v1 exploration screen")
    parser.add_argument("--run", action="store_true")
    parser.add_argument("--engine-binary", type=Path)
    parser.add_argument("--engine-provenance", type=Path)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--_worker", action="store_true", help=argparse.SUPPRESS)
    args = parser.parse_args(argv)
    if not args._worker and not args.run:
        parser.error("the real screen is opt-in; pass --run")
    if not all((args.engine_binary, args.engine_provenance, args.output)):
        parser.error("--engine-binary, --engine-provenance, and --output are required")
    if args._worker:
        return _worker_main(args)

    _, provenance = validate_engine(args.engine_binary, args.engine_provenance)
    expected_native = _native_identity(provenance, args.engine_provenance)
    output = prepare_output(args.output)
    command = [
        sys.executable, "-B", str(Path(__file__).resolve()), "--_worker",
        "--engine-binary", str(args.engine_binary.resolve()),
        "--engine-provenance", str(args.engine_provenance.resolve()),
        "--output", str(output),
    ]
    supervision = supervise_worker(command, WATCHDOG_SECONDS, output / "worker.log")
    worker_complete: Any = False
    try:
        worker = json.loads((output / "worker-result.json").read_text())
        if not isinstance(worker, dict) or not isinstance(worker.get("cases"), list):
            raise ValueError("malformed worker result")
        failures = worker.get("failures")
        identity = worker.get("identity")
        if not isinstance(failures, list) or not isinstance(identity, dict):
            raise ValueError("malformed worker result")
        worker_complete = worker.get("complete")
        report = build_report(worker["cases"], failures, identity)
    except Exception as error:
        report = build_report([], [{"error": repr(error)}], {})
    report = finalize_parent_report(
        report, worker_complete, supervision, expected_native)
    (output / "screen.json").write_text(
        json.dumps(report, indent=2, allow_nan=False) + "\n")
    print(json.dumps({
        "output": str(output / "screen.json"), "complete": report["complete"],
    }, allow_nan=False))
    if report["complete"]:
        return 0
    return 124 if supervision["timeLimitReached"] else 125


if __name__ == "__main__":
    raise SystemExit(main())
