"""Behavioral contract for the optional Rust/Gymnasium bridge."""
from __future__ import annotations

import unittest
import numpy as np

from cpu_learning.environment import FEATURE_SIZE, GrenadiersEnv, ProtocolError


def frame(*, operation="reset", reward=0.0, terminated=False, truncated=False):
    return {
        "op": operation, "featureVersion": 1, "features": [0.0] * FEATURE_SIZE,
        "reward": reward, "terminated": terminated, "truncated": truncated,
        "info": {"physicalTick": 180, "runningUpdates": 0},
    }


class FakeEngine:
    def __init__(self, replies):
        self.replies = iter(replies)
        self.commands = []
        self.closed = False

    def exchange(self, command):
        self.commands.append(command)
        return next(self.replies)

    def close(self):
        self.closed = True


class EnvironmentTests(unittest.TestCase):
    def test_reset_and_step_preserve_natural_result_and_three_update_vocabulary(self):
        engine = FakeEngine([frame(), frame(operation="step", reward=1, terminated=True)])
        env = GrenadiersEnv(engine, arena_seeds=(11, 17))
        observed, info = env.reset(seed=42)
        self.assertEqual(observed.dtype, np.float32)
        self.assertTrue(env.observation_space.contains(observed))
        self.assertEqual(info["physicalTick"], 180)
        observed, reward, terminated, truncated, _ = env.step(9)
        self.assertEqual((reward, terminated, truncated), (1.0, True, False))
        self.assertEqual(engine.commands[-1], {"op": "step", "action": 9})
        with self.assertRaises(RuntimeError):
            env.step(0)
        env.close()
        self.assertTrue(engine.closed)

    def test_measurement_limit_is_truncation_not_a_draw_or_natural_result(self):
        env = GrenadiersEnv(FakeEngine([frame(), frame(operation="step", truncated=True)]))
        env.reset(seed=9)
        _, reward, terminated, truncated, _ = env.step(0)
        self.assertEqual((reward, terminated, truncated), (0.0, False, True))

    def test_seeded_resets_repeat_environment_inputs_without_leaking_seeds_into_features(self):
        engines = [FakeEngine([frame()]), FakeEngine([frame()])]
        results = []
        for engine in engines:
            env = GrenadiersEnv(engine, arena_seeds=(11, 17, 23))
            observation, info = env.reset(seed=1234)
            results.append((engine.commands, observation.tolist(), info))
        self.assertEqual(results[0], results[1])
        self.assertIn(engines[0].commands[0]["arenaSeed"], (11, 17, 23))
        self.assertNotIn("arenaSeed", results[0][2])

    def test_invalid_actions_do_not_reach_engine(self):
        engine = FakeEngine([frame()])
        env = GrenadiersEnv(engine)
        env.reset()
        for action in [-1, 10, True, 1.5]:
            with self.assertRaises(ValueError):
                env.step(action)
        self.assertEqual(len(engine.commands), 1)

    def test_step_requires_reset(self):
        with self.assertRaises(RuntimeError):
            GrenadiersEnv(FakeEngine([])).step(0)

    def test_malformed_engine_frames_fail_instead_of_becoming_training_samples(self):
        bad_frames = []
        for key, value in [
            ("featureVersion", 2), ("featureVersion", True), ("features", [0.0]), ("reward", float("nan")),
            ("terminated", "false"), ("truncated", 1), ("op", "step"),
        ]:
            bad = frame()
            bad[key] = value
            bad_frames.append(bad)
        bad = frame()
        bad["features"][0] = float("inf")
        bad_frames.append(bad)
        bad = frame()
        bad["features"][0] = 2.0
        bad_frames.append(bad)
        bad_frames.append(frame(terminated=True, truncated=True))
        for bad in bad_frames:
            with self.subTest(bad=str(bad)[:100]), self.assertRaises(ProtocolError):
                GrenadiersEnv(FakeEngine([bad])).reset()

    def test_unapproved_shaping_cannot_enter_the_training_stream(self):
        for reward, terminal, truncated in [(0.25, False, False), (100, True, False),
                                            (1, False, True), (-1, False, False)]:
            with self.subTest(reward=reward, terminal=terminal, truncated=truncated):
                env = GrenadiersEnv(FakeEngine([
                    frame(), frame(operation="step", reward=reward,
                                   terminated=terminal, truncated=truncated),
                ]))
                env.reset()
                with self.assertRaises(ProtocolError):
                    env.step(0)
        with self.assertRaises(ProtocolError):
            GrenadiersEnv(FakeEngine([frame(reward=1)])).reset()

    def test_episode_bound_and_seed_pool_are_validated(self):
        for kwargs in [{"arena_seeds": ()}, {"arena_seeds": (256,)}, {"update_cap": 0},
                       {"update_cap": 10801}]:
            with self.assertRaises(ValueError):
                GrenadiersEnv(FakeEngine([]), **kwargs)


if __name__ == "__main__":
    unittest.main()
