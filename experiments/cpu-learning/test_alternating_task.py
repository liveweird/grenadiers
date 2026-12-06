import unittest

import gymnasium as gym
import numpy as np
from stable_baselines3.common.vec_env import DummyVecEnv

from cpu_learning.alternating_task import (
    SCHEDULE_ID,
    AlternatingOwnedBombTaskEnv,
)


def observation(value: float) -> np.ndarray:
    return np.full(3177, value, dtype=np.float32)


class FakeChild(gym.Env):
    def __init__(
        self, prelude_id, events, ledger, *, generation=0, reset_updates=72,
        reset_info=None, reset_observation=None, reset_error=None, step_error=None,
        close_error=None, terminal=True, truncated=False, step_delta=12, step_info=None,
    ):
        self.prelude_id = prelude_id
        self.events = events
        self.ledger = ledger
        self.generation = generation
        self.reset_updates = reset_updates
        self.reset_info = reset_info
        self.reset_observation = reset_observation
        self.reset_error = reset_error
        self.step_error = step_error
        self.close_error = close_error
        self.terminal = terminal
        self.truncated = truncated
        self.step_delta = step_delta
        self.step_info = step_info
        self.close_calls = 0
        self.step_calls = []
        self.observation_space = gym.spaces.Box(-1.0, 1.0, (3177,), dtype=np.float32)
        self.action_space = gym.spaces.Discrete(25)

    def _info(self, **changes):
        value = {
            "objectiveId": "owned-bomb-survival-v1",
            "preludeId": self.prelude_id,
            "actionSpaceId": "program12-v1",
            "historyId": "program12-history-v1",
            "generation": self.generation,
            "nativeRunningUpdates": self.reset_updates,
            "nativePhysicalTick": self.reset_updates,
            "policyElapsedUpdates": 0,
            "taskTerminated": False,
            "nativeTerminated": False,
            "nativeTruncated": False,
        }
        value.update(changes)
        return value

    def reset(self, *, seed=None, options=None):
        self.events.append(("reset", self.prelude_id, seed))
        self.ledger["prefixUpdates"] += 72
        self.ledger["prefixExchanges"] += 24
        if self.reset_error:
            raise self.reset_error
        obs = observation(self.generation / 10) \
            if self.reset_observation is None else self.reset_observation
        info = self._info() if self.reset_info is None else self.reset_info
        return obs, info

    def step(self, action):
        self.events.append(("step", self.prelude_id, int(action)))
        self.step_calls.append(int(action))
        if self.step_error:
            raise self.step_error
        self.ledger["macroUpdates"] += self.step_delta
        info = self._info(
            nativeRunningUpdates=72 + self.step_delta,
            nativePhysicalTick=72 + self.step_delta,
            policyElapsedUpdates=self.step_delta,
            taskTerminated=self.terminal,
            nativeTruncated=self.truncated,
        )
        if self.step_info is not None:
            info.update(self.step_info)
        return observation(0.9), 0.985, self.terminal, self.truncated, info

    def close(self):
        self.events.append(("close", self.prelude_id))
        self.close_calls += 1
        if self.close_error:
            raise self.close_error


class Factory:
    def __init__(self, *, child_options=None, fail_at=None):
        self.events = []
        self.ledger = {"prefixUpdates": 0, "prefixExchanges": 0, "macroUpdates": 0}
        self.children = []
        self.child_options = child_options or {}
        self.fail_at = fail_at

    def __call__(self, prelude_id):
        index = len(self.children)
        self.events.append(("create", prelude_id))
        if self.fail_at == index:
            raise RuntimeError("factory failed after cleaning construction resources")
        options = self.child_options.get(index, {})
        child = FakeChild(
            prelude_id, self.events, self.ledger, generation=index + 3, **options
        )
        self.children.append(child)
        return child


class AlternatingTaskTests(unittest.TestCase):
    def test_exact_alternation_closes_before_create_and_separates_episode_ids(self):
        factory = Factory()
        env = AlternatingOwnedBombTaskEnv(factory)
        first_observation, first = env.reset(seed=91)
        second_observation, second = env.reset(seed=91)
        _, third = env.reset(seed=7)

        self.assertEqual([first["preludeId"], second["preludeId"], third["preludeId"]], [
            "east-bomb", "south-bomb", "east-bomb",
        ])
        self.assertEqual([first["runEpisodeId"], second["runEpisodeId"],
                          third["runEpisodeId"]], [0, 1, 2])
        self.assertEqual([first["generation"], second["generation"],
                          third["generation"]], [3, 4, 5])
        self.assertEqual(first["scheduleId"], SCHEDULE_ID)
        self.assertEqual(factory.events[:5], [
            ("create", "east-bomb"), ("reset", "east-bomb", 91),
            ("close", "east-bomb"), ("create", "south-bomb"),
            ("reset", "south-bomb", 91),
        ])
        self.assertEqual(first_observation.dtype, np.float32)
        first_observation[:] = -1
        self.assertFalse(np.array_equal(first_observation, second_observation))
        env.close()

    def test_reset_contract_rejections_close_child_and_poison(self):
        valid = FakeChild("east-bomb", [], {
            "prefixUpdates": 0, "prefixExchanges": 0, "macroUpdates": 0,
        })._info()
        cases = {
            "objective": {**valid, "objectiveId": "wrong"},
            "prelude": {**valid, "preludeId": "south-bomb"},
            "history": {**valid, "historyId": "wrong"},
            "action": {**valid, "actionSpaceId": "wrong"},
            "native-clock": {**valid, "nativeRunningUpdates": 71},
            "policy-clock": {**valid, "policyElapsedUpdates": 1},
            "generation": {**valid, "generation": True},
            "task-ending": {**valid, "taskTerminated": True},
            "native-ending": {**valid, "nativeTerminated": True},
            "native-truncated": {**valid, "nativeTruncated": True},
            "integer-task-flag": {**valid, "taskTerminated": 0},
            "integer-native-flag": {**valid, "nativeTerminated": 0},
            "integer-truncated-flag": {**valid, "nativeTruncated": 0},
        }
        for name, info in cases.items():
            with self.subTest(name=name):
                factory = Factory(child_options={0: {"reset_info": info}})
                env = AlternatingOwnedBombTaskEnv(factory)
                with self.assertRaises(RuntimeError):
                    env.reset()
                self.assertEqual(factory.children[0].close_calls, 1)
                with self.assertRaises(RuntimeError):
                    env.reset()
                self.assertEqual(len(factory.children), 1)

        for name in ("observation", "action"):
            with self.subTest(space=name):
                factory = Factory()
                child = factory("east-bomb")
                if name == "observation":
                    child.observation_space = gym.spaces.Box(
                        -1.0, 1.0, (3176,), dtype=np.float32
                    )
                else:
                    child.action_space = gym.spaces.Discrete(24)
                factory.children.clear()
                factory.events.clear()
                factory.__call__ = lambda _prelude, child=child: child

                class ReturningFactory:
                    def __call__(self, _prelude):
                        return child

                env = AlternatingOwnedBombTaskEnv(ReturningFactory())
                with self.assertRaises(RuntimeError):
                    env.reset()
                self.assertEqual(child.close_calls, 1)
                with self.assertRaises(RuntimeError):
                    env.reset()
                self.assertEqual(child.close_calls, 1)

        child = FakeChild("east-bomb", [], {
            "prefixUpdates": 0, "prefixExchanges": 0, "macroUpdates": 0,
        })
        child.action_space = gym.spaces.Discrete(25, start=1)

        class ShiftedFactory:
            def __call__(self, _prelude):
                return child

        env = AlternatingOwnedBombTaskEnv(ShiftedFactory())
        with self.assertRaises(RuntimeError):
            env.reset()
        self.assertEqual(child.close_calls, 1)

        for name, value in (
            ("shape", np.zeros(3176, dtype=np.float32)),
            ("dtype", np.zeros(3177, dtype=np.float64)),
            ("range", np.full(3177, 2, dtype=np.float32)),
        ):
            with self.subTest(name=name):
                factory = Factory(child_options={0: {"reset_observation": value}})
                env = AlternatingOwnedBombTaskEnv(factory)
                with self.assertRaises(RuntimeError):
                    env.reset()
                self.assertEqual(factory.children[0].close_calls, 1)

    def test_input_rejection_does_not_touch_child_and_close_is_idempotent(self):
        factory = Factory()
        env = AlternatingOwnedBombTaskEnv(factory)
        with self.assertRaises(ValueError):
            env.reset(options={"unsupported": True})
        self.assertEqual(factory.events, [])
        env.reset()
        before = list(factory.events)
        for action in (True, -1, 25, 1.5):
            with self.subTest(action=action), self.assertRaises(ValueError):
                env.step(action)
        self.assertEqual(factory.events, before)
        env.close()
        env.close()
        self.assertEqual(factory.children[0].close_calls, 1)

    def test_factory_reset_step_and_cleanup_failures_poison_without_retry(self):
        scenarios = (
            (Factory(fail_at=0), "reset"),
            (Factory(child_options={0: {"reset_error": RuntimeError("reset")}}), "reset"),
            (Factory(child_options={0: {"step_error": RuntimeError("step")}}), "step"),
            (Factory(child_options={0: {"step_error": RuntimeError("step"),
                                        "close_error": RuntimeError("close")}}), "group"),
        )
        for factory, operation in scenarios:
            with self.subTest(operation=operation):
                env = AlternatingOwnedBombTaskEnv(factory)
                if operation == "reset":
                    with self.assertRaises(RuntimeError):
                        env.reset()
                else:
                    env.reset()
                    expected = ExceptionGroup if operation == "group" else RuntimeError
                    with self.assertRaises(expected):
                        env.step(0)
                event_count = len(factory.events)
                with self.assertRaises(RuntimeError):
                    env.reset()
                self.assertEqual(len(factory.events), event_count)

        factory = Factory(child_options={0: {"close_error": RuntimeError("finalize")}})
        env = AlternatingOwnedBombTaskEnv(factory)
        env.reset()
        with self.assertRaises(RuntimeError):
            env.reset()
        self.assertEqual(len(factory.children), 1)
        self.assertNotIn(("create", "south-bomb"), factory.events)
        with self.assertRaises(RuntimeError):
            env.reset()

    def test_terminal_child_is_retained_until_next_reset_then_closed(self):
        factory = Factory()
        env = AlternatingOwnedBombTaskEnv(factory)
        env.reset()
        obs, reward, terminated, truncated, info = env.step(np.int64(4))
        self.assertEqual((reward, terminated, truncated), (0.985, True, False))
        self.assertEqual(info["runEpisodeId"], 0)
        self.assertEqual(info["generation"], 3)
        self.assertEqual(obs.dtype, np.float32)
        self.assertEqual(factory.children[0].close_calls, 0)
        with self.assertRaises(RuntimeError):
            env.step(4)
        env.reset()
        self.assertEqual(factory.children[0].close_calls, 1)
        env.close()

    def test_partial_nonending_and_truncated_macros_and_nonbool_flags_poison(self):
        cases = (
            {"terminal": False, "step_delta": 3},
            {"terminal": False, "truncated": True, "step_delta": 3},
            {"terminal": False, "step_info": {"taskTerminated": 0}},
            {"terminal": False, "step_info": {"nativeTerminated": 0}},
            {"terminal": False, "step_info": {"nativeTruncated": 0}},
            {"terminal": False, "step_info": {"nativeTerminated": True}},
        )
        for options in cases:
            with self.subTest(options=options):
                factory = Factory(child_options={0: options})
                env = AlternatingOwnedBombTaskEnv(factory)
                env.reset()
                with self.assertRaises(RuntimeError):
                    env.step(0)
                self.assertEqual(factory.children[0].close_calls, 1)
                with self.assertRaises(RuntimeError):
                    env.reset()

        native_end = Factory(child_options={0: {
            "terminal": True, "step_delta": 3,
            "step_info": {"nativeTerminated": True},
        }})
        env = AlternatingOwnedBombTaskEnv(native_end)
        env.reset()
        _, _, terminated, truncated, info = env.step(0)
        self.assertTrue(terminated)
        self.assertFalse(truncated)
        self.assertTrue(info["nativeTerminated"])
        self.assertEqual(info["policyElapsedUpdates"], 3)
        env.close()

    def test_dummy_vec_autoreset_retains_terminal_observation_and_charges_prefix(self):
        factory = Factory()
        vec = DummyVecEnv([lambda: AlternatingOwnedBombTaskEnv(factory)])
        reset = vec.reset().copy()
        returned, rewards, dones, infos = vec.step(np.array([2]))
        self.assertTrue(dones[0])
        self.assertAlmostEqual(rewards[0], 0.985)
        np.testing.assert_array_equal(infos[0]["terminal_observation"], observation(0.9))
        self.assertFalse(np.array_equal(returned, infos[0]["terminal_observation"][None]))
        self.assertFalse(np.array_equal(reset, returned))
        self.assertEqual(factory.ledger, {
            "prefixUpdates": 144, "prefixExchanges": 48, "macroUpdates": 12,
        })
        self.assertEqual(factory.children[0].close_calls, 1)
        self.assertEqual(vec.reset_infos[0]["runEpisodeId"], 1)
        vec.close()

    def test_dummy_vec_failed_autoreset_raises_without_returning_a_sample(self):
        factory = Factory(child_options={1: {"reset_error": RuntimeError("autoreset")}})
        vec = DummyVecEnv([lambda: AlternatingOwnedBombTaskEnv(factory)])
        vec.reset()
        returned_samples = 0
        with self.assertRaises(RuntimeError):
            vec.step(np.array([1]))
            returned_samples += 1
        self.assertEqual(returned_samples, 0)
        self.assertEqual(factory.ledger["prefixUpdates"], 144)
        self.assertEqual(factory.ledger["prefixExchanges"], 48)
        self.assertEqual(factory.children[0].close_calls, 1)
        self.assertEqual(factory.children[1].close_calls, 1)
        with self.assertRaises(RuntimeError):
            vec.envs[0].reset()
        vec.close()


if __name__ == "__main__":
    unittest.main()
