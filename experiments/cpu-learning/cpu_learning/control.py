"""Cooperative gates complement the external process-group watchdog."""
from __future__ import annotations

import gymnasium as gym

from .budget import PilotBudget


class BudgetStop(RuntimeError):
    """The current bounded local training tranche has ended."""


class BudgetedEnv(gym.Wrapper):
    def __init__(self, env: gym.Env, budget: PilotBudget, *, seed_limit: int) -> None:
        super().__init__(env)
        self.budget = budget
        self.seed_limit = seed_limit
        self.reserved = 0

    def step(self, action):
        if not self.budget.available() or self.reserved >= self.seed_limit:
            raise BudgetStop("decision or elapsed-time budget exhausted")
        # Reserve before touching the engine. A failed/interrupted attempt still uses its slot.
        self.budget.record_sample()
        self.reserved += 1
        return self.env.step(action)


def guard_optimizer(optimizer, budget: PilotBudget):
    def before_step(_optimizer, _args, _kwargs):
        if not budget.time_available():
            raise BudgetStop("optimizer elapsed-time budget exhausted")
    return optimizer.register_step_pre_hook(before_step)
