from __future__ import annotations

from dataclasses import FrozenInstanceError, fields
import unittest

import gymnasium as gym
import numpy as np

from cpu_learning.environment import FEATURE_SIZE, GrenadiersEnv, ProtocolError
from cpu_learning.program_environment import (
    ACTION_SPACE_ID,
    PROGRAM_ACTIONS,
    VOCABULARY_SHA256,
    PrimitiveRecord,
    ProgramEnvironment,
    ProgramStep,
)
from test_environment import FakeEngine, frame


EXPECTED_ACTIONS = (
    (0, 0, 0, 0),
    (1, 1, 1, 0), (2, 2, 2, 0), (3, 3, 3, 0), (4, 4, 4, 0),
    (6, 1, 1, 0), (7, 2, 2, 0), (8, 3, 3, 0), (9, 4, 4, 0),
    (1, 1, 2, 0), (1, 1, 4, 0), (2, 2, 1, 0), (2, 2, 3, 0),
    (3, 3, 2, 0), (3, 3, 4, 0), (4, 4, 1, 0), (4, 4, 3, 0),
    (6, 1, 2, 0), (6, 1, 4, 0), (7, 2, 1, 0), (7, 2, 3, 0),
    (8, 3, 2, 0), (8, 3, 4, 0), (9, 4, 1, 0), (9, 4, 3, 0),
)
EXPECTED_HASH = "00d07c7b858bf92b18ec838268d033b5fd565d15c12a17c3ffab6797e19faa02"


def bridge_frame(
    running_updates: int,
    physical_tick: int,
    *,
    value: float = 0.0,
    reward: float = 0.0,
    terminated: bool = False,
    truncated: bool = False,
):
    result = frame(
        operation="step",
        reward=reward,
        terminated=terminated,
        truncated=truncated,
    )
    result["features"][0] = value
    result["info"] = {
        "runningUpdates": running_updates,
        "physicalTick": physical_tick,
        "privateDiagnostic": "must not enter primitive records",
    }
    return result


def primitive_env(step_frames, *, reset_info=None):
    reset = frame()
    reset["info"] = reset_info or {"runningUpdates": 0, "physicalTick": 180}
    return GrenadiersEnv(FakeEngine([reset, *step_frames]))


class FailingPrimitiveEnv:
    action_space = gym.spaces.Discrete(10)
    observation_space = gym.spaces.Box(
        -1.0, 1.0, (FEATURE_SIZE,), dtype=np.float32
    )

    def __init__(self, *, close_error=False):
        self.reset_calls = 0
        self.step_calls = 0
        self.close_calls = 0
        self.close_error = close_error

    def reset(self, **kwargs):
        self.reset_calls += 1
        return np.zeros(FEATURE_SIZE, dtype=np.float32), {
            "runningUpdates": 0,
            "physicalTick": 100,
        }

    def step(self, action):
        self.step_calls += 1
        raise ProtocolError("primitive exchange failed")

    def close(self):
        self.close_calls += 1
        if self.close_error:
            raise RuntimeError("cleanup failed")


class ReusedObservationEnv:
    action_space = gym.spaces.Discrete(10)
    observation_space = gym.spaces.Box(
        -1.0, 1.0, (FEATURE_SIZE,), dtype=np.float32
    )

    def __init__(self):
        self.observation = np.zeros(FEATURE_SIZE, dtype=np.float32)
        self.running_updates = 0
        self.physical_tick = 20
        self.snapshots = []

    def reset(self, **kwargs):
        return self.observation, {"runningUpdates": 0, "physicalTick": 20}

    def step(self, action):
        self.observation[0] = len(self.snapshots) + 1
        self.snapshots.append(self.observation.copy())
        self.running_updates += 3
        self.physical_tick += 3
        return self.observation, 0.0, False, False, {
            "runningUpdates": self.running_updates,
            "physicalTick": self.physical_tick,
        }

    def close(self):
        pass


class ProgramEnvironmentTests(unittest.TestCase):
    def test_vocabulary_matches_the_frozen_program12_table_and_hash(self):
        self.assertEqual(ACTION_SPACE_ID, "program12-v1")
        self.assertEqual(PROGRAM_ACTIONS, EXPECTED_ACTIONS)
        self.assertEqual(VOCABULARY_SHA256, EXPECTED_HASH)
        self.assertEqual(len(PROGRAM_ACTIONS), 25)

    def test_full_program_matches_the_equivalent_manual_primitive_script(self):
        replies = [
            bridge_frame(3, 183, value=0.1),
            bridge_frame(6, 186, value=0.2),
            bridge_frame(9, 189, value=0.3),
            bridge_frame(12, 192, value=0.4, reward=1, terminated=True),
        ]
        wrapped_engine = FakeEngine([frame(), *replies])
        manual_engine = FakeEngine([frame(), *replies])
        wrapped = ProgramEnvironment(GrenadiersEnv(wrapped_engine))
        manual = GrenadiersEnv(manual_engine)
        wrapped.reset(seed=7)
        manual.reset(seed=7)

        result = wrapped.step(17)
        manual_results = [manual.step(action) for action in EXPECTED_ACTIONS[17]]

        self.assertEqual([record.action for record in result.primitives], [6, 1, 2, 0])
        self.assertEqual(result.elapsed_updates, 12)
        self.assertTrue(result.completed)
        self.assertEqual(
            (result.reward, result.terminated, result.truncated),
            manual_results[-1][1:4],
        )
        np.testing.assert_array_equal(result.observation, manual_results[-1][0])
        for record, manual_result in zip(result.primitives, manual_results, strict=True):
            np.testing.assert_array_equal(record.observation, manual_result[0])
        self.assertEqual(wrapped_engine.commands, manual_engine.commands)

    def test_terminal_and_truncation_stop_at_every_primitive_position(self):
        actions = EXPECTED_ACTIONS[23]
        for ending in ("terminated", "truncated"):
            for position in range(1, 5):
                with self.subTest(ending=ending, position=position):
                    replies = []
                    for index in range(1, position + 1):
                        is_ending = index == position
                        replies.append(bridge_frame(
                            index * 3,
                            180 + index * 3,
                            reward=-1 if ending == "terminated" and is_ending else 0,
                            terminated=ending == "terminated" and is_ending,
                            truncated=ending == "truncated" and is_ending,
                        ))
                    engine = FakeEngine([frame(), *replies])
                    env = ProgramEnvironment(GrenadiersEnv(engine))
                    env.reset(seed=3)

                    result = env.step(23)

                    self.assertEqual([item.action for item in result.primitives], list(actions[:position]))
                    self.assertEqual(result.elapsed_updates, position * 3)
                    self.assertEqual(result.completed, position == 4)
                    self.assertEqual(result.terminated, ending == "terminated")
                    self.assertEqual(result.truncated, ending == "truncated")
                    command_count = len(engine.commands)
                    with self.assertRaises(RuntimeError):
                        env.step(0)
                    self.assertEqual(len(engine.commands), command_count)

    def test_partial_ending_reports_actual_duration_and_is_not_completed(self):
        env = ProgramEnvironment(primitive_env([
            bridge_frame(3, 183),
            bridge_frame(4, 184, truncated=True),
        ]))
        env.reset()

        result = env.step(1)

        self.assertEqual(result.elapsed_updates, 4)
        self.assertFalse(result.completed)
        self.assertEqual([record.elapsed_updates for record in result.primitives], [3, 1])
        self.assertTrue(result.truncated)

    def test_malformed_reset_and_step_clocks_fail_closed(self):
        malformed_resets = (
            {"runningUpdates": True, "physicalTick": 180},
            {"runningUpdates": 1, "physicalTick": 180},
            {"runningUpdates": 0, "physicalTick": False},
            {"runningUpdates": 0, "physicalTick": -1},
        )
        for info in malformed_resets:
            with self.subTest(reset_info=info):
                inner = primitive_env([], reset_info=info)
                with self.assertRaises(ProtocolError):
                    ProgramEnvironment(inner).reset()
                self.assertTrue(inner.engine.closed)

        malformed_steps = (
            bridge_frame(True, 183),
            bridge_frame(3, True),
            bridge_frame(0, 180),
            bridge_frame(4, 184),
            bridge_frame(3, 182),
            bridge_frame(2, 182),
            bridge_frame(-1, 179),
        )
        for reply in malformed_steps:
            with self.subTest(info=reply["info"]):
                inner = primitive_env([reply])
                env = ProgramEnvironment(inner)
                env.reset()
                with self.assertRaises(ProtocolError):
                    env.step(0)
                self.assertTrue(inner.engine.closed)

    def test_short_advance_requires_an_ending_flag(self):
        inner = primitive_env([bridge_frame(2, 182)])
        env = ProgramEnvironment(inner)
        env.reset()

        with self.assertRaises(ProtocolError):
            env.step(0)

        self.assertTrue(inner.engine.closed)

    def test_invalid_program_ids_fail_before_the_inner_environment(self):
        inner = FailingPrimitiveEnv()
        env = ProgramEnvironment(inner)
        env.reset()
        for program_id in (-1, 25, True, 1.5, "1"):
            with self.subTest(program_id=program_id):
                with self.assertRaises(ValueError):
                    env.step(program_id)
        self.assertEqual(inner.step_calls, 0)
        self.assertEqual(inner.close_calls, 0)

    def test_inner_environment_must_keep_the_primitive_bridge_spaces(self):
        wrong_actions = FailingPrimitiveEnv()
        wrong_actions.action_space = gym.spaces.Discrete(11)
        wrong_observations = FailingPrimitiveEnv()
        wrong_observations.observation_space = gym.spaces.Box(
            -1.0, 1.0, (FEATURE_SIZE + 1,), dtype=np.float32
        )

        with self.assertRaises(ValueError):
            ProgramEnvironment(wrong_actions)
        with self.assertRaises(ValueError):
            ProgramEnvironment(wrong_observations)

    def test_primitive_failure_closes_and_preserves_cleanup_failure(self):
        inner = FailingPrimitiveEnv(close_error=True)
        env = ProgramEnvironment(inner)
        env.reset()

        with self.assertRaises(ExceptionGroup) as raised:
            env.step(0)

        self.assertEqual(
            [str(error) for error in raised.exception.exceptions],
            ["primitive exchange failed", "cleanup failed"],
        )
        self.assertEqual(inner.close_calls, 1)
        with self.assertRaises(RuntimeError):
            env.step(0)
        self.assertEqual(inner.step_calls, 1)

    def test_protocol_failure_poisons_adapter_and_close_is_idempotent(self):
        inner = FailingPrimitiveEnv()
        env = ProgramEnvironment(inner)
        env.reset()

        with self.assertRaises(ProtocolError):
            env.step(0)
        with self.assertRaises(RuntimeError):
            env.reset()
        with self.assertRaises(RuntimeError):
            env.step(0)
        env.close()
        env.close()

        self.assertEqual(inner.reset_calls, 1)
        self.assertEqual(inner.step_calls, 1)
        self.assertEqual(inner.close_calls, 1)

    def test_normal_ending_allows_a_fresh_reset(self):
        ending = bridge_frame(3, 183, reward=1, terminated=True)
        engine = FakeEngine([frame(), ending, frame()])
        env = ProgramEnvironment(GrenadiersEnv(engine))
        env.reset(seed=4)
        env.step(0)

        observation, info = env.reset(seed=5)

        self.assertEqual(observation.shape, (FEATURE_SIZE,))
        self.assertEqual(info["runningUpdates"], 0)
        self.assertEqual(len(engine.commands), 3)

    def test_records_copy_reused_observations_without_mutating_inner_values(self):
        inner = ReusedObservationEnv()
        env = ProgramEnvironment(inner)
        env.reset()

        result = env.step(1)

        self.assertEqual([record.observation[0] for record in result.primitives], [1, 2, 3, 4])
        self.assertEqual([snapshot[0] for snapshot in inner.snapshots], [1, 2, 3, 4])
        self.assertIsNot(result.observation, result.primitives[-1].observation)
        self.assertEqual(
            [field.name for field in fields(PrimitiveRecord)],
            ["action", "observation", "reward", "terminated", "truncated",
             "running_updates", "physical_tick", "elapsed_updates"],
        )
        self.assertEqual(
            [field.name for field in fields(ProgramStep)],
            ["observation", "reward", "terminated", "truncated", "elapsed_updates",
             "completed", "primitives"],
        )
        with self.assertRaises(FrozenInstanceError):
            result.completed = False


if __name__ == "__main__":
    unittest.main()
