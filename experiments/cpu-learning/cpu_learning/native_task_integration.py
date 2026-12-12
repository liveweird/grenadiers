"""No-model native factory/scheduler integration precheck."""
from __future__ import annotations

from pathlib import Path
from typing import Any

import gymnasium as gym
import numpy as np
from stable_baselines3.common.vec_env import DummyVecEnv

from .alternating_task import AlternatingOwnedBombTaskEnv
from .budget import PilotBudget
from .native_task_factory import NativeOwnedBombTaskFactory
from .owned_bomb_clearance import ClearanceController
from .native_task_integration_report import (
    POSITIVE_REWARD, PREFIX_UPDATE_CAP, PRELUDE_ORDER, RESERVATION_CAP, TASK_UPDATE_CAP,
    WATCHDOG_SECONDS, _engine_is_clean, _reward_matches, run_report, validate_completed_report,
)


class _RecordingFactory:
    """Retain finalized child evidence hidden by vector autoreset."""

    def __init__(self, factory: NativeOwnedBombTaskFactory, budget: PilotBudget) -> None:
        self.factory = factory
        self.budget = budget
        self.records: list[dict[str, Any]] = []

    def __call__(self, prelude_id: str):
        prior_clean = not self.records or _engine_is_clean(self.records[-1]["engine"])
        if not prior_clean:
            raise RuntimeError("previous native engine was not clean before creation")
        child = self.factory(prelude_id)
        try:
            skill = child.env
            budgeted = skill.program_env.inner_env
            evidence = budgeted.env
            engine = child._engine
            if budgeted.budget is not self.budget:
                raise RuntimeError("native child did not retain the shared pilot budget")
        except Exception:
            child.close()
            raise
        self.records.append({
            "child": child,
            "skill": skill,
            "budgeted": budgeted,
            "evidence": evidence,
            "engine": engine,
            "preludeId": prelude_id,
            "priorFinalizedBeforeCreate": prior_clean,
        })
        return child


class _PositiveControlBoundary(gym.Wrapper):
    """Reject a bad terminal result before vector autoreset can launch a child."""

    def __init__(self, env: AlternatingOwnedBombTaskEnv) -> None:
        super().__init__(env)
        self.controller: ClearanceController | None = None
        self.expected_prelude: str | None = None
        self.last_transition: tuple[np.ndarray, float, dict] | None = None

    def set_control(self, prelude_id: str, controller: ClearanceController) -> None:
        self.expected_prelude = prelude_id
        self.controller = controller

    def step(self, action):
        observation, reward, terminated, truncated, info = self.env.step(action)
        copied = np.array(observation, copy=True)
        copied_info = dict(info)
        self.last_transition = (copied, float(reward), copied_info)
        if terminated or truncated:
            if self.controller is None or info.get("preludeId") != self.expected_prelude \
                    or not info.get("taskSucceeded") \
                    or not info.get("taskTerminated") \
                    or info.get("taskOutcome") != "success" \
                    or info.get("rawTaskReward") != 1.0 \
                    or not _reward_matches(reward, POSITIVE_REWARD, 1e-12) \
                    or info.get("nativeTerminated") \
                    or info.get("nativeTruncated") \
                    or not self.controller.clearance_witnessed:
                raise RuntimeError(
                    f"{self.expected_prelude} positive control did not succeed"
                )
        return observation, reward, terminated, truncated, info


def _new_state(index: int, observation: np.ndarray, info: dict) -> dict[str, Any]:
    return {
        "recordIndex": index,
        "resetObservation": np.array(observation, copy=True),
        "resetInfo": dict(info),
        "lastInfo": dict(info),
        "trace": [dict(item) for item in info.get("publicTrace", [])],
        "terminalObservation": None,
        "nextResetObservation": None,
        "boundaryReward": None,
        "vectorReward": None,
        "unusedChargedPrefix": False,
    }


def _append_step(state: dict[str, Any], info: dict) -> None:
    state["lastInfo"] = dict(info)
    trace = info.get("publicTrace", [])
    if not isinstance(trace, list):
        raise RuntimeError("native task step omitted its public replay")
    state["trace"].extend(dict(item) for item in trace)


def run_integration(
    engine_binary: Path, engine_provenance: Path, *,
    parent_deadline_monotonic: float | None = None,
    parent_deadline_wall: float | None = None,
) -> dict:
    """Run the bounded no-model integration once and return complete or partial evidence."""
    budget = PilotBudget(
        seconds=WATCHDOG_SECONDS, max_samples=RESERVATION_CAP,
        parent_deadline_monotonic=parent_deadline_monotonic,
        parent_deadline_wall=parent_deadline_wall,
    )
    recorder: _RecordingFactory | None = None
    vec: DummyVecEnv | None = None
    boundary: _PositiveControlBoundary | None = None
    states: list[dict[str, Any]] = []
    current: dict[str, Any] | None = None
    failures: list[dict[str, str]] = []
    try:
        factory = NativeOwnedBombTaskFactory(engine_binary, engine_provenance, budget)
        recorder = _RecordingFactory(factory, budget)
        boundary = _PositiveControlBoundary(AlternatingOwnedBombTaskEnv(recorder))
        vec = DummyVecEnv([lambda: boundary])
        returned = vec.reset()
        current = _new_state(0, returned[0], vec.reset_infos[0])
        for expected_index, expected_prelude in enumerate(PRELUDE_ORDER[:2]):
            reset_info = current["resetInfo"]
            if current["recordIndex"] != expected_index \
                    or reset_info.get("runEpisodeId") != expected_index \
                    or reset_info.get("preludeId") != expected_prelude \
                    or reset_info.get("generation") != 0 \
                    or reset_info.get("nativeRunningUpdates") != PREFIX_UPDATE_CAP:
                raise RuntimeError("native child reset identity diverged")
            controller = ClearanceController(expected_prelude, positive=True)
            boundary.set_control(expected_prelude, controller)
            decision = controller.reset(
                current["resetObservation"], reset_info["nativeRunningUpdates"]
            )
            while True:
                updates = current["lastInfo"].get("nativeRunningUpdates")
                if type(updates) is not int or updates + 12 > TASK_UPDATE_CAP:
                    raise RuntimeError(
                        f"{expected_prelude} did not complete within 360 native updates"
                    )
                boundary.last_transition = None
                try:
                    returned, rewards, dones, infos = vec.step(
                        np.asarray([decision.action], dtype=np.int64)
                    )
                except Exception:
                    if boundary.last_transition is not None:
                        terminal, terminal_reward, terminal_info = boundary.last_transition
                        _append_step(current, terminal_info)
                        current["terminalObservation"] = terminal
                        current["boundaryReward"] = terminal_reward
                    raise
                info = dict(infos[0])
                _append_step(current, info)
                if dones[0]:
                    terminal = info.get("terminal_observation")
                    if terminal is None:
                        raise RuntimeError("vector terminal observation is missing")
                    current["terminalObservation"] = np.array(terminal, copy=True)
                    current["nextResetObservation"] = np.array(returned[0], copy=True)
                    current["boundaryReward"] = boundary.last_transition[1]
                    current["vectorReward"] = float(rewards[0])
                    states.append(current)
                    next_info = dict(vec.reset_infos[0])
                    current = _new_state(
                        expected_index + 1, returned[0], next_info
                    )
                    if not info.get("taskSucceeded") \
                            or not info.get("taskTerminated") \
                            or info.get("nativeTerminated") \
                            or info.get("nativeTruncated") \
                            or not controller.clearance_witnessed:
                        raise RuntimeError(
                            f"{expected_prelude} positive control did not succeed"
                        )
                    break
                if info.get("nativeRunningUpdates", TASK_UPDATE_CAP + 1) > TASK_UPDATE_CAP:
                    raise RuntimeError(f"{expected_prelude} exceeded 360 native updates")
                decision = controller.advance(
                    returned[0], info["nativeRunningUpdates"], native_ending=False,
                )
        current["unusedChargedPrefix"] = True
        states.append(current)
        current = None
    except Exception as error:
        failures.append({"error": repr(error)})
        if current is not None and not any(
                state["recordIndex"] == current["recordIndex"] for state in states):
            current["unusedChargedPrefix"] = (
                current["lastInfo"].get("nativeRunningUpdates") == PREFIX_UPDATE_CAP
                and current["lastInfo"].get("policyElapsedUpdates") == 0
            )
            states.append(current)
    finally:
        if vec is not None:
            try:
                vec.close()
            except Exception as error:
                failures.append({"error": f"native cleanup failed: {error!r}"})

    state_by_index = {state["recordIndex"]: state for state in states}
    records = [] if recorder is None else recorder.records
    runs = [
        run_report(record, state_by_index.get(index))
        for index, record in enumerate(records)
    ]
    for index in range(len(runs) - 1):
        runs[index]["nextResetMatchesFollowingReset"] = (
            runs[index].get("nextResetObservationSha256")
            == runs[index + 1].get("resetObservationSha256")
            and runs[index].get("nextResetObservationSha256") is not None
        )
    reservations = sum(
        run.get("reservations", 0)
        for run in runs if type(run.get("reservations")) is int
    )
    report = {
        "schemaVersion": 1,
        "complete": False,
        "policyUsed": False,
        "preludeOrder": list(PRELUDE_ORDER),
        "runs": runs,
        "failures": failures,
        "exclusiveNativeOwnership": bool(records) and all(
            record["priorFinalizedBeforeCreate"] for record in records
        ),
        "accounting": {
            "reservations": reservations,
            "budgetSamples": budget.samples,
        },
        "limits": {
            "taskNativeUpdates": TASK_UPDATE_CAP,
            "finalPrefixNativeUpdates": PREFIX_UPDATE_CAP,
            "primitiveReservations": RESERVATION_CAP,
            "watchdogSeconds": WATCHDOG_SECONDS,
        },
        "coverageErrors": [],
    }
    report["coverageErrors"] = validate_completed_report(report)
    report["complete"] = not failures and not report["coverageErrors"]
    return report
