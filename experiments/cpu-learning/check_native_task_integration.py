#!/usr/bin/env python3
"""Freeze and supervise one scripted native factory and scheduler precheck."""
from __future__ import annotations

import argparse
import hashlib
import importlib.metadata
import json
import math
import os
import platform
import re
import sys
import time
from pathlib import Path

from cpu_learning.supervision import DEADLINE_MONOTONIC, DEADLINE_WALL, supervise
from screen_programs import digest, validate_engine


ROOT = Path(__file__).resolve().parent
WATCHDOG_SECONDS = 120
PROVENANCE_SHA256 = "cf542a5084bec38471a1b2315033e0c4c9faac80edf61c024357a46b0836c232"


def write_new(path: Path, value: dict) -> None:
    serialized = json.dumps(value, indent=2, sort_keys=True, allow_nan=False)
    with path.open("x", encoding="utf-8") as destination:
        destination.write(serialized + "\n")


def read_record(path: Path) -> dict:
    value = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(value, dict):
        raise ValueError(f"{path.name} must contain a JSON object")
    return value


def runtime_versions(lock: Path) -> dict:
    dependencies = {}
    for package, version in re.findall(
        r"^([\w-]+)==(\S+)", lock.read_text(encoding="utf-8"), re.MULTILINE
    ):
        installed = importlib.metadata.version(package)
        if installed != version:
            raise ValueError(f"install the pinned {package}=={version} before the precheck")
        dependencies[package] = installed
    executable = Path(sys.executable)
    # Keep the virtual environment path when its Python is a symlink.
    canonical_executable = executable.parent.resolve() / executable.name
    return {"python": sys.version, "executable": str(canonical_executable), "platform": platform.platform(),
            "dependencies": dependencies}


def capture_manifest(binary: Path, provenance_path: Path) -> dict:
    from cpu_learning.native_task_factory import (
        ARENA_SEED, OPPONENT_SEED, SIMULATION_SEED, UPDATE_CAP,
    )
    from cpu_learning.native_task_integration_report import (
        PREFIX_UPDATE_CAP, PRELUDE_ORDER, RESERVATION_CAP, TASK_UPDATE_CAP,
        WATCHDOG_SECONDS as TASK_WATCHDOG_SECONDS,
    )
    from cpu_learning.owned_bomb_skill_env import OBJECTIVE_ID
    from cpu_learning.program_screen_metrics import ACTION_SPACE_ID

    provenance_hash = digest(provenance_path)
    if provenance_hash != PROVENANCE_SHA256:
        raise ValueError("the separately frozen bridge provenance is required")
    if TASK_WATCHDOG_SECONDS != WATCHDOG_SECONDS:
        raise ValueError("native task and supervisor watchdogs differ")
    command, provenance = validate_engine(binary, provenance_path)
    inputs = [Path(__file__).resolve(), ROOT / "screen_programs.py", ROOT / "cohorts.json",
              ROOT / "requirements.lock", *sorted((ROOT / "cpu_learning").glob("*.py"))]
    return {
        "experiment": "owned-bomb-native-factory-integration-v1",
        "engineBinary": str(binary),
        "engineProvenance": str(provenance_path),
        "nativeEngine": {"command": command, "provenance": provenance,
                         "provenanceSha256": provenance_hash},
        "scope": {"arenaSeed": ARENA_SEED, "simulationSeed": SIMULATION_SEED,
                  "opponentSeed": OPPONENT_SEED, "preludeOrder": list(PRELUDE_ORDER),
                  "objectiveId": OBJECTIVE_ID, "actionSpaceId": ACTION_SPACE_ID,
                  "engineUpdateCap": UPDATE_CAP, "taskUpdateCap": TASK_UPDATE_CAP,
                  "finalPrefixUpdateCap": PREFIX_UPDATE_CAP,
                  "primitiveReservationCap": RESERVATION_CAP,
                  "watchdogSeconds": WATCHDOG_SECONDS, "policyUsed": False},
        "filesSha256": {str(path.relative_to(ROOT)): digest(path) for path in inputs},
        "runtime": runtime_versions(ROOT / "requirements.lock"),
    }


def freeze(output: Path, binary: Path, provenance: Path) -> str:
    manifest = {**capture_manifest(binary.resolve(), provenance.resolve()),
                "output": str(output.resolve())}
    output.mkdir()
    path = output / "manifest.json"
    write_new(path, manifest)
    return digest(path)


def validated_manifest(output: Path, sha256: str) -> dict:
    content = (output / "manifest.json").read_bytes()
    if hashlib.sha256(content).hexdigest() != sha256:
        raise ValueError("integration manifest digest differs from the frozen digest")
    frozen = json.loads(content)
    if not isinstance(frozen, dict) or frozen.get("output") != str(output.resolve()):
        raise ValueError("integration manifest identity differs from its frozen directory")
    current = {**capture_manifest(Path(frozen["engineBinary"]), Path(frozen["engineProvenance"])),
               "output": str(output.resolve())}
    if frozen != current:
        raise ValueError("integration source or runtime identity changed since freeze")
    return frozen


def verify_supervised_session() -> None:
    try:
        remaining = (float(os.environ[DEADLINE_MONOTONIC]) - time.monotonic(),
                     float(os.environ[DEADLINE_WALL]) - time.time())
    except (KeyError, ValueError) as error:
        raise ValueError("the integration worker requires its supervisor") from error
    if os.getsid(0) != os.getpid() or not all(
        math.isfinite(value) and 0 < value <= WATCHDOG_SECONDS for value in remaining
    ):
        raise ValueError("invalid supervision session or deadline")


def execute_scripted_tasks(binary: Path, provenance: Path) -> dict:
    from cpu_learning.native_task_integration import run_integration

    return run_integration(
        binary, provenance,
        parent_deadline_monotonic=float(os.environ[DEADLINE_MONOTONIC]),
        parent_deadline_wall=float(os.environ[DEADLINE_WALL]),
    )


def run_worker(output: Path, sha256: str) -> int:
    verify_supervised_session()
    if read_record(output / "started.json") != {"manifestSha256": sha256}:
        raise ValueError("supervised worker does not match the started attempt")
    manifest = validated_manifest(output, sha256)
    verify_supervised_session()
    write_new(output / "worker-claimed.json", {"manifestSha256": sha256})
    report = execute_scripted_tasks(Path(manifest["engineBinary"]), Path(manifest["engineProvenance"]))
    write_new(output / "worker.json", {**report, "manifestSha256": sha256})
    return 0 if report.get("complete") is True else 1


def run_frozen(output: Path, sha256: str) -> int:
    validated_manifest(output, sha256)
    if set(output.iterdir()) != {output / "manifest.json"}:
        raise FileExistsError("integration run directory has already been used")
    write_new(output / "started.json", {"manifestSha256": sha256})
    command = [sys.executable, "-B", str(Path(__file__).resolve()), "_worker", str(output), sha256]
    result = {"manifestSha256": sha256, "complete": False}
    try:
        supervision = supervise(command, seconds=WATCHDOG_SECONDS, log_path=output / "worker.log")
        result["supervision"] = supervision
        worker_path = output / "worker.json"
        if worker_path.is_file():
            result["workerSha256"] = digest(worker_path)
        if supervision["timeLimitReached"]:
            return 124
        if supervision["returncode"] != 0 or supervision["remainingGroupKilled"]:
            return 1
        validated_manifest(output, sha256)
        worker = read_record(worker_path)
        if worker.get("manifestSha256") != sha256 or worker.get("complete") is not True:
            raise ValueError("integration worker did not report complete frozen evidence")
        result["complete"] = True
        return 0
    except (KeyError, OSError, ValueError) as error:
        result["error"] = str(error)
        return 1
    finally:
        write_new(output / "result.json", result)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    freeze_command = commands.add_parser("freeze")
    freeze_command.add_argument("output", type=Path)
    freeze_command.add_argument("binary", type=Path)
    freeze_command.add_argument("provenance", type=Path)
    for command in ("run", "_worker"):
        run_command = commands.add_parser(command)
        run_command.add_argument("output", type=Path)
        run_command.add_argument("manifest_sha256")
    args = parser.parse_args()
    if not __debug__:
        parser.error("this runner requires unoptimized Python")
    output = args.output.resolve()
    try:
        if args.command == "freeze":
            print(freeze(output, args.binary, args.provenance))
            return 0
        if args.command == "run":
            result = run_frozen(output, args.manifest_sha256)
            print(output / "result.json")
            return result
        return run_worker(output, args.manifest_sha256)
    except (OSError, ValueError) as error:
        parser.exit(1, f"{error}\n")


if __name__ == "__main__":
    raise SystemExit(main())
