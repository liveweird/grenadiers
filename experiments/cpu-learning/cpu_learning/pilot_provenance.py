"""Frozen Program12 pilot inputs and checkpoint receipt primitives."""
from __future__ import annotations

import hashlib
import json
import os
from pathlib import Path
from typing import Any


ROOT = Path(__file__).resolve().parents[1]
REPOSITORY = ROOT.parents[1]
MANIFEST = "pilot-manifest.json"
WORKER_REPORT = "pilot-worker.json"
PROGRESS_REPORT = "pilot-progress.json"
RESULT = "pilot-result.json"
STAGING = "staged"
STARTED = "pilot-started.json"
CLAIMED = "pilot-claimed.json"
CHECKPOINT = "candidate.zip"
BRIDGE_PROVENANCE_SHA256 = "cf542a5084bec38471a1b2315033e0c4c9faac80edf61c024357a46b0836c232"
PREREQUISITES = {
    "target/cpu-clearance-control75/measurement/owned-bomb-clearance.json":
        "02ea65ecf92699f3c1791bbc0d8e670ecfe583932deef16e9e3a914a46f2eed0",
    "target/cpu-clearance-control75/public-evidence-audit.json":
        "9b10f88474796ad48ec46b8aab43047e13cd7d24c40168092723ea8cd6dcb32a",
    "target/cpu-training-support76/measurement/owned-bomb-training-support.json":
        "c1b8bf833a0558194b99e69ad310e86a2a10237fba1aef4c95944c48e9b56022",
    "target/cpu-native-integration81/manifest.json":
        "b037ad78e06b2b8e10795a6aa06bc58efe780c678999a42598654ff4136ce272",
    "target/cpu-native-integration81/worker.json":
        "1b94963aac9ee02b10cec82f696deea1762701c791554a9a8cf7176bc18d9a96",
    "target/cpu-native-integration81/result.json":
        "5c3011b4f261a5379119b8a394e0567fbaaf1e0d3dc61ec4d5bf871089b174c7",
}


def file_sha256(path: Path) -> str:
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def read_record(path: Path, expected_digest: str | None = None) -> dict:
    content = path.read_bytes()
    if expected_digest is not None and hashlib.sha256(content).hexdigest() != expected_digest:
        raise ValueError(f"{path.name} differs from its frozen digest")
    record = json.loads(content)
    if not isinstance(record, dict):
        raise ValueError(f"{path.name} must contain a JSON object")
    return record


def write_record(path: Path, value: dict, *, replace: bool = False) -> None:
    payload = (json.dumps(value, sort_keys=True, indent=2, allow_nan=False) + "\n").encode()
    if replace:
        temporary = path.with_suffix(".tmp")
        temporary.write_bytes(payload)
        os.replace(temporary, path)
    else:
        with path.open("xb") as destination:
            destination.write(payload)


def capture_inputs(output: Path, binary: Path, provenance_path: Path) -> dict[str, Any]:
    # Keep heavy imports on the far side of the launcher's start clocks.
    from check_native_task_integration import runtime_versions
    from screen_programs import validate_engine

    from .alternating_task import PRELUDE_SCHEDULE
    from .config import CANONICAL_COHORTS, load_cohorts
    from .owned_bomb_skill_check import OPPONENT_SEED, SIMULATION_SEED
    from .owned_bomb_skill_env import OBJECTIVE_ID, PRELUDE_PROGRAMS, PRELUDE_UPDATES
    from .pilot_deadline import CLEANUP_RESERVE_SECONDS, PILOT_SECONDS
    from .pilot_run import PRELUDES, PRIMITIVE_LIMIT
    from .program_policy import program_policy_metadata
    from .program_screen_metrics import POLICY_SEED

    binary, provenance_path = binary.resolve(), provenance_path.resolve()
    prerequisites = {name: file_sha256(REPOSITORY / name) for name in PREREQUISITES}
    if prerequisites != PREREQUISITES or file_sha256(provenance_path) != BRIDGE_PROVENANCE_SHA256:
        raise ValueError("the preserved prechecks and bridge provenance are required")
    command, provenance = validate_engine(binary, provenance_path)
    cohorts = load_cohorts(CANONICAL_COHORTS)
    if cohorts["trainingMaps"][0] != 80 or cohorts["developmentMaps"][0] != 11 \
            or tuple(PRELUDE_SCHEDULE) != PRELUDES:
        raise ValueError("the frozen map and prelude schedule changed")
    sources = [ROOT / "program12_pilot_worker.py", ROOT / "check_native_task_integration.py",
               ROOT / "screen_programs.py",
               ROOT / "requirements.lock", CANONICAL_COHORTS,
               *sorted((ROOT / "cpu_learning").glob("*.py"))]
    return {
        "schemaVersion": 1,
        "experiment": "owned-bomb-program12-pilot-v1",
        "output": str(output.resolve()),
        "engineBinary": str(binary),
        "engineProvenance": str(provenance_path),
        "nativeEngine": {"command": command, "provenance": provenance,
                         "provenanceSha256": BRIDGE_PROVENANCE_SHA256},
        "prerequisites": prerequisites,
        "sourcesSha256": {str(path.relative_to(ROOT)): file_sha256(path) for path in sources},
        "runtime": runtime_versions(ROOT / "requirements.lock"),
        "scope": {
            "objectiveId": OBJECTIVE_ID,
            "preludeOrder": list(PRELUDE_SCHEDULE),
            "preludePrograms": {name: list(programs) for name, programs in PRELUDE_PROGRAMS.items()},
            "preludeUpdates": PRELUDE_UPDATES,
            "trainingMap": 80,
            "evaluationMap": 11,
            "simulationSeed": SIMULATION_SEED,
            "opponentSeed": OPPONENT_SEED,
            "policySeed": POLICY_SEED,
            "policy": program_policy_metadata(),
            "taskReward": {"success": 1.0, "nativeLoss": -1.0, "other": 0.0,
                           "successShaped": 0.995 ** 3},
            "limits": {"evaluationUpdates": 360, "rollouts": 8, "deliveredTransitions": 512,
                       "optimizerSteps": 128, "primitiveReservations": PRIMITIVE_LIMIT,
                       "wallSeconds": PILOT_SECONDS, "cleanupReserveSeconds": CLEANUP_RESERVE_SECONDS},
        },
    }


def freeze(output: Path, binary: Path, provenance: Path) -> str:
    inputs = capture_inputs(output, binary, provenance)
    output.mkdir()
    path = output / MANIFEST
    write_record(path, inputs)
    return file_sha256(path)


def verify_inputs(output: Path, digest: str) -> dict:
    frozen = read_record(output / MANIFEST, digest)
    current = capture_inputs(output, Path(frozen["engineBinary"]), Path(frozen["engineProvenance"]))
    if frozen != current:
        raise ValueError("pilot source, runtime or native identity changed after freeze")
    return frozen


def checkpoint_identity(output: Path, frozen: dict) -> dict:
    """Hash the staged bytes and ABI sidecar without deserializing policy data."""
    from .program_policy import program_metadata_path

    path = output / STAGING / CHECKPOINT
    sidecar = program_metadata_path(path)
    if path.parent.is_symlink() or any(
        member.is_symlink() or not member.is_file() for member in (path, sidecar)
    ):
        raise ValueError("the staged checkpoint and sidecar must be local regular files")
    digest = file_sha256(path)
    expected = {**frozen["scope"]["policy"], "checkpointSha256": digest}
    with sidecar.open("rb") as record:
        metadata = record.read()
    if json.loads(metadata) != expected:
        raise ValueError("checkpoint bytes do not match the frozen ABI metadata")
    return {
        "path": str(path.relative_to(output)),
        "sha256": digest,
        "metadataSha256": hashlib.sha256(metadata).hexdigest(),
    }
