from __future__ import annotations

import unittest
import torch
from cpu_learning.environment import GrenadiersEnv
from cpu_learning.evidence import EvidenceEnv
from cpu_learning.budget import PilotBudget
from cpu_learning.control import BudgetedEnv, BudgetStop, guard_optimizer
from test_environment import FakeEngine, frame


class ControlTests(unittest.TestCase):
    def test_decision_limit_is_checked_before_another_engine_input(self):
        engine = FakeEngine([frame(), frame(operation="step")])
        engine.replies = iter([frame(), dict(frame(operation="step"), info={"runningUpdates": 3})])
        budget = PilotBudget(seconds=30, max_samples=1, clock=lambda: 0)
        env = BudgetedEnv(EvidenceEnv(GrenadiersEnv(engine)), budget, seed_limit=1)
        env.reset()
        env.step(0)
        with self.assertRaises(BudgetStop):
            env.step(0)
        self.assertEqual(len(engine.commands), 2)
        self.assertEqual(budget.samples, 1)

    def test_optimizer_deadline_guard_runs_before_parameters_change(self):
        now = [0.0]
        budget = PilotBudget(seconds=30, max_samples=1, clock=lambda: now[0])
        value = torch.nn.Parameter(torch.tensor([1.0]))
        optimizer = torch.optim.SGD([value], lr=0.1)
        handle = guard_optimizer(optimizer, budget)
        try:
            budget.record_sample()
            value.grad = torch.ones_like(value)
            optimizer.step()  # No new decision slot is needed to finish this batch.
            self.assertAlmostEqual(value.item(), .9, places=5)
            now[0] = 10
            with self.assertRaises(BudgetStop):
                optimizer.step()
            self.assertAlmostEqual(value.item(), .9, places=5)
        finally:
            handle.remove()


if __name__ == "__main__":
    unittest.main()
