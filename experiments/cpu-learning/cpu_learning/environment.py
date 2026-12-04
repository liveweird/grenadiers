"""Gymnasium adapter over fair, normalized recipient observations from Rust."""
from __future__ import annotations

import math
from collections.abc import Mapping, Sequence
from numbers import Integral
from typing import Any, Protocol

import gymnasium as gym
import numpy as np

# Eight 15x13 planes plus 16 actor scalars; see the bridge contract.
FEATURE_SIZE = 8 * 15 * 13 + 16


class ProtocolError(RuntimeError):
    """The engine returned a frame that cannot be used as experience."""


class Engine(Protocol):
    def exchange(self, command: dict[str, Any]) -> dict[str, Any]: ...
    def close(self) -> None: ...


class GrenadiersEnv(gym.Env[np.ndarray, int]):
    metadata = {"render_modes": []}

    def __init__(
        self,
        engine: Engine,
        *,
        arena_seeds: Sequence[int] = (11, 17, 23, 29, 31, 37, 41, 43),
        update_cap: int = 10_800,
    ) -> None:
        super().__init__()
        if not arena_seeds or any(type(seed) is not int or not 0 <= seed <= 255 for seed in arena_seeds):
            raise ValueError("arena seeds must be a nonempty sequence of bytes")
        if type(update_cap) is not int or not 1 <= update_cap <= 10_800:
            raise ValueError("update cap must be 1..10800")
        self.engine = engine
        self.arena_seeds = tuple(arena_seeds)
        self.update_cap = update_cap
        self.action_space = gym.spaces.Discrete(10)
        self.observation_space = gym.spaces.Box(-1.0, 1.0, (FEATURE_SIZE,), dtype=np.float32)
        self._active = False

    def reset(self, *, seed: int | None = None, options: dict | None = None):
        super().reset(seed=seed)
        if options:
            raise ValueError("reset options are not part of bridge v1")
        self._active = False
        response = self.engine.exchange({
            "op": "reset",
            "arenaSeed": int(self.np_random.choice(self.arena_seeds)),
            "simulationSeed": int(self.np_random.integers(0, 256)),
            "opponentSeed": int(self.np_random.integers(0, 256)),
            "updateCap": self.update_cap,
        })
        observation, _, terminated, truncated, info = self._validate(response, "reset")
        if terminated or truncated:
            raise ProtocolError("reset returned an already finished episode")
        self._active = True
        return observation, info

    def step(self, action: int):
        if not self._active:
            raise RuntimeError("reset is required before step")
        if isinstance(action, bool) or not isinstance(action, Integral) or not 0 <= action < 10:
            raise ValueError("action must be an integer in 0..9")
        try:
            response = self.engine.exchange({"op": "step", "action": int(action)})
            result = self._validate(response, "step")
        except Exception:
            self._active = False
            raise
        if result[2] or result[3]:
            self._active = False
        return result

    def close(self) -> None:
        self._active = False
        self.engine.close()

    def _validate(self, frame: Mapping[str, Any], operation: str):
        if (not isinstance(frame, Mapping) or frame.get("op") != operation
                or type(frame.get("featureVersion")) is not int or frame["featureVersion"] != 1):
            raise ProtocolError("unexpected bridge operation or feature version")
        values = frame.get("features")
        if not isinstance(values, list) or len(values) != FEATURE_SIZE:
            raise ProtocolError("incorrect feature-vector shape")
        if any(isinstance(value, bool) or not isinstance(value, (int, float)) for value in values):
            raise ProtocolError("features must contain numbers")
        observed = np.asarray(values, dtype=np.float32)
        if not self.observation_space.contains(observed):
            raise ProtocolError("nonfinite or out-of-range feature")
        reward = frame.get("reward")
        if isinstance(reward, bool) or not isinstance(reward, (int, float)) or not math.isfinite(reward):
            raise ProtocolError("nonfinite or invalid reward")
        terminated, truncated = frame.get("terminated"), frame.get("truncated")
        if type(terminated) is not bool or type(truncated) is not bool or (terminated and truncated):
            raise ProtocolError("invalid terminal/truncation flags")
        if (terminated and reward not in (-1, 0, 1)) or (not terminated and reward != 0):
            raise ProtocolError("reward violates the unshaped terminal-outcome contract")
        info = frame.get("info")
        if not isinstance(info, dict):
            raise ProtocolError("missing engine information")
        return observed, float(reward), terminated, truncated, info
