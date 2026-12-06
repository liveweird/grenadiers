"""Inactive aligned-cap Gymnasium interface for Program12-v1 PPO experiments."""
from __future__ import annotations

from collections.abc import Mapping
from numbers import Integral
from typing import Never

import gymnasium as gym
import numpy as np

from .environment import ProtocolError
from .program_environment import ACTION_SPACE_ID, ProgramEnvironment, ProgramStep
from .program_transition import (
    HISTORY_ID,
    HISTORY_SIZE,
    PRIMITIVE_GAMMA,
    aggregate_program_reward,
    combine_macro_history,
    copy_fair_frame,
)


UPDATE_CAP = 10_800


class ProgramTrainingEnv(gym.Env[np.ndarray, int]):
    """Expose only aligned twelve-update program transitions to maintained PPO."""

    metadata = {"render_modes": []}

    def __init__(self, program_env: ProgramEnvironment) -> None:
        super().__init__()
        primitive_wrapper = getattr(program_env, "inner_env", None)
        primitive_env = getattr(primitive_wrapper, "unwrapped", primitive_wrapper)
        update_cap = getattr(primitive_env, "update_cap", None)
        if type(update_cap) is not int or update_cap != UPDATE_CAP:
            raise ValueError("Program12 training requires the actual 10800-update cap")
        self.program_env = program_env
        self.observation_space = gym.spaces.Box(
            -1.0, 1.0, (HISTORY_SIZE,), dtype=np.float32
        )
        self.action_space = gym.spaces.Discrete(25)
        self._previous: np.ndarray | None = None
        self._running_updates = 0
        self._active = False
        self._closed = False

    def reset(self, *, seed=None, options=None):
        super().reset(seed=seed)
        if self._closed:
            raise RuntimeError("program training environment is closed")
        if options:
            raise ValueError("reset options are not part of Program12-v1")
        self._active = False
        try:
            observation, info = self.program_env.reset(seed=seed)
            if not isinstance(info, Mapping) or type(info.get("runningUpdates")) is not int \
                    or info["runningUpdates"] != 0:
                raise ProtocolError("Program12 training reset must start at update zero")
            current = copy_fair_frame(observation)
        except Exception as error:
            self._fail_closed(error)
        self._previous = current.copy()
        self._running_updates = 0
        self._active = True
        return combine_macro_history(None, current, None), {
            "actionSpaceId": ACTION_SPACE_ID,
            "historyId": HISTORY_ID,
        }

    def step(self, action):
        if isinstance(action, bool) or not isinstance(action, Integral) \
                or not 0 <= action < self.action_space.n:
            raise ValueError("program action must be an integer in 0..24")
        if self._closed:
            raise RuntimeError("program training environment is closed")
        if not self._active or self._previous is None:
            raise RuntimeError("reset is required before step")
        program_id = int(action)
        try:
            result = self.program_env.step(program_id)
            self._validate_transition(result)
            current = copy_fair_frame(result.observation)
            reward = aggregate_program_reward(result)
        except Exception as error:
            self._fail_closed(error)

        observation = combine_macro_history(self._previous, current, program_id)
        self._previous = current.copy()
        self._running_updates += result.elapsed_updates
        if result.terminated or result.truncated:
            self._active = False
        return observation, reward, result.terminated, result.truncated, {
            "rawTerminalOutcome": result.reward if result.terminated else 0.0,
            "elapsedUpdates": result.elapsed_updates,
            "programCompleted": result.completed,
            "primitiveCount": len(result.primitives),
            "actionSpaceId": ACTION_SPACE_ID,
            "historyId": HISTORY_ID,
        }

    def close(self) -> None:
        if self._closed:
            return
        self._active = False
        self._closed = True
        self.program_env.close()

    def _validate_transition(self, result: ProgramStep) -> None:
        if not isinstance(result, ProgramStep) or not result.primitives:
            raise ProtocolError("program executor returned no primitive records")
        elapsed = sum(record.elapsed_updates for record in result.primitives)
        if elapsed != result.elapsed_updates or not 1 <= elapsed <= 12:
            raise ProtocolError("program duration does not match primitive records")
        next_updates = self._running_updates + elapsed
        if next_updates > UPDATE_CAP:
            raise ProtocolError("program transition exceeded the aligned update cap")
        full = result.completed and len(result.primitives) == 4 and elapsed == 12
        if result.truncated:
            if result.terminated or not full or next_updates != UPDATE_CAP:
                raise ProtocolError("truncation must be a complete program at the full cap")
        elif result.terminated:
            pass
        elif not full or next_updates >= UPDATE_CAP:
            raise ProtocolError("nonterminal transitions must be complete below the cap")

    def _fail_closed(self, error: Exception) -> Never:
        self._active = False
        self._closed = True
        try:
            self.program_env.close()
        except Exception as cleanup_error:
            raise ExceptionGroup(
                "program training transition failed and cleanup also failed",
                (error, cleanup_error),
            )
        raise error
