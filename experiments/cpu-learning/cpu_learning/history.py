"""Bounded legitimate policy memory, without treating proposals as admissions."""
from __future__ import annotations

import gymnasium as gym
import numpy as np

from .environment import FEATURE_SIZE


class ProposalHistory(gym.Wrapper):
    def __init__(self, env: gym.Env) -> None:
        super().__init__(env)
        self.observation_space = gym.spaces.Box(
            -1.0, 1.0, (2 * FEATURE_SIZE + 10,), dtype=np.float32,
        )
        self.previous: np.ndarray | None = None

    def reset(self, **kwargs):
        observation, info = self.env.reset(**kwargs)
        self.previous = observation.copy()
        return np.concatenate((observation, observation, np.zeros(10, dtype=np.float32))), info

    def step(self, action):
        observation, reward, terminated, truncated, info = self.env.step(action)
        if self.previous is None:
            raise RuntimeError("policy history requires reset")
        requested = np.zeros(10, dtype=np.float32)
        requested[int(action)] = 1
        combined = np.concatenate((self.previous, observation, requested))
        self.previous = observation.copy()
        return combined, reward, terminated, truncated, info
