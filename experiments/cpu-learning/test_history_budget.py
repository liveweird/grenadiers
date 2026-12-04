from __future__ import annotations

import unittest
import numpy as np

from cpu_learning.environment import FEATURE_SIZE, GrenadiersEnv
from cpu_learning.history import ProposalHistory
from cpu_learning.budget import PilotBudget
from test_environment import FakeEngine, frame


class HistoryBudgetTests(unittest.TestCase):
    def test_history_contains_two_fair_frames_and_previous_requested_action(self):
        first, second = frame(), frame(operation="step")
        second["features"][0] = 1.0
        env = ProposalHistory(GrenadiersEnv(FakeEngine([first, second])))
        observed, _ = env.reset(seed=1)
        self.assertEqual(observed.shape, (2 * FEATURE_SIZE + 10,))
        self.assertTrue(env.observation_space.contains(observed))
        np.testing.assert_array_equal(observed[-10:], np.zeros(10))
        observed, _, _, _, _ = env.step(7)
        self.assertEqual(observed[0], 0)
        self.assertEqual(observed[FEATURE_SIZE], 1)
        self.assertEqual(observed[-3], 1)
        self.assertEqual(float(observed[-10:].sum()), 1)

    def test_budget_is_shared_across_seed_runs_and_preserves_exact_sample_count(self):
        now = [0.0]
        budget = PilotBudget(seconds=100, max_samples=5, clock=lambda: now[0])
        for _ in range(3):
            budget.record_sample()
        self.assertTrue(budget.available())
        for _ in range(2):
            budget.record_sample()
        self.assertFalse(budget.available())
        self.assertEqual(budget.samples, 5)
        with self.assertRaises(RuntimeError):
            budget.record_sample()

    def test_shutdown_reserve_stops_before_global_wall_deadline(self):
        now = [0.0]
        budget = PilotBudget(seconds=30, max_samples=100, clock=lambda: now[0])
        now[0] = 9.0
        self.assertTrue(budget.available())
        now[0] = 10.0
        self.assertFalse(budget.available())
        self.assertEqual(budget.elapsed(), 10)

    def test_worker_startup_uses_parent_deadline_and_preserves_shutdown_reserve(self):
        budget = PilotBudget(seconds=100, max_samples=100, clock=lambda: 90.0,
                             wall_clock=lambda: 190.0,
                             parent_deadline_monotonic=100.0, parent_deadline_wall=200.0)
        self.assertFalse(budget.available())
        self.assertEqual(budget.elapsed(), 90)

    def test_training_budget_rejects_unapproved_extensions(self):
        for kwargs in [{"seconds": 7201}, {"seconds": 29}, {"seconds": float("nan")},
                       {"seconds": 100, "max_samples": 300001}]:
            with self.assertRaises(ValueError):
                PilotBudget(**kwargs)


if __name__ == "__main__":
    unittest.main()
