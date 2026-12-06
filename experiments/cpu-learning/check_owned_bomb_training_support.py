"""Opt-in first-canonical-training-map support preflight; never trains a policy."""
from __future__ import annotations

import argparse
import importlib.metadata
import json
import platform
import sys
from pathlib import Path
from typing import Any

from check_owned_bomb_clearance import checker_main
from check_owned_bomb_skill import run_worker
from screen_programs import digest
from cpu_learning.config import CANONICAL_COHORTS, load_cohorts
from cpu_learning.owned_bomb_clearance import ClearanceController
from cpu_learning.owned_bomb_skill_check import EXPECTED_BINARY_SHA256
from cpu_learning.owned_bomb_training_support_check import (
    ARENA_SEED, COHORTS_SHA256, CONTROL_ID, EXPERIMENT_ID,
    GEOMETRY_PROFILE_ID, PREREQUISITE, SOURCE_FILES, build_report, case_manifest,
    control_contract,
)


REPORT_FILENAME = "owned-bomb-training-support.json"
_REPOSITORY = Path(__file__).parents[2]
_PREREQUISITE_REPORT = _REPOSITORY / \
    "target/cpu-clearance-control75/measurement/owned-bomb-clearance.json"
_PREREQUISITE_AUDIT = _REPOSITORY / \
    "target/cpu-clearance-control75/public-evidence-audit.json"


def load_support_fixture() -> dict[str, Any]:
    cohorts = load_cohorts(CANONICAL_COHORTS)
    if digest(CANONICAL_COHORTS) != COHORTS_SHA256:
        raise ValueError("canonical cohort bytes changed")
    training_maps = cohorts.get("trainingMaps")
    if not isinstance(training_maps, list) or not training_maps \
            or type(training_maps[0]) is not int or training_maps[0] != ARENA_SEED:
        raise ValueError("first canonical training map must remain 80")
    prerequisite = {
        "acceptedSource": PREREQUISITE["acceptedSource"],
        "acceptedReportSha256": digest(_PREREQUISITE_REPORT),
        "acceptedAuditSha256": digest(_PREREQUISITE_AUDIT),
    }
    if prerequisite != PREREQUISITE:
        raise ValueError("accepted clearance prerequisite changed")
    return {
        "arenaSeed": ARENA_SEED,
        "cohortsSha256": COHORTS_SHA256,
        "prerequisite": prerequisite,
    }


def _source_identity(provenance: dict[str, Any], provenance_path: Path) -> dict[str, Any]:
    fixture = load_support_fixture()
    base = Path(__file__).parent
    return {
        "nativeEngine": {
            "acceptedBinarySha256": EXPECTED_BINARY_SHA256,
            "provenanceSha256": digest(provenance_path.resolve()),
            "provenance": provenance,
        },
        "pythonSources": {name: digest(base / name) for name in SOURCE_FILES},
        "fixedCases": case_manifest(),
        "experimentId": EXPERIMENT_ID,
        "controlId": CONTROL_ID,
        "geometryProfileId": GEOMETRY_PROFILE_ID,
        "contract": control_contract(),
        "cohortsSha256": fixture["cohortsSha256"],
        "prerequisite": fixture["prerequisite"],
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
    row.update({
        "experimentId": EXPERIMENT_ID,
        "controlId": CONTROL_ID,
        "geometryProfileId": GEOMETRY_PROFILE_ID,
    })


def _accept(row: dict, case: dict) -> None:
    if case["control"] == "clearance-positive":
        if not (row["clearanceWitnessed"] and row["taskSucceeded"]
                and row["ownBombLifecycleWitnessed"] and row["ownAlive"]):
            raise RuntimeError("training-map positive clearance witness failed")
    elif row["clearanceWitnessed"] or row["taskSucceeded"]:
        raise RuntimeError("training-map idle negative received unsupported task credit")


def _run_worker(args: argparse.Namespace, *, worker_runner=run_worker) -> dict:
    fixture = load_support_fixture()
    return worker_runner(
        args.engine_binary, args.engine_provenance, args.output,
        manifest_builder=case_manifest, report_builder=build_report,
        identity_builder=_source_identity, controller_factory=_controller,
        decorate_row=_decorate, accept_row=_accept,
        arena_seed=fixture["arenaSeed"],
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


def finalize_parent_report(
    report: dict, expected_identity: dict, post_identity: dict,
    supervision: dict, provenance_hash: str | None = None,
) -> dict:
    native = report.get("identity", {}).get("nativeEngine", {})
    identity_ok = report.get("identity") == expected_identity == post_identity
    if provenance_hash is not None:
        identity_ok = identity_ok and native.get("acceptedBinarySha256") \
            == EXPECTED_BINARY_SHA256 and native.get("provenanceSha256") == provenance_hash
    if not identity_ok:
        report["complete"] = False
        report.setdefault("coverageErrors", []).append(
            "worker or post-run training-support identity diverged")
    if supervision.get("returncode") != 0 or supervision.get("timeLimitReached") \
            or supervision.get("remainingGroupKilled"):
        report["complete"] = False
        report.setdefault("coverageErrors", []).append("worker supervision was incomplete")
    return report


def main(argv: list[str] | None = None) -> int:
    return checker_main(
        argv, description="Frozen canonical training-map support preflight",
        report_filename=REPORT_FILENAME, worker_main=_worker_main,
        source_identity=_source_identity, report_builder=build_report,
        entrypoint=Path(__file__), parent_finalizer=finalize_parent_report,
    )


if __name__ == "__main__":
    raise SystemExit(main())
