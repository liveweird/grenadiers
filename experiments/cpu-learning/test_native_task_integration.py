import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

import gymnasium as gym
import numpy as np

from cpu_learning.native_task_integration import run_integration


def observation(value):
    return np.full(3177, value, dtype=np.float32)


class FakeProcess:
    def __init__(self):
        self.returncode = None


class FakeEngine:
    def __init__(self, events, index):
        self.events = events
        self.index = index
        self.closed = False
        self.broken = False
        self.process = FakeProcess()

    def close(self):
        if not self.closed:
            self.events.append(("engine-close", self.index))
            self.closed = True
            self.process.returncode = 0


class FakeEvidence:
    def __init__(self):
        self.decisions = 0
        self.physics_updates = 0

    def summary(self):
        return {
            "decisions": self.decisions,
            "physicsUpdates": self.physics_updates,
            "resets": 1,
            "wins": 0,
            "losses": 0,
            "draws": 0,
            "censored": 0,
            "bombRequests": 1,
            "bombMetricAssurance": "requests only",
        }


class FakeSkill(gym.Env):
    terminal_reward = 0.995 ** 3
    raw_task_reward = 1.0

    def __init__(self, prelude_id, index, budget, succeeds, reset_error):
        self.prelude_id = prelude_id
        self.index = index
        self.budget = budget
        self.succeeds = succeeds
        self.reset_error = reset_error
        self.reserved = 0
        self.evidence = FakeEvidence()
        self.inner = SimpleNamespace(
            reserved=0, budget=budget, env=self.evidence,
        )
        self.program_env = SimpleNamespace(inner_env=self.inner)
        self.observation_space = gym.spaces.Box(
            -1.0, 1.0, (3177,), dtype=np.float32
        )
        self.action_space = gym.spaces.Discrete(25)

    def _reserve(self, count):
        for _ in range(count):
            self.budget.record_sample()
        self.reserved += count
        self.inner.reserved = self.reserved

    def _trace(self, start, count):
        return [
            {
                "generation": 0,
                "action": 5 if offset == 0 else 0,
                "runningUpdates": start + 3 * (offset + 1),
                "physicalTick": start + 3 * (offset + 1),
                "elapsedUpdates": 3,
                "ownBombs": 1,
                "ownAlive": True,
                "requestedBomb": offset == 0,
                "nativeTerminated": False,
                "nativeTruncated": False,
                "ownX": 1536.0,
                "ownY": 1536.0,
            }
            for offset in range(count)
        ]

    def _info(self, updates, elapsed, trace, *, terminal=False):
        return {
            "objectiveId": "owned-bomb-survival-v1",
            "preludeId": self.prelude_id,
            "actionSpaceId": "program12-v1",
            "historyId": "program12-history-v1",
            "generation": 0,
            "nativeRunningUpdates": updates,
            "nativePhysicalTick": updates,
            "policyElapsedUpdates": elapsed,
            "taskTerminated": terminal,
            "taskSucceeded": terminal and self.succeeds,
            "taskOutcome": "success" if terminal and self.succeeds else "failed",
            "rawTaskReward": type(self).raw_task_reward
            if terminal and self.succeeds else 0.0,
            "nativeTerminated": False,
            "nativeTruncated": False,
            "nativeOutcome": None,
            "observerProgress": {"owned_bomb_observed": True},
            "initialPublicFacts": {
                "generation": 0, "runningUpdates": 0, "physicalTick": 0,
                "ownBombs": 0, "ownAlive": True,
            },
            "prefixWitness": {"preludeId": self.prelude_id},
            "publicTrace": trace,
        }

    def reset(self, *, seed=None, options=None):
        self._reserve(24)
        self.evidence.decisions += 24
        self.evidence.physics_updates += 72
        if self.reset_error:
            raise RuntimeError("fake autoreset failed")
        return observation((self.index + 1) / 10), self._info(
            72, 0, self._trace(0, 24)
        )

    def step(self, action):
        self._reserve(4)
        self.evidence.decisions += 4
        self.evidence.physics_updates += 12
        info = self._info(84, 12, self._trace(72, 4), terminal=True)
        return (
            observation(0.9 - self.index / 10),
            type(self).terminal_reward, True, False, info,
        )

    def close(self):
        pass


class FakeManaged(gym.Wrapper):
    def __init__(self, env, engine):
        super().__init__(env)
        self._engine = engine

    def close(self):
        self.env.close()
        self._engine.close()


class FakeNativeFactory:
    events = []
    succeeds = (True, True, True)
    fail_reset_index = None

    def __init__(self, engine_binary, engine_provenance, budget):
        self.budget = budget
        type(self).events = []
        self.children = []

    def __call__(self, prelude_id):
        index = len(self.children)
        type(self).events.append(("engine-create", index, prelude_id))
        engine = FakeEngine(type(self).events, index)
        child = FakeManaged(
            FakeSkill(
                prelude_id, index, self.budget, type(self).succeeds[index],
                type(self).fail_reset_index == index,
            ),
            engine,
        )
        self.children.append(child)
        return child


class FakeController:
    def __init__(self, prelude_id, *, positive):
        self.action = 3 if prelude_id == "east-bomb" else 2
        self.clearance_witnessed = True

    def reset(self, observation, native_running_updates):
        return SimpleNamespace(action=self.action)

    def advance(self, observation, native_running_updates, *, native_ending):
        return SimpleNamespace(action=self.action)


class NativeTaskIntegrationTests(unittest.TestCase):
    def setUp(self):
        FakeSkill.terminal_reward = 0.995 ** 3
        FakeSkill.raw_task_reward = 1.0
        FakeNativeFactory.fail_reset_index = None

    def run_fake(self):
        with patch(
            "cpu_learning.native_task_integration.NativeOwnedBombTaskFactory",
            FakeNativeFactory,
        ), patch(
            "cpu_learning.native_task_integration.ClearanceController", FakeController,
        ):
            return run_integration(Path("engine"), Path("provenance.json"))

    def test_runs_two_controls_and_finalizes_the_autoreset_prefix(self):
        FakeNativeFactory.succeeds = (True, True, True)
        FakeNativeFactory.fail_reset_index = None
        report = self.run_fake()

        self.assertTrue(report["complete"], report)
        self.assertEqual([run["runEpisodeId"] for run in report["runs"]], [0, 1, 2])
        self.assertEqual(
            [run["preludeId"] for run in report["runs"]],
            ["east-bomb", "south-bomb", "east-bomb"],
        )
        self.assertEqual([run["generation"] for run in report["runs"]], [0, 0, 0])
        self.assertEqual(
            [run["nativeRunningUpdates"] for run in report["runs"]], [84, 84, 72]
        )
        self.assertEqual(
            [run["reservations"] for run in report["runs"]], [28, 28, 24]
        )
        self.assertEqual(report["accounting"]["reservations"], 80)
        self.assertEqual(report["accounting"]["budgetSamples"], 80)
        self.assertTrue(report["exclusiveNativeOwnership"])
        self.assertTrue(report["runs"][0]["terminalDiffersFromNextReset"])
        self.assertTrue(report["runs"][1]["terminalDiffersFromNextReset"])
        self.assertTrue(report["runs"][2]["unusedChargedPrefix"])
        self.assertTrue(all(run["nativeFinalized"] for run in report["runs"]))
        self.assertEqual(FakeNativeFactory.events, [
            ("engine-create", 0, "east-bomb"),
            ("engine-close", 0),
            ("engine-create", 1, "south-bomb"),
            ("engine-close", 1),
            ("engine-create", 2, "east-bomb"),
            ("engine-close", 2),
        ])

    def test_terminal_control_failure_returns_partial_report_without_running_next_case(self):
        FakeNativeFactory.succeeds = (False, True, True)
        FakeNativeFactory.fail_reset_index = None
        report = self.run_fake()

        self.assertFalse(report["complete"])
        self.assertEqual(len(report["failures"]), 1)
        self.assertIn("did not succeed", report["failures"][0]["error"])
        self.assertEqual(len(report["runs"]), 1)
        self.assertEqual(report["runs"][0]["runEpisodeId"], 0)
        self.assertEqual(FakeNativeFactory.events[-1], ("engine-close", 0))
        self.assertNotIn(("engine-create", 1, "south-bomb"), FakeNativeFactory.events)

    def test_autoreset_failure_retains_the_completed_terminal_replay(self):
        FakeNativeFactory.succeeds = (True, True, True)
        FakeNativeFactory.fail_reset_index = 1
        report = self.run_fake()

        self.assertFalse(report["complete"])
        self.assertEqual(len(report["runs"]), 2)
        completed, failed_reset = report["runs"]
        self.assertEqual(completed["runEpisodeId"], 0)
        self.assertEqual(completed["nativeRunningUpdates"], 84)
        self.assertEqual(len(completed["publicTrace"]), 28)
        self.assertIsNotNone(completed["terminalObservationSha256"])
        self.assertIsNone(completed["nextResetObservationSha256"])
        self.assertTrue(completed["nativeFinalized"])
        self.assertFalse(failed_reset["nativeReplayVerified"])
        self.assertTrue(failed_reset["nativeFinalized"])
        self.assertNotIn(("engine-create", 2, "east-bomb"), FakeNativeFactory.events)

    def test_reward_divergence_is_rejected_before_autoreset(self):
        for field, value in (("terminal_reward", 0.25), ("raw_task_reward", 0.0)):
            with self.subTest(field=field):
                FakeNativeFactory.succeeds = (True, True, True)
                setattr(FakeSkill, field, value)
                report = self.run_fake()

                self.assertFalse(report["complete"])
                self.assertEqual(len(report["runs"]), 1)
                self.assertNotIn(
                    ("engine-create", 1, "south-bomb"), FakeNativeFactory.events
                )
                FakeSkill.terminal_reward = 0.995 ** 3
                FakeSkill.raw_task_reward = 1.0


if __name__ == "__main__":
    unittest.main()
