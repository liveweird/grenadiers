"""Verify phase and accounting evidence before accepting a pilot checkpoint."""
from __future__ import annotations

import re

from .pilot_run import PHASE_COUNTERS, PRELUDES, outcome, phase_totals


def _count(record: dict, key: str, maximum: int) -> int:
    value = record[key]
    if type(value) is not int or not 0 <= value <= maximum:
        raise ValueError(f"{key} is outside the frozen limit")
    return value


def _verify_evaluation(phase: dict, scope: dict) -> None:
    accounting = phase["accounting"]
    if phase["complete"] is not True or phase["failures"] \
            or accounting["allChildrenFinalized"] is not True \
            or accounting["childrenStarted"] != 2 or accounting["childrenFinalized"] != 2:
        raise ValueError("the worker reported an incomplete evaluation")
    for field in PHASE_COUNTERS:
        actual = sum(_count(run, field, scope["limits"]["evaluationUpdates"])
                     for run in phase["runs"])
        if actual != accounting[field]:
            raise ValueError("evaluation counters do not match per-case evidence")
    prefix = scope["preludeUpdates"]
    cap = scope["limits"]["evaluationUpdates"]
    for run in phase["runs"]:
        censored = run["censored"]
        if type(censored) is not bool or not prefix <= run["nativeRunningUpdates"] <= cap \
                or run["macroSelections"] > (cap - prefix) // 12 \
                or run["macroSelections"] != run["deliveredTransitions"] \
                or run["nativeFinalization"] != {"closed": True, "broken": False, "returncode": 0}:
            raise ValueError("evaluation outcome exceeds its native bounds")
        _verify_evaluation_outcome(run, scope)


def _verify_evaluation_outcome(run: dict, scope: dict) -> None:
    reward = scope["taskReward"]
    if run["censored"]:
        valid = (
            run["status"] == "censored" and run["nativeOutcome"] is None
            and run["nativeRunningUpdates"] == scope["limits"]["evaluationUpdates"]
            and run["taskTerminated"] is False and run["taskSucceeded"] is False
            and run["nativeTerminated"] is False and run["nativeTruncated"] is False
            and run["rawTaskReward"] == reward["other"]
        )
    elif run["taskSucceeded"] is True:
        valid = (
            run["status"] == "completed" and run["taskOutcome"] == "success"
            and run["taskTerminated"] is True and run["nativeOutcome"] is None
            and run["nativeTerminated"] is False and run["nativeTruncated"] is False
            and run["rawTaskReward"] == reward["success"]
            and run["reward"] == reward["successShaped"]
        )
    else:
        expected = {"loss": ("nativeLoss", reward["nativeLoss"]),
                    "draw": ("interrupted", reward["other"]),
                    "win": ("interrupted", reward["other"])}
        valid = (
            run["status"] == "completed" and run["taskSucceeded"] is False
            and run["taskTerminated"] is True and run["nativeTerminated"] is True
            and run["nativeTruncated"] is False
            and (run["taskOutcome"], run["rawTaskReward"]) == expected.get(run["nativeOutcome"])
        )
    if not valid:
        raise ValueError("evaluation outcome lacks its frozen task and reward evidence")


def _verify_experience(report: dict, scope: dict) -> None:
    limit = scope["limits"]["primitiveReservations"]
    for phase in (report["baseline"], report["post"]):
        if phase is not None:
            _verify_evaluation(phase, scope)
    recorded = report["accounting"]
    totals = phase_totals(report)
    if totals != {field: recorded[field] for field in PHASE_COUNTERS}:
        raise ValueError("phase accounting does not match the reported totals")
    reservations = _count(recorded, "reservations", limit)
    exchanges = _count(recorded, "primitiveExchanges", reservations)
    updates = _count(recorded, "nativeRunningUpdates", 3 * exchanges)
    if recorded["budgetSamples"] != reservations or reservations != exchanges or exchanges > updates \
            or recorded["macroSelections"] != recorded["deliveredTransitions"]:
        raise ValueError("completed phase counters do not reconcile")
    native = report["trainingNative"]
    if native["allChildrenFinalized"] is not True \
            or native["childrenStarted"] != native["childrenFinalized"]:
        raise ValueError("training native finalization was incomplete")


def _verify_collection(report: dict, scope: dict) -> None:
    """Cross-check maintained-buffer, budget and optimizer boundaries."""
    collection = report["collection"]
    if collection["complete"] is not True or collection["failure"] is not None \
            or collection["policySeed"] != scope["policySeed"]:
        raise ValueError("collection did not finish in an accepted state")
    limits = scope["limits"]
    recipe = scope["policy"]["rollout"]
    counts = collection["counters"]
    selections = _count(counts, "macroSelections", limits["deliveredTransitions"])
    delivered = _count(counts, "transitionsDelivered", selections)
    buffered = _count(counts, "bufferAdditions", delivered)
    rollouts = _count(counts, "rolloutsCompleted", limits["rollouts"])
    optimized = _count(counts, "rolloutsOptimized", rollouts)
    attempts = _count(counts, "optimizerStepsAttempted", limits["optimizerSteps"])
    steps = _count(counts, "optimizerStepsCompleted", attempts)
    steps_per_rollout = recipe["nSteps"] // recipe["batchSize"] * recipe["nEpochs"]
    if selections != delivered or delivered != buffered or buffered != recipe["nSteps"] * rollouts \
            or attempts != steps or steps != optimized * steps_per_rollout \
            or counts["optimizerCallsStarted"] != optimized \
            or counts["optimizerCallsCompleted"] != optimized:
        raise ValueError("collection counters do not match completed work")
    native = report["trainingNative"]
    if counts["reservationAttempts"] != native["reservations"] \
            or counts["successfulPrimitiveExchanges"] != native["primitiveExchanges"] \
            or counts["actualNativeUpdates"] != native["nativeRunningUpdates"]:
        raise ValueError("collection primitive counters do not match the shared budget")
    exposure = collection["positiveExposure"]
    terminals = collection["successfulTerminals"]
    east, south = (_count(exposure, name, delivered) for name in PRELUDES)
    if tuple(sum(terminal["preludeId"] == name for terminal in terminals)
             for name in PRELUDES) != (east, south) or len(terminals) != east + south:
        raise ValueError("positive exposure does not match delivered terminal evidence")
    previous_episode = -1
    for terminal in terminals:
        episode = _count(terminal, "runEpisodeId", delivered - 1)
        digest = terminal["terminalObservationSha256"]
        if episode <= previous_episode or terminal["preludeId"] != PRELUDES[episode % 2] \
                or not isinstance(digest, str) or re.fullmatch(r"[a-f0-9]{64}", digest) is None:
            raise ValueError("positive exposure has invalid episode identity or observation evidence")
        previous_episode = episode
    if collection["status"] == "orderlyExposureStop" and rollouts == 2 \
            and optimized == 1 and not (east and south):
        return
    if collection["status"] == "plannedCollection" and rollouts == limits["rollouts"] \
            and optimized == rollouts and east and south:
        return
    raise ValueError("collection deviated from the frozen exposure or optimizer schedule")


def verify_worker_report(report: dict, frozen_sha256: str, scope: dict) -> str:
    if report["manifestSha256"] != frozen_sha256 or report["schemaVersion"] != 1 \
            or report["complete"] is not True or report["failures"]:
        raise ValueError("worker did not produce complete evidence for the frozen inputs")
    _verify_experience(report, scope)
    derived = outcome(report["baseline"], report["post"])
    if derived == "incomplete" or derived != report["status"] \
            or report["checkpointStaged"] is not (derived == "positive"):
        raise ValueError("worker outcome or checkpoint state diverged from the evaluations")
    if derived in {"baselineSaturated", "baselineCensored"}:
        if report["collection"] is not None or report["post"] is not None \
                or report["trainingNative"]["childrenStarted"] != 0:
            raise ValueError("collection followed a stopping baseline")
    else:
        _verify_collection(report, scope)
    return derived
