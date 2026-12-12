"""Evidence checks for the scripted native factory and scheduler precheck."""
from __future__ import annotations

import hashlib
import math
from typing import Any

import numpy as np

from .owned_bomb_skill_check import _valid_trace


TASK_UPDATE_CAP = 360
PREFIX_UPDATE_CAP = 72
RESERVATION_CAP = 288
WATCHDOG_SECONDS = 120
PRELUDE_ORDER = ("east-bomb", "south-bomb", "east-bomb")
POSITIVE_REWARD = 0.985074875


def _reward_matches(value: Any, expected: float, tolerance: float = 0.0) -> bool:
    return isinstance(value, (int, float)) and not isinstance(value, bool) \
        and math.isfinite(value) \
        and math.isclose(value, expected, rel_tol=0.0, abs_tol=tolerance)


def _engine_finalization(engine: Any) -> dict[str, Any]:
    return {
        "closed": getattr(engine, "closed", False),
        "broken": getattr(engine, "broken", True),
        "returncode": getattr(getattr(engine, "process", None), "returncode", None),
    }


def _engine_is_clean(engine: Any) -> bool:
    return _engine_finalization(engine) == {
        "closed": True, "broken": False, "returncode": 0,
    }
def _digest_observation(observation: Any) -> str | None:
    if observation is None:
        return None
    values = np.asarray(observation)
    return hashlib.sha256(
        str((values.shape, values.dtype)).encode() + values.tobytes()
    ).hexdigest()


def _replay_verified(
    initial: Any, trace: list[dict], reservations: Any,
    native_updates: Any, summary: Any,
) -> bool:
    if type(reservations) is not int or type(native_updates) is not int \
            or not isinstance(trace, list) or not isinstance(summary, dict) \
            or not _valid_trace(initial, trace, reservations, native_updates):
        return False
    return summary.get("decisions") == reservations \
        and summary.get("physicsUpdates") == native_updates \
        and summary.get("resets") == 1


def run_report(record: dict[str, Any], state: dict[str, Any] | None) -> dict[str, Any]:
    finalization = _engine_finalization(record["engine"])
    if state is None:
        return {
            "preludeId": record["preludeId"],
            "priorFinalizedBeforeCreate": record["priorFinalizedBeforeCreate"],
            "nativeFinalized": _engine_is_clean(record["engine"]),
            "nativeFinalization": finalization,
            "nativeReplayVerified": False,
            "error": "native child did not complete reset",
        }
    reset_info, last_info = state["resetInfo"], state["lastInfo"]
    reservations = getattr(record["budgeted"], "reserved", None)
    summary = record["evidence"].summary()
    terminal = state["terminalObservation"]
    next_reset = state["nextResetObservation"]
    replay_verified = _replay_verified(
        reset_info.get("initialPublicFacts"), state["trace"], reservations,
        last_info.get("nativeRunningUpdates"), summary,
    )
    native_finalized = _engine_is_clean(record["engine"])
    return {
        "runEpisodeId": reset_info.get("runEpisodeId"),
        "preludeId": reset_info.get("preludeId"),
        "generation": reset_info.get("generation"),
        "nativeRunningUpdates": last_info.get("nativeRunningUpdates"),
        "policyElapsedUpdates": last_info.get("policyElapsedUpdates"),
        "taskTerminated": last_info.get("taskTerminated"),
        "taskSucceeded": last_info.get("taskSucceeded"),
        "taskOutcome": last_info.get("taskOutcome"),
        "rawTaskReward": last_info.get("rawTaskReward"),
        "boundaryReward": state["boundaryReward"],
        "vectorReward": state["vectorReward"],
        "nativeTerminated": last_info.get("nativeTerminated"),
        "nativeTruncated": last_info.get("nativeTruncated"),
        "reservations": reservations,
        "primitiveExchanges": summary.get("decisions"),
        "engineEvidence": summary,
        "initialPublicFacts": reset_info.get("initialPublicFacts"),
        "prefixWitness": reset_info.get("prefixWitness"),
        "publicTrace": state["trace"],
        "priorFinalizedBeforeCreate": record["priorFinalizedBeforeCreate"],
        "nativeFinalized": native_finalized,
        "nativeFinalization": finalization,
        "nativeReplayVerified": native_finalized and replay_verified,
        "nativeReplayVerification": {
            "transportCloseAccepted": native_finalized,
            "publicTraceAccounting": replay_verified,
            "basis": "clean bridge exit is the exposed native Replay43 verification boundary",
        },
        "resetObservationSha256": _digest_observation(state["resetObservation"]),
        "terminalObservationSha256": _digest_observation(terminal),
        "nextResetObservationSha256": _digest_observation(next_reset),
        "terminalDiffersFromNextReset": terminal is not None and next_reset is not None
        and not np.array_equal(terminal, next_reset),
        "unusedChargedPrefix": state["unusedChargedPrefix"],
    }


def validate_completed_report(report: dict[str, Any]) -> list[str]:
    runs = report["runs"]
    errors = []
    if len(runs) != 3:
        return ["exactly three native children are required"]
    if [run.get("runEpisodeId") for run in runs] != [0, 1, 2]:
        errors.append("run episode IDs diverged")
    if tuple(run.get("preludeId") for run in runs) != PRELUDE_ORDER:
        errors.append("prelude order diverged")
    if [run.get("generation") for run in runs] != [0, 0, 0]:
        errors.append("generation was not child-local")
    for run in runs[:2]:
        if not run.get("taskTerminated") or not run.get("taskSucceeded") \
                or run.get("nativeTerminated") or run.get("nativeTruncated"):
            errors.append(f"{run.get('preludeId')} positive control did not succeed")
        if run.get("taskOutcome") != "success" or run.get("rawTaskReward") != 1.0 \
                or not _reward_matches(run.get("boundaryReward"), POSITIVE_REWARD, 1e-12) \
                or run.get("vectorReward") != float(np.float32(POSITIVE_REWARD)):
            errors.append(f"{run.get('preludeId')} reward evidence diverged")
        updates = run.get("nativeRunningUpdates")
        if type(updates) is not int or not PREFIX_UPDATE_CAP < updates <= TASK_UPDATE_CAP:
            errors.append(f"{run.get('preludeId')} exceeded its native update bound")
        if not run.get("terminalDiffersFromNextReset"):
            errors.append(f"{run.get('preludeId')} terminal/reset observations collapsed")
    for index in range(2):
        if runs[index].get("nextResetObservationSha256") \
                != runs[index + 1].get("resetObservationSha256"):
            errors.append(f"run {index} next-reset observation was not linked")
    final = runs[2]
    if final.get("nativeRunningUpdates") != PREFIX_UPDATE_CAP \
            or final.get("policyElapsedUpdates") != 0 \
            or final.get("reservations") != PREFIX_UPDATE_CAP // 3 \
            or len(final.get("publicTrace", ())) != PREFIX_UPDATE_CAP // 3 \
            or final.get("taskTerminated") is not False \
            or final.get("taskSucceeded") is not False \
            or final.get("nativeTerminated") is not False \
            or final.get("nativeTruncated") is not False \
            or final.get("unusedChargedPrefix") is not True:
        errors.append("final child was not an unused charged prefix")
    if not all(run.get("nativeFinalized") and run.get("nativeReplayVerified") for run in runs):
        errors.append("native finalization or replay was incomplete")
    if not report["exclusiveNativeOwnership"]:
        errors.append("native ownership overlapped")
    accounting = report["accounting"]
    if accounting["reservations"] != accounting["budgetSamples"] \
            or accounting["reservations"] > RESERVATION_CAP:
        errors.append("shared primitive reservation accounting diverged")
    return errors
