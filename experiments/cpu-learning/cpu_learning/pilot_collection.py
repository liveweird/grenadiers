"""Bounded maintained-SB3 collection and optimizer accounting for the inactive pilot."""
from __future__ import annotations

import hashlib
from collections.abc import Callable, Mapping
from pathlib import Path
from typing import Any

import numpy as np
from stable_baselines3.common.callbacks import BaseCallback
from stable_baselines3.common.vec_env import VecEnv, VecEnvWrapper

from .budget import PilotBudget
from .owned_bomb_skill_env import OBJECTIVE_ID
from .program_policy import build_program_policy, save_program_policy
from .program_training import HISTORY_SIZE


POLICY_SEED = 1001
ROLLOUT_STEPS = 64
ROLLOUT_LIMIT = 8
TRANSITION_LIMIT = 512
OPTIMIZER_STEP_LIMIT = 128
EXPECTED_OPTIMIZER_STEPS_PER_ROLLOUT = 16
PRELUDES = ("east-bomb", "south-bomb")


class OrderlyExposureStop(RuntimeError):
    """Both mirrors did not provide positive exposure after two full rollouts."""


def _observation_digest(value: Any) -> str | None:
    array = np.asarray(value)
    if array.shape != (HISTORY_SIZE,) or array.dtype != np.float32 \
            or not np.isfinite(array).all() or (array < -1).any() or (array > 1).any():
        return None
    return hashlib.sha256(array.tobytes()).hexdigest()


class _AccountingVecEnv(VecEnvWrapper):
    def __init__(self, env: VecEnv, budget: PilotBudget) -> None:
        if env.num_envs != 1 or env.observation_space.shape != (HISTORY_SIZE,) \
                or getattr(env.action_space, "n", None) != 25:
            raise ValueError("pilot collection requires one Program12 vector environment")
        super().__init__(env)
        self.budget = budget
        self.macro_selections = 0
        self.transitions_delivered = 0
        self.exposures = {prelude: 0 for prelude in PRELUDES}
        self.terminals: list[dict[str, Any]] = []
        self._terminal_ids: set[int] = set()
        self._last_terminal_id = -1

    def reset(self):
        observation = self.venv.reset()
        self._record_reset_infos()
        return observation

    def step_wait(self):
        if self.macro_selections >= TRANSITION_LIMIT:
            raise RuntimeError("pilot macro-selection limit exhausted")
        self.macro_selections += 1
        result = self.venv.step_wait()
        observations, rewards, dones, infos = result
        self._record_trace(infos[0])
        if bool(dones[0]):
            self._record_terminal(infos[0])
            self._record_reset_infos()
        self.transitions_delivered += 1
        return observations, rewards, dones, infos

    def _record_reset_infos(self) -> None:
        reset_infos = getattr(self.venv, "reset_infos", None)
        if not isinstance(reset_infos, list) or len(reset_infos) != 1:
            raise RuntimeError("pilot vector reset metadata is unavailable")
        self._record_trace(reset_infos[0])

    def _record_trace(self, info: Any) -> None:
        if not isinstance(info, Mapping) or not isinstance(info.get("publicTrace"), list):
            raise RuntimeError("pilot transition is missing its primitive trace")
        for item in info["publicTrace"]:
            elapsed = item.get("elapsedUpdates") if isinstance(item, Mapping) else None
            if type(elapsed) is not int or not 1 <= elapsed <= 3:
                raise RuntimeError("pilot primitive trace has invalid update accounting")

    def _record_terminal(self, info: Mapping[str, Any]) -> None:
        prelude = info.get("preludeId")
        success = info.get("objectiveId") == OBJECTIVE_ID \
            and prelude in PRELUDES \
            and info.get("taskTerminated") is True \
            and info.get("taskSucceeded") is True \
            and info.get("taskOutcome") == "success" \
            and info.get("rawTaskReward") == 1.0 \
            and info.get("nativeTerminated") is False \
            and info.get("nativeTruncated") is False
        run_id = info.get("runEpisodeId")
        digest = _observation_digest(info.get("terminal_observation"))
        if type(run_id) is not int or run_id < 0 or run_id in self._terminal_ids \
                or run_id != self._last_terminal_id + 1 or digest is None:
            raise RuntimeError("pilot terminal identity or observation is invalid")
        self._terminal_ids.add(run_id)
        self._last_terminal_id = run_id
        if not success:
            return
        self.exposures[prelude] += 1
        self.terminals.append({
            "preludeId": prelude,
            "runEpisodeId": run_id,
            "terminalObservationSha256": digest,
        })


class _CollectionCallback(BaseCallback):
    def __init__(self, owner: "PilotCollection") -> None:
        super().__init__()
        self.owner = owner

    def _on_step(self) -> bool:
        return True

    def _on_rollout_end(self) -> None:
        self.owner._rollout_ended += 1
        if self.owner._rollout_ended == 2 \
                and any(self.owner.env.exposures[prelude] == 0 for prelude in PRELUDES):
            raise OrderlyExposureStop("missing positive east/south exposure after rollout two")


class PilotCollection:
    """Collect at most eight rollouts and account every permitted optimizer step."""

    def __init__(
        self, vec_env: VecEnv, budget: PilotBudget, native_accounting: Callable[[], dict], *, model=None,
        train_call: Callable[[], Any] | None = None,
        on_progress: Callable[[dict[str, Any]], None] | None = None,
    ) -> None:
        if not isinstance(budget, PilotBudget) or budget.max_samples != 8192:
            raise ValueError("pilot collection requires the shared 8192-reservation budget")
        if not callable(native_accounting):
            raise ValueError("pilot collection requires native factory accounting")
        self.env = _AccountingVecEnv(vec_env, budget)
        self.budget = budget
        self.native_accounting = native_accounting
        self._native_counters()
        self.model = build_program_policy(self.env, seed=POLICY_SEED) if model is None else model
        self.train_call = self.model.train if train_call is None else train_call
        if on_progress is not None and not callable(on_progress):
            raise ValueError("pilot progress callback must be callable")
        self.on_progress = on_progress
        self._callback = _CollectionCallback(self)
        self._setup = False
        self._closed = False
        self._rollout_ended = 0
        self._rollouts_optimized = 0
        self._buffer_additions = 0
        self._optimizer_calls_started = 0
        self._optimizer_calls_completed = 0
        self._optimizer_steps_attempted = 0
        self._optimizer_steps_completed = 0
        self._orderly_reason: str | None = None
        self._failure: str | None = None
        self._active_optimizer_hooks = False

    def predict(self, observation) -> int:
        action, _ = self.model.predict(observation, deterministic=True)
        return int(np.asarray(action).item())

    def run(self) -> dict[str, Any]:
        if self._closed or self._failure or self._orderly_reason or self._rollout_ended:
            raise RuntimeError("pilot collection is single-use")
        try:
            self._ensure_setup()
            while self._rollout_ended < ROLLOUT_LIMIT:
                self._collect_rollout()
                self._emit_progress()
                self._optimize_rollout()
        except OrderlyExposureStop as error:
            self._orderly_reason = str(error)
            self._emit_progress()
        except Exception as error:
            self._failure = repr(error)
            self._emit_progress()
        return self.report()

    def collect_rollout(self) -> dict[str, Any]:
        if self._closed or self._failure or self._orderly_reason \
                or self._rollout_ended >= ROLLOUT_LIMIT:
            raise RuntimeError("pilot collection cannot collect another rollout")
        try:
            self._ensure_setup()
            self._collect_rollout()
            self._emit_progress()
        except OrderlyExposureStop as error:
            self._orderly_reason = str(error)
            self._emit_progress()
        except Exception as error:
            self._failure = repr(error)
            self._emit_progress()
        return self.report()

    def optimize_rollout(self) -> dict[str, Any]:
        if self._closed or self._failure or self._orderly_reason \
                or self._rollout_ended != self._rollouts_optimized + 1:
            raise RuntimeError("pilot has no completed rollout ready to optimize")
        try:
            self._optimize_rollout()
        except Exception as error:
            self._failure = repr(error)
            self._emit_progress()
        return self.report()

    def _ensure_setup(self) -> None:
        if self._setup:
            return
        _, callback = self.model._setup_learn(
            total_timesteps=TRANSITION_LIMIT, callback=self._callback,
            reset_num_timesteps=True, tb_log_name="bounded-program12-pilot",
            progress_bar=False,
        )
        if callback is not self._callback:
            raise RuntimeError("maintained collector replaced the pilot callback")
        self._setup = True

    def _collect_rollout(self) -> None:
        before = self._buffer_additions
        try:
            completed = self.model.collect_rollouts(
                self.env, self._callback, self.model.rollout_buffer, ROLLOUT_STEPS
            )
            if completed is not True:
                raise RuntimeError("maintained collector returned a partial rollout")
        finally:
            buffer = self.model.rollout_buffer
            additions = buffer.buffer_size if buffer.full else buffer.pos
            self._buffer_additions = before + additions

    def _optimize_rollout(self) -> None:
        optimizer = self.model.policy.optimizer
        start_attempted = self._optimizer_steps_attempted
        start_completed = self._optimizer_steps_completed

        def before_step(_optimizer, _args, _kwargs):
            if self._optimizer_steps_attempted >= OPTIMIZER_STEP_LIMIT:
                raise RuntimeError("pilot optimizer-step limit exhausted")
            if self._optimizer_steps_attempted - start_attempted \
                    >= EXPECTED_OPTIMIZER_STEPS_PER_ROLLOUT:
                raise RuntimeError("pilot per-rollout optimizer-step limit exhausted")
            if not self.budget.time_available():
                raise RuntimeError("pilot optimizer deadline exhausted")
            self._optimizer_steps_attempted += 1
            self._emit_progress()

        def after_step(_optimizer, _args, _kwargs):
            self._optimizer_steps_completed += 1
            self._emit_progress()

        self._optimizer_calls_started += 1
        before_handle = optimizer.register_step_pre_hook(before_step)
        try:
            after_handle = optimizer.register_step_post_hook(after_step)
        except BaseException:
            before_handle.remove()
            raise
        self._active_optimizer_hooks = True
        try:
            self.train_call()
        finally:
            before_handle.remove()
            after_handle.remove()
            self._active_optimizer_hooks = False
        attempted = self._optimizer_steps_attempted - start_attempted
        completed = self._optimizer_steps_completed - start_completed
        if attempted != EXPECTED_OPTIMIZER_STEPS_PER_ROLLOUT or completed != attempted:
            raise RuntimeError("optimizer step accounting diverged from the frozen recipe")
        self._optimizer_calls_completed += 1
        self._rollouts_optimized += 1

    def _emit_progress(self) -> None:
        if self.on_progress is not None:
            callback = self.on_progress
            try:
                callback(self.report())
            except Exception as error:
                self.on_progress = None
                raise RuntimeError("pilot progress persistence failed") from error

    def report(self) -> dict[str, Any]:
        native = self._native_counters()
        planned_complete = self._rollout_ended == ROLLOUT_LIMIT \
            and self._rollouts_optimized == ROLLOUT_LIMIT \
            and self._optimizer_steps_completed == OPTIMIZER_STEP_LIMIT \
            and self._failure is None and self._orderly_reason is None
        orderly_complete = self._orderly_reason is not None \
            and self._rollout_ended == 2 \
            and self._rollouts_optimized == 1 \
            and self._buffer_additions == 2 * ROLLOUT_STEPS \
            and self._optimizer_steps_attempted == EXPECTED_OPTIMIZER_STEPS_PER_ROLLOUT \
            and self._optimizer_steps_completed == EXPECTED_OPTIMIZER_STEPS_PER_ROLLOUT \
            and self._failure is None
        return {
            "complete": planned_complete or orderly_complete,
            "status": "plannedCollection" if planned_complete else
                      "orderlyExposureStop" if orderly_complete else "incomplete",
            "orderlyStopReason": self._orderly_reason,
            "failure": self._failure,
            "policySeed": POLICY_SEED,
            "limits": {
                "rolloutSteps": ROLLOUT_STEPS, "rollouts": ROLLOUT_LIMIT,
                "deliveredTransitions": TRANSITION_LIMIT,
                "optimizerSteps": OPTIMIZER_STEP_LIMIT,
                "primitiveReservations": self.budget.max_samples,
            },
            "counters": {
                "rolloutsCompleted": self._rollout_ended,
                "rolloutsOptimized": self._rollouts_optimized,
                "macroSelections": self.env.macro_selections,
                "transitionsDelivered": self.env.transitions_delivered,
                "bufferAdditions": self._buffer_additions,
                "reservationAttempts": native["reservations"],
                "successfulPrimitiveExchanges": native["primitiveExchanges"],
                "actualNativeUpdates": native["nativeRunningUpdates"],
                "optimizerCallsStarted": self._optimizer_calls_started,
                "optimizerCallsCompleted": self._optimizer_calls_completed,
                "optimizerStepsAttempted": self._optimizer_steps_attempted,
                "optimizerStepsCompleted": self._optimizer_steps_completed,
            },
            "positiveExposure": dict(self.env.exposures),
            "successfulTerminals": list(self.env.terminals),
        }

    def _native_counters(self) -> dict[str, int]:
        value = self.native_accounting()
        keys = ("reservations", "primitiveExchanges", "nativeRunningUpdates")
        if not isinstance(value, dict) or any(
            type(value.get(key)) is not int or value[key] < 0 for key in keys
        ):
            raise RuntimeError("native factory accounting is malformed")
        return {key: value[key] for key in keys}

    def write_checkpoint(self, path: Path | str) -> Path:
        if not self._closed or self._active_optimizer_hooks:
            raise RuntimeError("close the pilot environment before serializing its candidate")
        if self.report()["complete"] is not True:
            raise RuntimeError("incomplete pilot collection cannot write a checkpoint")
        return save_program_policy(self.model, path)

    def close(self) -> None:
        if self._closed:
            return
        self._closed = True
        self.env.close()


__all__ = ["PilotCollection"]
