"""Direct deterministic development evaluation for the inactive Program12 pilot."""
from __future__ import annotations

from collections.abc import Callable
from typing import Any

import numpy as np

from .control import BudgetStop


PRELUDES = ("east-bomb", "south-bomb")
NATIVE_UPDATE_LIMIT = 360
HISTORY_SIZE = 3177


def _finalization(engine: Any) -> dict[str, Any]:
    process = getattr(engine, "process", None)
    return {
        "closed": getattr(engine, "closed", False),
        "broken": getattr(engine, "broken", True),
        "returncode": getattr(process, "returncode", None),
    }


def _clean(engine: Any) -> bool:
    return _finalization(engine) == {
        "closed": True, "broken": False, "returncode": 0,
    }


def _observation(value: Any) -> np.ndarray:
    observation = np.asarray(value)
    if observation.shape != (HISTORY_SIZE,) or observation.dtype != np.float32 \
            or not np.isfinite(observation).all() \
            or (observation < -1).any() or (observation > 1).any():
        raise ValueError("evaluation requires a finite fair 3177-value float32 history")
    return np.array(observation, copy=True)


def _counter_delta(after: dict, before: dict, key: str) -> int:
    value = after.get(key)
    previous = before.get(key)
    if type(value) is not int or type(previous) is not int or value < previous:
        raise RuntimeError(f"factory {key} accounting regressed")
    return value - previous


def _run_case(factory: Any, prelude_id: str, predict: Callable[[np.ndarray], int]) -> tuple[dict, bool]:
    before = factory.accounting()
    child = factory(prelude_id)
    skill = child.env
    budgeted = skill.program_env.inner_env
    evidence = budgeted.env
    engine = child._engine
    trace: list[dict] = []
    policy_steps: list[dict] = []
    macro_selections = delivered = 0
    last_info: dict[str, Any] = {}
    reward = 0.0
    status = "completed"
    censor_reason = None
    error: BaseException | None = None
    fatal = False
    try:
        observation, reset_info = skill.reset()
        observation = _observation(observation)
        last_info = dict(reset_info)
        trace.extend(dict(item) for item in reset_info.get("publicTrace", ()))
        if reset_info.get("preludeId") != prelude_id \
                or reset_info.get("nativeRunningUpdates") != 72 \
                or reset_info.get("policyElapsedUpdates") != 0:
            raise RuntimeError("development evaluation reset identity diverged")
        while not (last_info.get("taskTerminated") or last_info.get("nativeTruncated")):
            updates = last_info.get("nativeRunningUpdates")
            if type(updates) is not int:
                raise RuntimeError("evaluation transition omitted native updates")
            if updates + 12 > NATIVE_UPDATE_LIMIT:
                status, censor_reason = "censored", "caseUpdateLimit"
                break
            action = predict(np.array(observation, copy=True))
            if type(action) is not int or not 0 <= action < 25:
                raise ValueError("deterministic evaluator returned an invalid Program12 action")
            macro_selections += 1
            observation, reward, terminated, truncated, info = skill.step(action)
            delivered += 1
            observation = _observation(observation)
            last_info = dict(info)
            trace.extend(dict(item) for item in info.get("publicTrace", ()))
            if type(info.get("taskTerminated")) is not bool \
                    or type(info.get("nativeTruncated")) is not bool \
                    or terminated != info["taskTerminated"] \
                    or truncated != info["nativeTruncated"]:
                raise RuntimeError("evaluation ending flags diverged")
            policy_steps.append({
                "action": action,
                "reward": float(reward),
                "returnedTerminated": terminated,
                "returnedTruncated": truncated,
                "nativeRunningUpdates": info.get("nativeRunningUpdates"),
                "policyElapsedUpdates": info.get("policyElapsedUpdates"),
                "taskSucceeded": info.get("taskSucceeded"),
                "taskOutcome": info.get("taskOutcome"),
                "nativeOutcome": info.get("nativeOutcome"),
            })
    except BudgetStop as caught:
        status, censor_reason = "censored", "sharedBudget"
        error, fatal = caught, True
    except Exception as caught:
        status = "failed"
        error, fatal = caught, True
        diagnostics = skill.failure_diagnostics()
        current_trace = diagnostics.get("publicTrace")
        if isinstance(current_trace, list):
            trace.extend(dict(item) for item in current_trace)
    try:
        child.close()
    except Exception as caught:
        status = "failed"
        fatal = True
        error = caught if error is None else ExceptionGroup(
            "evaluation and finalization failed", (error, caught),
        )

    after = factory.accounting()
    summary = evidence.summary()
    finalization = _finalization(engine)
    clean = _clean(engine)
    if not clean:
        status = "failed"
        fatal = True
        if error is None:
            error = RuntimeError("development native engine did not finalize cleanly")
    native_updates = last_info.get("nativeRunningUpdates")
    traced_updates = [
        item.get("runningUpdates") for item in trace
        if isinstance(item, dict) and type(item.get("runningUpdates")) is int
    ]
    if traced_updates and (type(native_updates) is not int or traced_updates[-1] > native_updates):
        native_updates = traced_updates[-1]
    if status == "censored":
        native_outcome = None
    else:
        native_outcome = last_info.get("nativeOutcome")
    run = {
        "preludeId": prelude_id,
        "status": status,
        "censored": status == "censored",
        "censorReason": censor_reason,
        "taskTerminated": last_info.get("taskTerminated", False),
        "taskSucceeded": last_info.get("taskSucceeded", False),
        "taskOutcome": last_info.get("taskOutcome"),
        "rawTaskReward": last_info.get("rawTaskReward", 0.0),
        "nativeTerminated": last_info.get("nativeTerminated", False),
        "nativeTruncated": last_info.get("nativeTruncated", False),
        "nativeOutcome": native_outcome,
        "reward": float(reward),
        "nativeRunningUpdates": native_updates,
        "policyElapsedUpdates": last_info.get("policyElapsedUpdates"),
        "macroSelections": macro_selections,
        "deliveredTransitions": delivered,
        "reservations": _counter_delta(after, before, "reservations"),
        "primitiveExchanges": _counter_delta(after, before, "primitiveExchanges"),
        "engineEvidence": summary,
        "policySteps": policy_steps,
        "publicTrace": trace,
        "nativeFinalized": clean,
        "nativeFinalization": finalization,
        "error": None if error is None else repr(error),
    }
    if type(native_updates) is int and native_updates > NATIVE_UPDATE_LIMIT:
        run["error"] = "development evaluation exceeded its native update limit"
        fatal = True
    return run, fatal


def evaluate_preludes(factory: Any, predict: Callable[[np.ndarray], int]) -> dict[str, Any]:
    """Evaluate east then south directly, without vector autoreset or optimizer work."""
    if not callable(predict) or not callable(getattr(factory, "accounting", None)):
        raise ValueError("evaluation requires a predictor and accounting factory")
    before = factory.accounting()
    runs: list[dict] = []
    failures: list[dict[str, str]] = []
    for prelude_id in PRELUDES:
        try:
            run, fatal = _run_case(factory, prelude_id, predict)
        except Exception as error:
            failures.append({"preludeId": prelude_id, "error": repr(error)})
            break
        runs.append(run)
        if run["error"] is not None:
            failures.append({"preludeId": prelude_id, "error": run["error"]})
        if fatal:
            break
    after = factory.accounting()
    accounting = {
        key: _counter_delta(after, before, key)
        for key in (
            "reservations", "primitiveExchanges", "nativeRunningUpdates",
            "childrenStarted", "childrenFinalized",
        )
    }
    accounting.update({
        "macroSelections": sum(run["macroSelections"] for run in runs),
        "deliveredTransitions": sum(run["deliveredTransitions"] for run in runs),
        "allChildrenFinalized": after.get("allChildrenFinalized") is True,
    })
    finalized = accounting["allChildrenFinalized"] \
        and accounting["childrenStarted"] == accounting["childrenFinalized"]
    complete = len(runs) == 2 and not failures and finalized
    return {
        "complete": complete,
        "saturated": complete and all(run["taskSucceeded"] for run in runs),
        "runs": runs,
        "failures": failures,
        "accounting": accounting,
    }
