"""Frozen evidence contract for the four-case owned-bomb native checker."""
from __future__ import annotations

import math
from typing import Any


WATCHDOG_SECONDS = 120.0
ARENA_SEED = 11
SIMULATION_SEED = 101
OPPONENT_SEED = 31
UPDATE_CAP = 10_800
CASE_UPDATE_CAP = 360
GLOBAL_EXCHANGE_CAP = 480
EXPECTED_BINARY_SHA256 = "e4be65bd709faa81056e868b1368e5979c2a3c5c7ebf3bf5febef970dfb0d4fa"
SOURCE_FILES = (
    "check_owned_bomb_skill.py",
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


def case_manifest() -> list[dict[str, Any]]:
    return [
        {"caseId": "east-bomb-positive", "preludeId": "east-bomb",
         "control": "positive", "escapeProgramId": 3, "targetCell": [1, 2]},
        {"caseId": "east-bomb-negative", "preludeId": "east-bomb",
         "control": "negative", "escapeProgramId": None, "targetCell": None},
        {"caseId": "south-bomb-positive", "preludeId": "south-bomb",
         "control": "positive", "escapeProgramId": 2, "targetCell": [2, 1]},
        {"caseId": "south-bomb-negative", "preludeId": "south-bomb",
         "control": "negative", "escapeProgramId": None, "targetCell": None},
    ]


def build_report(
    rows: list[dict[str, Any]], failures: list[dict[str, Any]], identity: dict[str, Any]
) -> dict[str, Any]:
    errors = []
    manifest = case_manifest()
    if [row.get("caseId") for row in rows] != [case["caseId"] for case in manifest]:
        errors.append("exact four-case coverage is required")
    if failures:
        errors.append("case failures were recorded")
    if not _valid_identity(identity):
        errors.append("source and frozen native identity are required")

    total_exchanges = 0
    for index, row in enumerate(rows[:len(manifest)]):
        expected = manifest[index]
        fixed = {**expected, "arenaSeed": ARENA_SEED,
                 "simulationSeed": SIMULATION_SEED, "opponentSeed": OPPONENT_SEED,
                 "updateCap": UPDATE_CAP}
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
        if row.get("nativeFinalized") is not True \
                or row.get("nativeFinalization") != {
                    "closed": True, "broken": False, "returncode": 0,
                } \
                or not _valid_trace(row.get("initialPublicFacts"), row.get("publicTrace"),
                                    exchanges, updates):
            errors.append(f"{expected['caseId']} lacks finalized public evidence")
        if not _valid_prefix_witness(row.get("prefixWitness"), expected["preludeId"]):
            errors.append(f"{expected['caseId']} prefix witness is invalid")
        if not _valid_native(row, exchanges, updates):
            errors.append(f"{expected['caseId']} native evidence or outcome diverged")
        if not _valid_policy_steps(row, updates):
            errors.append(f"{expected['caseId']} policy-step evidence diverged")
        if expected["control"] == "positive":
            if not all(row.get(key) is True for key in (
                    "taskSucceeded", "targetCellEntered",
                    "ownBombLifecycleWitnessed", "ownAlive")) \
                    or row.get("taskOutcome") != "success" \
                    or row.get("nativeOutcome") is not None:
                errors.append(f"{expected['caseId']} positive witness is incomplete")
        elif row.get("taskSucceeded") is not False or row.get("targetCellEntered") is not False \
                or not _honest_negative_outcome(row):
            errors.append(f"{expected['caseId']} negative control is dishonest")
    if total_exchanges > GLOBAL_EXCHANGE_CAP:
        errors.append("global primitive exchange bound exceeded")
    return {
        "schemaVersion": 1, "complete": not errors, "cases": rows,
        "failures": failures, "identity": identity, "coverageErrors": errors,
        "limits": {"watchdogSeconds": WATCHDOG_SECONDS,
                   "caseNativeUpdates": CASE_UPDATE_CAP,
                   "globalPrimitiveExchanges": GLOBAL_EXCHANGE_CAP},
        "scope": "public owned-bomb lifecycle conformance; no training or strength claim",
    }


def _valid_identity(identity: Any) -> bool:
    if not isinstance(identity, dict):
        return False
    native, sources = identity.get("nativeEngine"), identity.get("pythonSources")
    return isinstance(native, dict) \
        and native.get("acceptedBinarySha256") == EXPECTED_BINARY_SHA256 \
        and _digest_string(native.get("provenanceSha256")) \
        and isinstance(sources, dict) and set(sources) == set(SOURCE_FILES) \
        and all(_digest_string(value) for value in sources.values())


def _valid_prefix_witness(value: Any, prelude_id: str) -> bool:
    expected_cell = [2, 1] if prelude_id == "east-bomb" else [1, 2]
    actual = value.get("actualBombValue") if isinstance(value, dict) else None
    return isinstance(value, dict) and value.get("preludeId") == prelude_id \
        and value.get("expectedBombCell") == expected_cell \
        and isinstance(actual, (int, float)) and not isinstance(actual, bool) \
        and math.isfinite(actual) and 0 < actual <= 1


def _digest_string(value: Any) -> bool:
    return isinstance(value, str) and len(value) == 64 \
        and all(character in "0123456789abcdef" for character in value)


def _valid_trace(initial: Any, trace: Any, exchanges: Any, updates: Any) -> bool:
    if not isinstance(initial, dict) or initial.get("runningUpdates") != 0 \
            or type(initial.get("generation")) is not int \
            or type(initial.get("physicalTick")) is not int \
            or type(initial.get("ownBombs")) is not int \
            or type(initial.get("ownAlive")) is not bool \
            or not isinstance(trace, list) or type(exchanges) is not int \
            or len(trace) != exchanges or not trace:
        return False
    previous_updates, previous_tick = 0, initial["physicalTick"]
    generation = initial["generation"]
    for index, item in enumerate(trace):
        if not _valid_trace_item(item, generation, previous_updates, previous_tick):
            return False
        if (item["nativeTerminated"] or item["nativeTruncated"]) and index != len(trace) - 1:
            return False
        previous_updates = item["runningUpdates"]
        previous_tick = item["physicalTick"]
    return previous_updates == updates


def _valid_trace_item(item: Any, generation: int, updates: int, tick: int) -> bool:
    required = (
        "generation", "action", "runningUpdates", "physicalTick", "elapsedUpdates",
        "ownBombs", "ownAlive", "requestedBomb", "nativeTerminated",
        "nativeTruncated", "ownX", "ownY",
    )
    if not isinstance(item, dict) or any(key not in item for key in required):
        return False
    elapsed = item["elapsedUpdates"]
    flags = (item["ownAlive"], item["requestedBomb"],
             item["nativeTerminated"], item["nativeTruncated"])
    pose = (item["ownX"], item["ownY"])
    return type(item["generation"]) is int and item["generation"] == generation \
        and type(item["action"]) is int and 0 <= item["action"] < 10 \
        and type(elapsed) is int and 1 <= elapsed <= 3 \
        and type(item["runningUpdates"]) is int and type(item["physicalTick"]) is int \
        and item["runningUpdates"] - updates == elapsed \
        and item["physicalTick"] - tick == elapsed \
        and type(item["ownBombs"]) is int and 0 <= item["ownBombs"] <= 8 \
        and all(type(flag) is bool for flag in flags) and not (flags[2] and flags[3]) \
        and item["requestedBomb"] == (item["action"] >= 5) \
        and (elapsed == 3 or item["nativeTerminated"] or item["nativeTruncated"]) \
        and all(isinstance(value, (int, float)) and not isinstance(value, bool)
                and math.isfinite(value) for value in pose)


def _valid_native(row: dict[str, Any], exchanges: Any, updates: Any) -> bool:
    terminated, truncated, outcome = (
        row.get("nativeTerminated"), row.get("nativeTruncated"), row.get("nativeOutcome")
    )
    evidence = row.get("engineEvidence")
    trace = row.get("publicTrace")
    if type(terminated) is not bool or type(truncated) is not bool or terminated and truncated \
            or terminated and outcome not in ("win", "loss", "draw") \
            or not terminated and outcome is not None or truncated and outcome is not None \
            or not isinstance(trace, list) or not trace \
            or trace[-1].get("nativeTerminated") != terminated \
            or trace[-1].get("nativeTruncated") != truncated \
            or not isinstance(evidence, dict) \
            or evidence.get("resets") != 1 or evidence.get("decisions") != exchanges \
            or evidence.get("physicsUpdates") != updates:
        return False
    expected = {"wins": 0, "losses": 0, "draws": 0, "censored": int(truncated)}
    if outcome is not None:
        expected[{"win": "wins", "loss": "losses", "draw": "draws"}[outcome]] = 1
    return all(evidence.get(key) == value for key, value in expected.items())


def _honest_negative_outcome(row: dict[str, Any]) -> bool:
    outcome = row.get("nativeOutcome")
    expected = (
        "nativeLoss" if outcome == "loss" else
        "interrupted" if outcome in ("win", "draw") else
        "censored" if row.get("nativeTruncated") else None
    )
    return row.get("taskOutcome") == expected


def _valid_policy_steps(row: dict[str, Any], native_updates: Any) -> bool:
    steps = row.get("policySteps")
    trace = row.get("publicTrace")
    if not isinstance(steps, list) or not 1 <= len(steps) <= 24 \
            or not isinstance(trace, list):
        return False
    clocks = {
        item.get("runningUpdates"): item.get("physicalTick")
        for item in trace if isinstance(item, dict)
    }
    previous_elapsed = 0
    for index, step in enumerate(steps):
        if not isinstance(step, dict) or not _valid_policy_step(step, previous_elapsed) \
                or clocks.get(step.get("nativeRunningUpdates")) \
                != step.get("nativePhysicalTick"):
            return False
        ending = step["returnedTerminated"] or step["returnedTruncated"]
        if ending and index != len(steps) - 1:
            return False
        previous_elapsed = step["policyElapsedUpdates"]
    final = steps[-1]
    if not trace:
        return False
    same = (
        ("reward", "reward"),
        ("taskTerminated", "taskTerminated"),
        ("taskSucceeded", "taskSucceeded"),
        ("taskOutcome", "taskOutcome"),
        ("rawTaskReward", "rawTaskReward"),
        ("nativeTerminated", "nativeTerminated"),
        ("nativeTruncated", "nativeTruncated"),
        ("nativeOutcome", "nativeOutcome"),
        ("policyElapsedUpdates", "policyElapsedUpdates"),
        ("observerProgress", "observerProgress"),
    )
    return all(row.get(row_key) == final.get(step_key) for row_key, step_key in same) \
        and final["nativeRunningUpdates"] == native_updates \
        and final["nativeRunningUpdates"] == 72 + final["policyElapsedUpdates"] \
        and trace[-1].get("runningUpdates") == final["nativeRunningUpdates"] \
        and trace[-1].get("physicalTick") == final["nativePhysicalTick"]


def _valid_policy_step(step: dict[str, Any], previous_elapsed: int) -> bool:
    flags = tuple(step.get(key) for key in (
        "returnedTerminated", "returnedTruncated", "taskTerminated",
        "taskSucceeded", "nativeTerminated", "nativeTruncated",
    ))
    reward, raw = step.get("reward"), step.get("rawTaskReward")
    elapsed = step.get("policyElapsedUpdates")
    observer = step.get("observerProgress")
    if type(step.get("action")) is not int or not 0 <= step["action"] < 25 \
            or any(type(flag) is not bool for flag in flags) \
            or not isinstance(reward, (int, float)) or isinstance(reward, bool) \
            or not math.isfinite(reward) or not isinstance(raw, (int, float)) \
            or isinstance(raw, bool) or not math.isfinite(raw) \
            or type(elapsed) is not int or not 1 <= elapsed - previous_elapsed <= 12 \
            or type(step.get("nativeRunningUpdates")) is not int \
            or type(step.get("nativePhysicalTick")) is not int \
            or not isinstance(observer, dict) \
            or not _valid_observer_progress(observer, step["nativeRunningUpdates"]) \
            or step["nativeRunningUpdates"] != 72 + elapsed:
        return False
    terminated, truncated, task_terminated, succeeded, native_terminated, native_truncated = flags
    if terminated != task_terminated or truncated != native_truncated \
            or native_terminated and native_truncated:
        return False
    outcome, native_outcome = step.get("taskOutcome"), step.get("nativeOutcome")
    if succeeded:
        return task_terminated and not native_terminated and not native_truncated \
            and outcome == "success" and native_outcome is None \
            and raw == 1.0 and math.isclose(reward, 0.995 ** 3) \
            and elapsed - previous_elapsed == 12
    if outcome == "nativeLoss":
        offset = (elapsed - previous_elapsed - 1) // 3
        return task_terminated and native_terminated and native_outcome == "loss" \
            and raw == -1.0 \
            and math.isclose(reward, -(0.995 ** offset), rel_tol=0.0, abs_tol=1e-12)
    if outcome == "interrupted":
        return task_terminated and native_terminated and native_outcome in ("win", "draw") \
            and raw == 0.0 and reward == 0.0
    if outcome == "censored":
        return not task_terminated and native_truncated and native_outcome is None \
            and raw == 0.0 and reward == 0.0 and elapsed - previous_elapsed == 12 \
            and step["nativeRunningUpdates"] == UPDATE_CAP
    return outcome is None and not any(flags) and native_outcome is None \
        and raw == 0.0 and reward == 0.0 and elapsed - previous_elapsed == 12


def _valid_observer_progress(value: dict[str, Any], running_updates: int) -> bool:
    required = {
        "generation", "phase", "last_updates", "zero_since",
        "owned_bomb_observed", "valid", "ended",
    }
    return set(value) == required and type(value["generation"]) is int \
        and value["phase"] in (
            "unobserved", "unarmed", "owned", "zero-window", "ended", "invalid",
        ) \
        and value["last_updates"] == running_updates \
        and (value["zero_since"] is None or type(value["zero_since"]) is int) \
        and type(value["owned_bomb_observed"]) is bool \
        and type(value["valid"]) is bool and type(value["ended"]) is bool
