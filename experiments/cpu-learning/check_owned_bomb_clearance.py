"""Opt-in frozen native check for the M1 owned-bomb clearance controller."""
from __future__ import annotations

import argparse
import importlib.metadata
import json
import platform
import sys
from pathlib import Path
from typing import Any

from check_owned_bomb_skill import run_worker
from screen_programs import digest, prepare_output, supervise_worker, validate_engine
from cpu_learning.owned_bomb_clearance import ClearanceController
from cpu_learning.owned_bomb_clearance_check import (
    CONTROL_ID, GEOMETRY_PROFILE_ID, EXPECTED_BINARY_SHA256, SOURCE_FILES,
    WATCHDOG_SECONDS, build_report, case_manifest, control_contract,
)


REPORT_FILENAME = "owned-bomb-clearance.json"


def _source_identity(provenance: dict[str, Any], provenance_path: Path) -> dict[str, Any]:
    base = Path(__file__).parent
    return {
        "nativeEngine": {
            "acceptedBinarySha256": EXPECTED_BINARY_SHA256,
            "provenanceSha256": digest(provenance_path.resolve()),
            "provenance": provenance,
        },
        "pythonSources": {name: digest(base / name) for name in SOURCE_FILES},
        "fixedCases": case_manifest(),
        "controlId": CONTROL_ID,
        "geometryProfileId": GEOMETRY_PROFILE_ID,
        "contract": control_contract(),
        "runtimeVersions": {
            "python": sys.version, "platform": platform.platform(),
            "numpy": importlib.metadata.version("numpy"),
            "gymnasium": importlib.metadata.version("gymnasium"),
        },
        "policyUsed": False,
    }


def _controller(case: dict) -> ClearanceController:
    return ClearanceController(
        case["preludeId"], positive=case["control"] == "clearance-positive"
    )


def _decorate(row: dict, _case: dict) -> None:
    row["controlId"] = CONTROL_ID
    row["geometryProfileId"] = GEOMETRY_PROFILE_ID


def _accept(row: dict, case: dict) -> None:
    if case["control"] == "clearance-positive":
        if not (row["clearanceWitnessed"] and row["taskSucceeded"]
                and row["ownBombLifecycleWitnessed"] and row["ownAlive"]):
            raise RuntimeError("positive clearance witness failed")
    elif row["clearanceWitnessed"] or row["taskSucceeded"]:
        raise RuntimeError("idle negative received unsupported task credit")


def _run_worker(args: argparse.Namespace) -> dict:
    return run_worker(
        args.engine_binary, args.engine_provenance, args.output,
        manifest_builder=case_manifest, report_builder=build_report,
        identity_builder=_source_identity, controller_factory=_controller,
        decorate_row=_decorate, accept_row=_accept,
    )


def _worker_main(args: argparse.Namespace) -> int:
    try:
        report = _run_worker(args)
    except BaseException as error:
        report = build_report([], [{"error": repr(error)}], {})
    (args.output / "worker-result.json").write_text(
        json.dumps(report, allow_nan=False) + "\n", encoding="utf-8"
    )
    return 0 if report["complete"] else 125


def checker_main(
    argv: list[str] | None = None, *,
    description: str = "Frozen owned-bomb clearance check",
    report_filename: str = REPORT_FILENAME,
    worker_main=_worker_main,
    source_identity=_source_identity,
    report_builder=build_report,
    entrypoint: Path | None = None,
    parent_finalizer=None,
) -> int:
    parser = argparse.ArgumentParser(description=description)
    parser.add_argument("--run", action="store_true")
    parser.add_argument("--engine-binary", type=Path)
    parser.add_argument("--engine-provenance", type=Path)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--_worker", action="store_true", help=argparse.SUPPRESS)
    args = parser.parse_args(argv)
    if not args._worker and not args.run:
        parser.error("the real checker is opt-in; pass --run")
    if not all((args.engine_binary, args.engine_provenance, args.output)):
        parser.error("--engine-binary, --engine-provenance, and --output are required")
    if args._worker:
        return worker_main(args)

    _, provenance = validate_engine(args.engine_binary, args.engine_provenance)
    provenance_hash = digest(args.engine_provenance.resolve())
    expected_identity = source_identity(provenance, args.engine_provenance)
    output = prepare_output(args.output)
    worker_entrypoint = Path(__file__) if entrypoint is None else entrypoint
    command = [
        sys.executable, "-B", str(worker_entrypoint.resolve()), "--_worker",
        "--engine-binary", str(args.engine_binary.resolve()),
        "--engine-provenance", str(args.engine_provenance.resolve()),
        "--output", str(output),
    ]
    supervision = supervise_worker(command, WATCHDOG_SECONDS, output / "worker.log")
    try:
        report = json.loads((output / "worker-result.json").read_text(encoding="utf-8"))
        if not isinstance(report, dict):
            raise ValueError("malformed worker result")
    except Exception as error:
        report = report_builder([], [{"error": repr(error)}], {})
    try:
        post_identity = source_identity(provenance, args.engine_provenance)
    except Exception:
        post_identity = {}
    if parent_finalizer is not None:
        report = parent_finalizer(
            report, expected_identity, post_identity, supervision, provenance_hash
        )
    else:
        native = report.get("identity", {}).get("nativeEngine", {})
        if report.get("identity") != expected_identity \
                or post_identity != expected_identity \
                or native.get("acceptedBinarySha256") != EXPECTED_BINARY_SHA256 \
                or native.get("provenanceSha256") != provenance_hash:
            report["complete"] = False
            report.setdefault("coverageErrors", []).append("worker identity diverged")
        if supervision["returncode"] != 0 or supervision["timeLimitReached"] \
                or supervision.get("remainingGroupKilled"):
            report["complete"] = False
            report.setdefault("coverageErrors", []).append(
                "worker supervision was incomplete")
    report["supervision"] = supervision
    report["parentValidatedProvenanceSha256"] = provenance_hash
    report_path = output / report_filename
    report_path.write_text(
        json.dumps(report, indent=2, allow_nan=False) + "\n", encoding="utf-8"
    )
    print(json.dumps({"output": str(report_path), "complete": report.get("complete", False)}))
    if report.get("complete"):
        return 0
    return 124 if supervision["timeLimitReached"] else 125


def main(argv: list[str] | None = None) -> int:
    return checker_main(argv)


if __name__ == "__main__":
    raise SystemExit(main())
