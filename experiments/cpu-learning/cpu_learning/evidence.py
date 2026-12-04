"""Honest measured experience counters; these are not a strength benchmark."""
from __future__ import annotations

import gymnasium as gym

from .environment import ProtocolError


class EvidenceEnv(gym.Wrapper):
    def __init__(self, env: gym.Env) -> None:
        super().__init__(env)
        self.previous_updates = 0
        self.decisions = self.physics_updates = self.resets = 0
        self.wins = self.losses = self.draws = self.censored = 0
        self.bomb_requests = 0

    def reset(self, **kwargs):
        observation, info = self.env.reset(**kwargs)
        updates = info.get("runningUpdates")
        if type(updates) is not int or updates != 0:
            raise ProtocolError("reset must start at zero running updates")
        self.previous_updates = updates
        self.resets += 1
        return observation, info

    def step(self, action):
        observation, reward, terminated, truncated, info = self.env.step(action)
        updates = info.get("runningUpdates")
        if type(updates) is not int or not 1 <= updates - self.previous_updates <= 3:
            raise ProtocolError("engine physics count does not match the bounded action quantum")
        self.physics_updates += updates - self.previous_updates
        self.previous_updates = updates
        self.decisions += 1
        self.bomb_requests += int(int(action) >= 5)
        if terminated:
            self.wins += int(reward > 0)
            self.losses += int(reward < 0)
            self.draws += int(reward == 0)
        elif truncated:
            self.censored += 1
        return observation, reward, terminated, truncated, info

    def summary(self) -> dict[str, int | str]:
        return {
            "decisions": self.decisions, "physicsUpdates": self.physics_updates,
            "resets": self.resets, "wins": self.wins, "losses": self.losses,
            "draws": self.draws, "censored": self.censored,
            "bombRequests": self.bomb_requests,
            "bombMetricAssurance": "requests only; placement and useful-bomb attribution unavailable",
        }
