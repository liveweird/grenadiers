"""Frozen evidence contract for the M1 owned-bomb clearance control."""
from __future__ import annotations

import math
from typing import Any

import numpy as np

from .owned_bomb_skill_check import (
    ARENA_SEED, CASE_UPDATE_CAP, EXPECTED_BINARY_SHA256, GLOBAL_EXCHANGE_CAP,
    OPPONENT_SEED, SIMULATION_SEED, UPDATE_CAP, WATCHDOG_SECONDS,
    _honest_negative_outcome, _valid_native, _valid_policy_steps,
    _valid_prefix_witness, _valid_trace,
)


CONTROL_ID = "owned-bomb-clearance-control-v1"
GEOMETRY_PROFILE_ID = "m1-public-footprint-v1"
SOURCE_FILES = (
    "check_owned_bomb_clearance.py",
    "check_owned_bomb_skill.py",
    "cpu_learning/owned_bomb_clearance_check.py",
    "cpu_learning/owned_bomb_clearance.py",
    "cpu_learning/owned_bomb_skill_check.py",
    "cpu_learning/owned_bomb_skill_env.py",
    "cpu_learning/owned_bomb_skill.py",
    "cpu_learning/program_environment.py",
    "cpu_learning/program_transition.py",
    "cpu_learning/action_program.py",
    "cpu_learning/environment.py",
    "cpu_learning/evidence.py",
    "cpu_learning/control.py",
    "cpu_learning/budget.py",
    "cpu_learning/transport.py",
    "cpu_learning/supervision.py",
    "screen_programs.py",
    "cpu_learning/program_screen_metrics.py",
    "cpu_learning/program_screen_report.py",
)


def control_contract() -> dict[str, Any]:
    return {
        "objectiveId": "owned-bomb-survival-v1",
        "preludeIds": ["east-bomb", "south-bomb"],
        "historyId": "program12-history-v1",
        "actionSpaceId": "program12-v1",
        "observationAbi": {
            "featureVersion": 1, "baseFeatures": 1576,
            "inputFeatures": 3177, "actions": 25,
        },
        "temporalTaskReward": {
            "primitiveGamma": 0.995,
            "successPrimitiveOffset": 3,
            "nativeLoss": "negative gamma^actual-terminal-primitive-offset",
            "interruption": 0.0,
            "censor": 0.0,
        },
        "geometry": {
            "cellSize": 1024, "halfFootprint": 320,
            "boardColumns": 15, "boardRows": 13,
        },
    }


def case_manifest() -> list[dict[str, Any]]:
    return [
        {"caseId": "east-clearance-positive", "preludeId": "east-bomb",
         "control": "clearance-positive", "escapeProgramId": 3},
        {"caseId": "east-clearance-negative", "preludeId": "east-bomb",
         "control": "idle-negative", "escapeProgramId": None},
        {"caseId": "south-clearance-positive", "preludeId": "south-bomb",
         "control": "clearance-positive", "escapeProgramId": 2},
        {"caseId": "south-clearance-negative", "preludeId": "south-bomb",
         "control": "idle-negative", "escapeProgramId": None},
    ]


def build_report(rows: list[dict], failures: list[dict], identity: dict) -> dict:
    return _build_report(
        rows, failures, identity, manifest=case_manifest(), arena_seed=ARENA_SEED,
        source_files=SOURCE_FILES, experiment_id=None, required_identity={},
        scope="public M1 footprint clearance conformance; no training or strength claim",
    )


def _build_report(
    rows: list[dict], failures: list[dict], identity: dict, *,
    manifest: list[dict[str, Any]], arena_seed: int, source_files: tuple[str, ...],
    experiment_id: str | None, required_identity: dict[str, Any], scope: str,
) -> dict:
    errors: list[str] = []
    if [row.get("caseId") for row in rows] != [case["caseId"] for case in manifest]:
        errors.append("exact four-case clearance coverage is required")
    if failures:
        errors.append("case failures were recorded")
    if not _valid_identity(
            identity, manifest=manifest, source_files=source_files,
            experiment_id=experiment_id, required_identity=required_identity):
        errors.append("clearance source and frozen native identity are required")
    total_exchanges = 0
    for row, expected in zip(rows, manifest):
        fixed = {
            **expected, "controlId": CONTROL_ID, "geometryProfileId": GEOMETRY_PROFILE_ID,
            "arenaSeed": arena_seed, "simulationSeed": SIMULATION_SEED,
            "opponentSeed": OPPONENT_SEED, "updateCap": UPDATE_CAP,
        }
        if experiment_id is not None:
            fixed["experimentId"] = experiment_id
        if any(row.get(key) != value for key, value in fixed.items()):
            errors.append(f"{expected['caseId']} fixed identity changed")
        updates, exchanges = row.get("nativeUpdates"), row.get("primitiveExchanges")
        if type(updates) is not int or not 0 < updates <= CASE_UPDATE_CAP \
                or type(exchanges) is not int or not 0 < exchanges <= 120 \
                or row.get("reservations") != exchanges \
                or not exchanges <= updates <= 3 * exchanges:
            errors.append(f"{expected['caseId']} accounting is invalid")
        else:
            total_exchanges += exchanges
        finalization = {"closed": True, "broken": False, "returncode": 0}
        if row.get("nativeFinalized") is not True \
                or row.get("nativeFinalization") != finalization \
                or not _valid_trace(row.get("initialPublicFacts"), row.get("publicTrace"),
                                    exchanges, updates) \
                or not _valid_prefix_witness(row.get("prefixWitness"), expected["preludeId"]) \
                or not _valid_native(row, exchanges, updates) \
                or not _valid_policy_steps(row, updates):
            errors.append(f"{expected['caseId']} native public evidence is invalid")
        positive = expected["control"] == "clearance-positive"
        if not _valid_boundaries(
                row.get("clearanceBoundaries"), row.get("policySteps"),
                row.get("publicTrace"), expected["preludeId"], positive,
                native_ending=bool(row.get("nativeTerminated") or
                                   row.get("nativeTruncated"))):
            errors.append(f"{expected['caseId']} clearance evidence is invalid")
        if positive:
            if row.get("clearanceWitnessed") is not True \
                    or row.get("taskSucceeded") is not True \
                    or row.get("ownBombLifecycleWitnessed") is not True \
                    or row.get("ownAlive") is not True \
                    or row.get("taskOutcome") != "success" \
                    or row.get("nativeOutcome") is not None:
                errors.append(f"{expected['caseId']} positive witness is incomplete")
        elif row.get("clearanceWitnessed") is not False \
                or row.get("taskSucceeded") is not False \
                or not _honest_negative_outcome(row):
            errors.append(f"{expected['caseId']} negative control is dishonest")
    if total_exchanges > GLOBAL_EXCHANGE_CAP:
        errors.append("global primitive exchange bound exceeded")
    result = {
        "schemaVersion": 1, "controlId": CONTROL_ID,
        "geometryProfileId": GEOMETRY_PROFILE_ID, "complete": not errors,
        "contract": control_contract(),
        "cases": rows, "failures": failures, "identity": identity,
        "coverageErrors": errors,
        "limits": {"watchdogSeconds": WATCHDOG_SECONDS,
                   "caseNativeUpdates": CASE_UPDATE_CAP,
                   "globalPrimitiveExchanges": GLOBAL_EXCHANGE_CAP},
        "scope": scope,
    }
    if experiment_id is not None:
        result["experimentId"] = experiment_id
    return result


def _valid_identity(
    value: Any, *, manifest: list[dict[str, Any]], source_files: tuple[str, ...],
    experiment_id: str | None, required_identity: dict[str, Any],
) -> bool:
    if not isinstance(value, dict):
        return False
    native, sources = value.get("nativeEngine"), value.get("pythonSources")
    return isinstance(native, dict) \
        and native.get("acceptedBinarySha256") == EXPECTED_BINARY_SHA256 \
        and _digest(native.get("provenanceSha256")) \
        and isinstance(sources, dict) and set(sources) == set(source_files) \
        and all(_digest(item) for item in sources.values()) \
        and value.get("fixedCases") == manifest \
        and value.get("controlId") == CONTROL_ID \
        and value.get("geometryProfileId") == GEOMETRY_PROFILE_ID \
        and value.get("contract") == control_contract() \
        and value.get("experimentId") == experiment_id \
        and all(value.get(key) == expected for key, expected in required_identity.items())


def _digest(value: Any) -> bool:
    return isinstance(value, str) and len(value) == 64 \
        and all(character in "0123456789abcdef" for character in value)


def _valid_boundaries(
    value: Any, steps: Any, trace: Any, prelude_id: str, positive: bool,
    *, native_ending: bool,
) -> bool:
    if not isinstance(value, list) or not value or not isinstance(steps, list) \
            or not isinstance(trace, list) \
            or len(value) != len(steps) + (0 if native_ending else 1):
        return False
    clocks = {item.get("runningUpdates"): item for item in trace if isinstance(item, dict)}
    escape_id = 3 if prelude_id == "east-bomb" else 2
    witnessed = False
    escapes = 0
    previous_updates = 60
    for index, item in enumerate(value):
        if not _valid_boundary(item, clocks.get(item.get("native_running_updates")),
                               prelude_id, previous_updates):
            return False
        previous_updates = item["native_running_updates"]
        clear = item["clear"]
        if index < len(steps) and item["action"] != steps[index].get("action"):
            return False
        if not positive:
            if item["action"] != 0 or item["decision"] != "idle-negative" \
                    or item["escape_count"] != 0 or item["clearance_witnessed"]:
                return False
            continue
        if clear:
            witnessed = True
            if item["action"] != 0 or item["decision"] != "idle-clear":
                return False
        elif witnessed or escapes >= 3 or item["action"] != escape_id \
                or item["decision"] != "escape":
            return False
        else:
            escapes += 1
        if item["escape_count"] != escapes \
                or item["clearance_witnessed"] != witnessed:
            return False
    return witnessed if positive else True


def _valid_boundary(
    item: Any, trace_item: Any, prelude_id: str, previous_updates: int
) -> bool:
    required = {
        "action", "decision", "escape_count", "clearance_witnessed",
        "native_running_updates", "normalized_x", "normalized_y", "x", "y",
        "observed_own_cell", "clearance_margin", "corridor_min", "corridor_max",
        "corridor_low_margin", "corridor_high_margin", "clear",
    }
    if not isinstance(item, dict) or not isinstance(trace_item, dict) \
            or set(item) != required \
            or item.get("native_running_updates") - previous_updates != 12 \
            or item.get("corridor_min") != 1344 or item.get("corridor_max") != 1728:
        return False
    numeric = (item.get("normalized_x"), item.get("normalized_y"))
    integers = tuple(item.get(key) for key in (
        "x", "y", "clearance_margin", "corridor_low_margin", "corridor_high_margin"
    ))
    if not all(isinstance(number, (int, float)) and not isinstance(number, bool)
               and math.isfinite(number) for number in numeric) \
            or not all(type(number) is int for number in integers) \
            or item.get("observed_own_cell") != [item["x"] // 1024, item["y"] // 1024] \
            or type(item.get("clear")) is not bool:
        return False
    normalized_x, normalized_y = numeric
    reproduced_x = np.float32(item["x"]) / np.float32(15 * 1024)
    reproduced_y = np.float32(item["y"]) / np.float32(13 * 1024)
    if float(reproduced_x) != normalized_x or float(reproduced_y) != normalized_y \
            or trace_item.get("ownX") != normalized_x * 15 * 1024 \
            or trace_item.get("ownY") != normalized_y * 13 * 1024 \
            or not 320 <= item["x"] <= 15 * 1024 - 320 \
            or not 320 <= item["y"] <= 13 * 1024 - 320 \
            or trace_item.get("ownAlive") is not True:
        return False
    travel = item["y"] if prelude_id == "east-bomb" else item["x"]
    orthogonal = item["x"] if prelude_id == "east-bomb" else item["y"]
    margins = (travel - 2368, orthogonal - 1344, 1728 - orthogonal)
    return margins[1] >= 0 and margins[2] >= 0 and margins == (
        item["clearance_margin"], item["corridor_low_margin"],
        item["corridor_high_margin"],
    ) and item["clear"] == (min(margins) >= 0)
