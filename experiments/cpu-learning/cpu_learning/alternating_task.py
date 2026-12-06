"""Thin deterministic scheduler for the two trusted owned-bomb task prefixes."""
from __future__ import annotations

from collections.abc import Callable, Mapping
import math
from numbers import Integral, Real
from typing import Any, Never

import gymnasium as gym
import numpy as np

from .environment import ProtocolError
from .owned_bomb_skill_env import OBJECTIVE_ID, PRELUDE_UPDATES
from .program_environment import ACTION_SPACE_ID
from .program_transition import HISTORY_ID, HISTORY_SIZE


SCHEDULE_ID = "owned-bomb-alternating-v1"
PRELUDE_SCHEDULE = ("east-bomb", "south-bomb")
class AlternatingOwnedBombTaskEnv(gym.Env[np.ndarray, int]):
    """Own exactly one trusted task child and alternate its prefix on real resets."""

    metadata = {"render_modes": []}

    def __init__(self, factory: Callable[[str], gym.Env]) -> None:
        super().__init__()
        if not callable(factory):
            raise ValueError("owned-bomb child factory must be callable")
        self._factory = factory
        self.observation_space = gym.spaces.Box(
            -1.0, 1.0, (HISTORY_SIZE,), dtype=np.float32
        )
        self.action_space = gym.spaces.Discrete(25)
        self._child: gym.Env | None = None
        self._active = False
        self._closed = False
        self._poisoned = False
        self._next_schedule_index = 0
        self._run_episode_id = -1
        self._prelude_id: str | None = None
        self._generation: int | None = None
        self._native_updates = 0
        self._native_tick = 0
        self._policy_elapsed = 0

    def reset(self, *, seed=None, options=None):
        if options:
            raise ValueError("reset options are not part of the alternating task")
        self._ensure_open()
        super().reset(seed=seed)
        self._active = False
        self._close_previous_for_reset()
        prelude_id = PRELUDE_SCHEDULE[
            self._next_schedule_index % len(PRELUDE_SCHEDULE)
        ]
        try:
            child = self._factory(prelude_id)
        except Exception as error:
            self._poisoned = True
            raise error
        self._child = child
        try:
            self._validate_child_spaces(child)
            observation, info = child.reset(seed=seed)
            copied = self._copy_observation(observation)
            validated = self._validate_reset_info(info, prelude_id)
        except Exception as error:
            self._fail_closed(error)

        self._prelude_id = prelude_id
        self._generation = validated["generation"]
        self._native_updates = validated["nativeRunningUpdates"]
        self._native_tick = validated["nativePhysicalTick"]
        self._policy_elapsed = validated["policyElapsedUpdates"]
        self._run_episode_id += 1
        self._next_schedule_index += 1
        self._active = True
        return copied, self._decorate(validated)

    def step(self, action):
        if isinstance(action, bool) or not isinstance(action, Integral) \
                or not 0 <= action < self.action_space.n:
            raise ValueError("program action must be an integer in 0..24")
        self._ensure_open()
        if not self._active or self._child is None:
            raise RuntimeError("reset is required before step")
        try:
            result = self._child.step(int(action))
            if not isinstance(result, tuple) or len(result) != 5:
                raise ProtocolError("owned-bomb child returned a malformed transition")
            observation, reward, terminated, truncated, info = result
            copied = self._copy_observation(observation)
            validated = self._validate_step_info(info, terminated, truncated)
            if isinstance(reward, bool) or not isinstance(reward, Real) \
                    or not math.isfinite(reward):
                raise ProtocolError("owned-bomb child returned an invalid reward")
        except Exception as error:
            self._fail_closed(error)

        self._native_updates = validated["nativeRunningUpdates"]
        self._native_tick = validated["nativePhysicalTick"]
        self._policy_elapsed = validated["policyElapsedUpdates"]
        if terminated or truncated:
            self._active = False
        return copied, reward, terminated, truncated, self._decorate(validated)

    def close(self) -> None:
        if self._closed:
            return
        self._closed = True
        self._active = False
        child, self._child = self._child, None
        if child is not None:
            try:
                child.close()
            except Exception:
                self._poisoned = True
                raise

    def _ensure_open(self) -> None:
        if self._closed:
            raise RuntimeError("alternating task environment is closed")
        if self._poisoned:
            raise RuntimeError("alternating task environment is poisoned")

    def _close_previous_for_reset(self) -> None:
        child, self._child = self._child, None
        if child is None:
            return
        try:
            child.close()
        except Exception:
            self._poisoned = True
            raise

    def _fail_closed(self, error: Exception) -> Never:
        self._active = False
        self._poisoned = True
        child, self._child = self._child, None
        if child is not None:
            try:
                child.close()
            except Exception as cleanup_error:
                raise ExceptionGroup(
                    "alternating task failed and child cleanup also failed",
                    (error, cleanup_error),
                )
        raise error

    def _validate_child_spaces(self, child: Any) -> None:
        observation_space = getattr(child, "observation_space", None)
        action_space = getattr(child, "action_space", None)
        if not isinstance(observation_space, gym.spaces.Box) \
                or observation_space.shape != (HISTORY_SIZE,) \
                or observation_space.dtype != np.dtype(np.float32) \
                or not np.all(observation_space.low == -1) \
                or not np.all(observation_space.high == 1) \
                or not isinstance(action_space, gym.spaces.Discrete) \
                or action_space.n != 25 or action_space.start != 0:
            raise ProtocolError("owned-bomb child ABI does not match history3177/action25")

    @staticmethod
    def _copy_observation(observation) -> np.ndarray:
        values = np.asarray(observation)
        if values.shape != (HISTORY_SIZE,) or values.dtype != np.float32 \
                or not np.isfinite(values).all() or (values < -1).any() \
                or (values > 1).any():
            raise ProtocolError("owned-bomb child observation violates the float32 ABI")
        return values.copy()

    def _validate_reset_info(self, info: Any, prelude_id: str) -> dict:
        value = self._validate_identity(info, prelude_id)
        if value.get("nativeRunningUpdates") != PRELUDE_UPDATES \
                or value.get("policyElapsedUpdates") != 0:
            raise ProtocolError("owned-bomb child reset clocks are invalid")
        self._validate_clock_types(value)
        self._validate_ending_flags(value)
        if value["taskTerminated"] or value["nativeTerminated"] \
                or value["nativeTruncated"]:
            raise ProtocolError("owned-bomb child reset must be nonending")
        return value

    def _validate_step_info(self, info: Any, terminated: Any, truncated: Any) -> dict:
        if type(terminated) is not bool or type(truncated) is not bool \
                or terminated and truncated:
            raise ProtocolError("owned-bomb child returned invalid task flags")
        value = self._validate_identity(info, self._prelude_id)
        self._validate_ending_flags(value)
        if value.get("generation") != self._generation \
                or value.get("taskTerminated") != terminated \
                or value.get("nativeTruncated") != truncated:
            raise ProtocolError("owned-bomb child transition identity or flags changed")
        self._validate_clock_types(value)
        native_delta = value["nativeRunningUpdates"] - self._native_updates
        policy_delta = value["policyElapsedUpdates"] - self._policy_elapsed
        tick_delta = value["nativePhysicalTick"] - self._native_tick
        if not 1 <= native_delta <= 12 or policy_delta != native_delta \
                or tick_delta != native_delta:
            raise ProtocolError("owned-bomb child transition clocks diverged")
        if not value["nativeTerminated"] and native_delta != 12:
            raise ProtocolError("non-native-ending task transitions must complete twelve updates")
        return value

    @staticmethod
    def _validate_identity(info: Any, prelude_id: str | None) -> dict:
        if not isinstance(info, Mapping):
            raise ProtocolError("owned-bomb child metadata is missing")
        value = dict(info)
        expected = {
            "objectiveId": OBJECTIVE_ID, "preludeId": prelude_id,
            "actionSpaceId": ACTION_SPACE_ID, "historyId": HISTORY_ID,
        }
        if any(value.get(key) != expected_value for key, expected_value in expected.items()) \
                or type(value.get("generation")) is not int \
                or value["generation"] < 0:
            raise ProtocolError("owned-bomb child identity changed")
        return value

    @staticmethod
    def _validate_clock_types(info: dict) -> None:
        for key in ("nativeRunningUpdates", "nativePhysicalTick", "policyElapsedUpdates"):
            if type(info.get(key)) is not int or info[key] < 0:
                raise ProtocolError("owned-bomb child clocks must be nonnegative integers")

    @staticmethod
    def _validate_ending_flags(info: dict) -> None:
        keys = ("taskTerminated", "nativeTerminated", "nativeTruncated")
        if any(type(info.get(key)) is not bool for key in keys) \
                or info["nativeTerminated"] and not info["taskTerminated"]:
            raise ProtocolError("owned-bomb child ending metadata is invalid")

    def _decorate(self, info: dict) -> dict:
        return {
            **info,
            "runEpisodeId": self._run_episode_id,
            "scheduleId": SCHEDULE_ID,
        }
