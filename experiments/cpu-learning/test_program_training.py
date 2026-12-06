from __future__ import annotations

from numbers import Integral
import unittest

import gymnasium as gym
import numpy as np
from stable_baselines3.common.callbacks import BaseCallback
from stable_baselines3.common.vec_env import DummyVecEnv

from cpu_learning.control import BudgetStop
from cpu_learning.environment import FEATURE_SIZE, ProtocolError
from cpu_learning.program_environment import PrimitiveRecord, ProgramStep
from cpu_learning.program_policy import build_program_policy
from cpu_learning.program_training import HISTORY_ID, HISTORY_SIZE, ProgramTrainingEnv


def fair(value: float) -> np.ndarray:
    observation = np.zeros(FEATURE_SIZE, dtype=np.float32)
    observation[0] = value
    return observation


def record(
    action: int,
    value: float,
    running_updates: int,
    *,
    reward: float = 0.0,
    terminated: bool = False,
    truncated: bool = False,
    elapsed_updates: int = 3,
) -> PrimitiveRecord:
    return PrimitiveRecord(
        action=action,
        observation=fair(value),
        reward=reward,
        terminated=terminated,
        truncated=truncated,
        running_updates=running_updates,
        physical_tick=100 + running_updates,
        elapsed_updates=elapsed_updates,
    )


class FakeProgramEnvironment:
    def __init__(
        self,
        *,
        terminal_position: int | None = None,
        partial_truncation: bool = False,
        fail_after_primitive: int | None = None,
        failure: Exception | None = None,
        update_cap: int = 10_800,
        reset_running_updates: int = 0,
    ) -> None:
        self.inner_env = type("PrimitiveConfig", (), {"update_cap": update_cap})()
        self.terminal_position = terminal_position
        self.partial_truncation = partial_truncation
        self.fail_after_primitive = fail_after_primitive
        self.failure = failure or ProtocolError("program failed")
        self.reset_running_updates = reset_running_updates
        self.running_updates = 0
        self.step_calls: list[int] = []
        self.reset_calls = 0
        self.close_calls = 0

    def reset(self, **kwargs):
        self.reset_calls += 1
        self.running_updates = 0
        return fair(0), {
            "runningUpdates": self.reset_running_updates,
            "privateOpponentIntent": 17,
            "physicalTick": 100,
        }

    def step(self, program_id: int) -> ProgramStep:
        self.step_calls.append(program_id)
        if self.fail_after_primitive is not None:
            self.running_updates += self.fail_after_primitive * 3
            raise self.failure

        if self.partial_truncation:
            self.running_updates += 3
            primitive = record(1, 1, self.running_updates, truncated=True)
            return ProgramStep(
                primitive.observation.copy(), 0.0, False, True, 3, False, (primitive,)
            )

        primitives = []
        count = self.terminal_position or 4
        for index in range(1, count + 1):
            self.running_updates += 3
            ending = self.terminal_position == index
            primitives.append(record(
                index,
                self.running_updates / 10_800,
                self.running_updates,
                reward=1.0 if ending else 0.0,
                terminated=ending,
            ))
        truncated = self.terminal_position is None and self.running_updates == 10_800
        if truncated:
            last = primitives[-1]
            primitives[-1] = record(
                last.action,
                self.running_updates / 10_800,
                self.running_updates,
                truncated=True,
            )
        last = primitives[-1]
        return ProgramStep(
            last.observation.copy(),
            last.reward,
            last.terminated,
            last.truncated,
            sum(item.elapsed_updates for item in primitives),
            len(primitives) == 4,
            tuple(primitives),
        )

    def close(self):
        self.close_calls += 1


class KeepCollecting(BaseCallback):
    def _on_step(self) -> bool:
        return True


class ProgramTrainingTests(unittest.TestCase):
    def test_reset_builds_only_macro_boundary_history_and_clears_program_request(self):
        inner = FakeProgramEnvironment()
        env = ProgramTrainingEnv(inner)

        observation, info = env.reset(seed=8)

        self.assertEqual(HISTORY_ID, "program12-history-v1")
        self.assertEqual(HISTORY_SIZE, 3177)
        self.assertEqual(observation.shape, (HISTORY_SIZE,))
        np.testing.assert_array_equal(observation[:FEATURE_SIZE], fair(0))
        np.testing.assert_array_equal(
            observation[FEATURE_SIZE:2 * FEATURE_SIZE], fair(0)
        )
        np.testing.assert_array_equal(observation[-25:], np.zeros(25))
        self.assertEqual(
            info,
            {"actionSpaceId": "program12-v1", "historyId": HISTORY_ID},
        )
        self.assertNotIn("privateOpponentIntent", info)

    def test_program_actions_accept_integral_scalars_and_reject_invalid_values_pre_dispatch(self):
        inner = FakeProgramEnvironment()
        env = ProgramTrainingEnv(inner)
        env.reset()

        observation, _, _, _, _ = env.step(np.int64(24))
        self.assertEqual(inner.step_calls, [24])
        self.assertEqual(observation[-1], 1)
        for action in (True, False, -1, 25, 1.0, "1", np.array(1)):
            with self.subTest(action=action):
                with self.assertRaises(ValueError):
                    env.step(action)
        self.assertEqual(inner.step_calls, [24])

    def test_terminal_reward_uses_each_primitive_preceding_elapsed_offset(self):
        for position in range(1, 5):
            with self.subTest(position=position):
                inner = FakeProgramEnvironment(terminal_position=position)
                env = ProgramTrainingEnv(inner)
                env.reset()

                observation, reward, terminated, truncated, info = env.step(3)

                self.assertAlmostEqual(reward, 0.995 ** (position - 1))
                self.assertTrue(terminated)
                self.assertFalse(truncated)
                self.assertEqual(info["rawTerminalOutcome"], 1.0)
                self.assertEqual(info["elapsedUpdates"], position * 3)
                self.assertEqual(info["primitiveCount"], position)
                self.assertNotIn("primitives", info)
                self.assertEqual(observation[-22], 1)

    def test_partial_truncation_is_rejected_closed_and_never_becomes_a_sample(self):
        inner = FakeProgramEnvironment(partial_truncation=True)
        env = ProgramTrainingEnv(inner)
        env.reset()

        with self.assertRaises(ProtocolError):
            env.step(0)
        with self.assertRaises(RuntimeError):
            env.reset()

        self.assertEqual(inner.step_calls, [0])
        self.assertEqual(inner.close_calls, 1)

    def test_mid_program_failures_propagate_without_a_macro_transition(self):
        for position in range(1, 5):
            for failure in (ProtocolError("bad clock"), BudgetStop("budget exhausted")):
                with self.subTest(position=position, failure=type(failure).__name__):
                    inner = FakeProgramEnvironment(
                        fail_after_primitive=position,
                        failure=failure,
                    )
                    env = ProgramTrainingEnv(inner)
                    env.reset()

                    with self.assertRaises(type(failure)):
                        env.step(7)

                    self.assertEqual(inner.step_calls, [7])
                    self.assertEqual(inner.close_calls, 1)
                    with self.assertRaises(RuntimeError):
                        env.step(7)

    def test_full_cap_truncation_preserves_terminal_history_before_vec_autoreset(self):
        inner = FakeProgramEnvironment()
        vec = DummyVecEnv([lambda: ProgramTrainingEnv(inner)])
        reset_observation = vec.reset().copy()

        for _ in range(899):
            _, _, dones, _ = vec.step(np.array([1]))
            self.assertFalse(dones[0])
        autoreset_observation, rewards, dones, infos = vec.step(np.array([1]))

        self.assertTrue(dones[0])
        self.assertEqual(rewards[0], 0.0)
        terminal = infos[0]["terminal_observation"]
        self.assertEqual(terminal.shape, (HISTORY_SIZE,))
        self.assertAlmostEqual(terminal[0], 899 / 900)
        self.assertEqual(terminal[FEATURE_SIZE], 1)
        self.assertEqual(terminal[-24], 1)
        np.testing.assert_array_equal(autoreset_observation, reset_observation)
        self.assertEqual(infos[0]["elapsedUpdates"], 12)
        self.assertTrue(infos[0]["TimeLimit.truncated"])
        vec.close()

    def test_collect_rollouts_fills_maintained_buffer_without_optimizer_steps(self):
        env = ProgramTrainingEnv(FakeProgramEnvironment())
        model = build_program_policy(env, seed=13)
        _, callback = model._setup_learn(
            total_timesteps=model.n_steps,
            callback=KeepCollecting(),
            reset_num_timesteps=True,
            tb_log_name="program12-test",
            progress_bar=False,
        )
        optimizer_state_before = dict(model.policy.optimizer.state)

        collected = model.collect_rollouts(
            model.env,
            callback,
            model.rollout_buffer,
            n_rollout_steps=model.n_steps,
        )

        self.assertTrue(collected)
        self.assertTrue(model.rollout_buffer.full)
        self.assertEqual(model.rollout_buffer.buffer_size, 64)
        self.assertEqual(model.num_timesteps, 64)
        self.assertEqual(model._n_updates, 0)
        self.assertEqual(dict(model.policy.optimizer.state), optimizer_state_before)
        model.env.close()

    def test_actual_primitive_cap_is_aligned_and_reset_starts_at_zero(self):
        for update_cap in (1, 10_799, True, None):
            with self.subTest(update_cap=update_cap):
                with self.assertRaises(ValueError):
                    ProgramTrainingEnv(FakeProgramEnvironment(update_cap=update_cap))

        inner = FakeProgramEnvironment(reset_running_updates=1)
        env = ProgramTrainingEnv(inner)
        with self.assertRaises(ProtocolError):
            env.reset()
        self.assertEqual(inner.close_calls, 1)


if __name__ == "__main__":
    unittest.main()
