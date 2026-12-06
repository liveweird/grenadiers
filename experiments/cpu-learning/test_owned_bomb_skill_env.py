from __future__ import annotations

from types import SimpleNamespace
import unittest

import numpy as np

from cpu_learning.environment import FEATURE_SIZE, ProtocolError
from cpu_learning.owned_bomb_skill_env import (
    OBJECTIVE_ID,
    PRELUDE_PROGRAMS,
    OwnedBombSkillEnv,
)
from cpu_learning.program_environment import PROGRAM_ACTIONS, PrimitiveRecord, ProgramStep


OWN_CELL = 1 * 15 + 1
OWN_PLANE = 975
OWN_COUNT = 1574
OWN_X = 1560
OWN_Y = 1561
BOMB_PLANE = 2 * 195


def public_frame(
    *,
    bombs: int = 0,
    alive: bool = True,
    x: int = 1536,
    y: int = 1536,
    adjacent: tuple[int, int] | None = None,
) -> np.ndarray:
    frame = np.zeros(FEATURE_SIZE, dtype=np.float32)
    if alive:
        frame[OWN_PLANE + OWN_CELL] = 1
    frame[OWN_COUNT] = bombs / 8
    frame[OWN_X] = x / (15 * 1024)
    frame[OWN_Y] = y / (13 * 1024)
    if adjacent is not None:
        column, row = adjacent
        frame[BOMB_PLANE + row * 15 + column] = 1
    return frame


class FakeProgramEnvironment:
    def __init__(
        self,
        prelude_id: str,
        *,
        update_cap: int = 10_800,
        fail_at: int | None = None,
    ) -> None:
        self.inner_env = SimpleNamespace(update_cap=update_cap)
        self.expected = PRELUDE_PROGRAMS[prelude_id]
        self.adjacent = (2, 1) if prelude_id == "east-bomb" else (1, 2)
        self.fail_at = fail_at
        self.running_updates = 0
        self.physical_tick = 180
        self.program_calls: list[int] = []
        self.reset_calls = 0
        self.finalized_by_reset = 0
        self.close_calls = 0
        self.active = False
        self.next_ending: tuple[str, float, int] | None = None
        self.truncate_at_cap = False

    def reset(self, **kwargs):
        if self.active:
            self.finalized_by_reset += 1
        self.active = True
        self.running_updates = 0
        self.physical_tick += 1
        self.program_calls.clear()
        self.reset_calls += 1
        return public_frame(), {
            "runningUpdates": 0,
            "physicalTick": self.physical_tick,
            "privateState": "not exported",
        }

    def step(self, program_id: int) -> ProgramStep:
        self.program_calls.append(program_id)
        if self.fail_at == len(self.program_calls):
            raise ProtocolError("scripted program failure")
        records = []
        ending = self.next_ending if len(self.program_calls) > 6 else None
        count = ending[2] if ending else 4
        for index, action in enumerate(PROGRAM_ACTIONS[program_id][:count], start=1):
            self.running_updates += 3
            self.physical_tick += 3
            in_prelude = len(self.program_calls) <= 6
            owned = in_prelude and len(self.program_calls) >= 4
            terminated = bool(ending and index == count and ending[0] == "terminated")
            truncated = bool(ending and index == count and ending[0] == "truncated")
            truncated = truncated or (
                self.truncate_at_cap and self.running_updates == 10_800 and index == 4
            )
            reward = ending[1] if terminated else 0.0
            observation = public_frame(
                bombs=int(owned),
                adjacent=self.adjacent if owned else None,
            )
            records.append(PrimitiveRecord(
                action, observation, reward, terminated, truncated,
                self.running_updates, self.physical_tick, 3,
            ))
            if terminated or truncated:
                self.active = False
                break
        self.next_ending = None
        last = records[-1]
        elapsed = sum(record.elapsed_updates for record in records)
        return ProgramStep(
            last.observation.copy(), last.reward, last.terminated, last.truncated,
            elapsed, len(records) == 4 and elapsed == 12, tuple(records),
        )

    def close(self):
        self.close_calls += 1
        self.active = False


class OwnedBombSkillEnvTests(unittest.TestCase):
    def test_reset_executes_exact_charged_prefix_and_keeps_native_clock(self):
        inner = FakeProgramEnvironment("east-bomb")
        env = OwnedBombSkillEnv(inner, prelude_id="east-bomb")

        observation, info = env.reset(seed=5)

        self.assertEqual(inner.program_calls, [2, 2, 2, 8, 4, 4])
        self.assertEqual(observation.shape, (3177,))
        np.testing.assert_array_equal(observation[:1576], observation[1576:3152])
        np.testing.assert_array_equal(observation[-25:], np.zeros(25))
        self.assertEqual(info["nativeRunningUpdates"], 72)
        self.assertEqual(info["policyElapsedUpdates"], 0)
        self.assertEqual(info["objectiveId"], OBJECTIVE_ID)
        self.assertEqual(info["preludeId"], "east-bomb")
        self.assertEqual(len(info["publicTrace"]), 24)
        self.assertEqual(info["prefixWitness"], {
            "preludeId": "east-bomb",
            "expectedBombCell": [2, 1],
            "actualBombValue": 1.0,
        })
        self.assertEqual(
            [row["runningUpdates"] for row in info["publicTrace"]],
            list(range(3, 73, 3)),
        )
        self.assertNotIn("privateState", info)

    def test_mirrored_prefix_and_public_witness_are_required(self):
        south = FakeProgramEnvironment("south-bomb")
        env = OwnedBombSkillEnv(south, prelude_id="south-bomb")
        _, info = env.reset()
        self.assertEqual(south.program_calls, [3, 3, 3, 5, 1, 1])
        self.assertEqual(info["observerProgress"]["phase"], "owned")

        for mutation in ("pose", "bomb", "dead", "count"):
            with self.subTest(mutation=mutation):
                inner = FakeProgramEnvironment("east-bomb")
                original = inner.step

                def invalid(program_id, original=original, mutation=mutation):
                    result = original(program_id)
                    if len(inner.program_calls) == 6:
                        frame = result.observation.copy()
                        if mutation == "pose":
                            frame[OWN_X] = 0.5
                        elif mutation == "bomb":
                            frame[BOMB_PLANE + 1 * 15 + 2] = 0
                        elif mutation == "dead":
                            frame[OWN_PLANE + OWN_CELL] = 0
                        else:
                            frame[OWN_COUNT] = 0
                        result.primitives[-1].observation[:] = frame
                        result.observation[:] = frame
                    return result

                inner.step = invalid
                invalid_env = OwnedBombSkillEnv(inner, prelude_id="east-bomb")
                with self.assertRaises(ProtocolError):
                    invalid_env.reset()
                self.assertEqual(inner.close_calls, 1)

    def test_missing_bomb_prefix_failure_retains_zero_value_witness_and_trace(self):
        inner = FakeProgramEnvironment("east-bomb")
        original = inner.step

        def missing_bomb(program_id):
            result = original(program_id)
            if len(inner.program_calls) == 6:
                index = BOMB_PLANE + 1 * 15 + 2
                result.observation[index] = 0
                result.primitives[-1].observation[index] = 0
            return result

        inner.step = missing_bomb
        env = OwnedBombSkillEnv(inner, prelude_id="east-bomb")

        with self.assertRaises(ProtocolError):
            env.reset()
        diagnostics = env.failure_diagnostics()

        self.assertEqual(diagnostics["initialPublicFacts"]["runningUpdates"], 0)
        self.assertEqual(len(diagnostics["publicTrace"]), 24)
        self.assertEqual(diagnostics["publicTrace"][-1]["runningUpdates"], 72)
        self.assertEqual(diagnostics["prefixWitness"], {
            "preludeId": "east-bomb",
            "expectedBombCell": [2, 1],
            "actualBombValue": 0.0,
        })

    def test_success_occurs_only_after_full_boundary_and_uses_temporal_reward(self):
        inner = FakeProgramEnvironment("east-bomb")
        env = OwnedBombSkillEnv(inner, prelude_id="east-bomb")
        env.reset()

        for expected_elapsed in (12, 24):
            _, reward, terminated, truncated, info = env.step(0)
            self.assertEqual(reward, 0.0)
            self.assertFalse(terminated or truncated)
            self.assertEqual(info["policyElapsedUpdates"], expected_elapsed)
        observation, reward, terminated, truncated, info = env.step(0)

        self.assertTrue(terminated)
        self.assertFalse(truncated)
        self.assertAlmostEqual(reward, 0.995 ** 3)
        self.assertEqual(info["rawTaskReward"], 1.0)
        self.assertTrue(info["taskSucceeded"])
        self.assertEqual(info["taskOutcome"], "success")
        self.assertFalse(info["nativeTerminated"])
        self.assertIsNone(info["nativeOutcome"])
        self.assertEqual(observation[-25], 1)
        self.assertEqual(len(info["publicTrace"]), 4)

    def test_native_results_stay_distinct_from_task_success(self):
        cases = (
            (-1.0, 2, "nativeLoss", -(0.995 ** 1)),
            (1.0, 3, "interrupted", 0.0),
            (0.0, 4, "interrupted", 0.0),
        )
        for native_reward, position, task_outcome, expected_reward in cases:
            with self.subTest(native_reward=native_reward, position=position):
                inner = FakeProgramEnvironment("east-bomb")
                env = OwnedBombSkillEnv(inner, prelude_id="east-bomb")
                env.reset()
                inner.next_ending = ("terminated", native_reward, position)

                _, reward, terminated, truncated, info = env.step(0)

                self.assertTrue(terminated)
                self.assertFalse(truncated)
                self.assertAlmostEqual(reward, expected_reward)
                self.assertFalse(info["taskSucceeded"])
                self.assertEqual(info["taskOutcome"], task_outcome)
                self.assertEqual(
                    info["nativeOutcome"],
                    "loss" if native_reward < 0 else "win" if native_reward > 0 else "draw",
                )

    def test_only_full_native_cap_truncation_is_censored_without_task_reward(self):
        inner = FakeProgramEnvironment("south-bomb")
        env = OwnedBombSkillEnv(inner, prelude_id="south-bomb")
        env.reset()
        inner.next_ending = ("truncated", 0.0, 2)

        with self.assertRaises(ProtocolError):
            env.step(0)
        self.assertEqual(inner.close_calls, 1)

        inner = FakeProgramEnvironment("south-bomb")
        inner.truncate_at_cap = True
        env = OwnedBombSkillEnv(inner, prelude_id="south-bomb")
        env.reset()
        for _ in range(893):
            _, _, terminated, truncated, _ = env.step(5)
            self.assertFalse(terminated or truncated)

        _, reward, terminated, truncated, info = env.step(5)

        self.assertEqual(reward, 0.0)
        self.assertFalse(terminated)
        self.assertTrue(truncated)
        self.assertEqual(info["taskOutcome"], "censored")
        self.assertIsNone(info["nativeOutcome"])
        self.assertEqual(info["nativeRunningUpdates"], 10_800)
        self.assertEqual(info["policyElapsedUpdates"], 10_728)

    def test_next_reset_finalizes_unfinished_native_prefix_and_starts_new_generation(self):
        inner = FakeProgramEnvironment("east-bomb")
        env = OwnedBombSkillEnv(inner, prelude_id="east-bomb")
        _, first = env.reset()
        for _ in range(3):
            result = env.step(0)
        self.assertTrue(result[2])

        _, second = env.reset()

        self.assertEqual(inner.finalized_by_reset, 1)
        self.assertEqual(inner.reset_calls, 2)
        self.assertEqual(second["generation"], first["generation"] + 1)
        self.assertEqual(second["nativeRunningUpdates"], 72)

    def test_invalid_prefix_cap_or_prelude_failure_closes_and_poisons(self):
        invalid = FakeProgramEnvironment("east-bomb")
        with self.assertRaises(ValueError):
            OwnedBombSkillEnv(invalid, prelude_id="unsupported")
        self.assertEqual(invalid.close_calls, 1)
        with self.assertRaises(ValueError):
            OwnedBombSkillEnv(
                FakeProgramEnvironment("east-bomb", update_cap=1200),
                prelude_id="east-bomb",
            )

        failing = FakeProgramEnvironment("east-bomb", fail_at=3)
        env = OwnedBombSkillEnv(failing, prelude_id="east-bomb")
        with self.assertRaises(ProtocolError):
            env.reset()
        self.assertEqual(failing.close_calls, 1)
        with self.assertRaises(RuntimeError):
            env.reset()

        policy_failure = FakeProgramEnvironment("east-bomb", fail_at=7)
        env = OwnedBombSkillEnv(policy_failure, prelude_id="east-bomb")
        env.reset()
        with self.assertRaises(ProtocolError):
            env.step(0)
        self.assertEqual(policy_failure.close_calls, 1)
        with self.assertRaises(RuntimeError):
            env.step(0)

    def test_invalid_program_actions_fail_before_dispatch(self):
        inner = FakeProgramEnvironment("east-bomb")
        env = OwnedBombSkillEnv(inner, prelude_id="east-bomb")
        env.reset()
        calls = list(inner.program_calls)
        for action in (True, -1, 25, 1.0, "1", np.array(1)):
            with self.subTest(action=action):
                with self.assertRaises(ValueError):
                    env.step(action)
        self.assertEqual(inner.program_calls, calls)


if __name__ == "__main__":
    unittest.main()
