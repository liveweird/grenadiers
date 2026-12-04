from __future__ import annotations

import unittest
from cpu_learning.environment import GrenadiersEnv, ProtocolError
from cpu_learning.evidence import EvidenceEnv
from test_environment import FakeEngine, frame


class EvidenceTests(unittest.TestCase):
    def test_counts_real_physics_not_assumed_three_updates_per_decision(self):
        first, second, third = frame(), frame(operation="step"), frame(operation="step", truncated=True)
        second["info"]["runningUpdates"] = 3
        third["info"]["runningUpdates"] = 5
        env = EvidenceEnv(GrenadiersEnv(FakeEngine([first, second, third])))
        env.reset()
        env.step(0)
        env.step(0)
        self.assertEqual(env.summary()["physicsUpdates"], 5)
        self.assertEqual(env.summary()["decisions"], 2)
        self.assertEqual(env.summary()["censored"], 1)
        self.assertEqual(env.summary()["draws"], 0)
        self.assertEqual(env.summary()["bombRequests"], 0)

    def test_impossible_tick_deltas_cannot_silently_inflate_throughput(self):
        for updates in [-1, 0, 4, True]:
            second = frame(operation="step")
            second["info"]["runningUpdates"] = updates
            env = EvidenceEnv(GrenadiersEnv(FakeEngine([frame(), second])))
            env.reset()
            with self.subTest(updates=updates), self.assertRaises(ProtocolError):
                env.step(5)


if __name__ == "__main__":
    unittest.main()
