from __future__ import annotations

import hashlib
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import gymnasium as gym
import numpy as np
from stable_baselines3.common.vec_env import DummyVecEnv

from cpu_learning.budget import PilotBudget
from cpu_learning.pilot_collection import PilotCollection


def trace(count: int) -> list[dict]:
    return [{"elapsedUpdates": 3} for _ in range(count)]


class NativeLedger:
    def __init__(self):
        self.reservations = 0
        self.exchanges = 0
        self.updates = 0

    def record(self, reservations: int, exchanges: int, updates: int) -> None:
        self.reservations += reservations
        self.exchanges += exchanges
        self.updates += updates

    def accounting(self):
        return {
            "reservations": self.reservations,
            "primitiveExchanges": self.exchanges,
            "nativeRunningUpdates": self.updates,
        }


class ScriptedTask(gym.Env):
    metadata = {"render_modes": []}

    def __init__(self, *, only_east=False, reset_failure=None):
        self.observation_space = gym.spaces.Box(-1.0, 1.0, (3177,), dtype=np.float32)
        self.action_space = gym.spaces.Discrete(25)
        self.only_east = only_east
        self.reset_failure = reset_failure
        self.reset_count = 0
        self.step_count = 0
        self.prelude = "east-bomb"
        self.closed = False
        self.ledger = None
        self.run_id_override = None
        self.terminal_observation = None

    def reset(self, *, seed=None, options=None):
        super().reset(seed=seed)
        self.reset_count += 1
        if self.reset_count == self.reset_failure:
            self.ledger.record(3, 2, 6)
            raise RuntimeError("scripted autoreset failure")
        self.ledger.record(24, 24, 72)
        self.prelude = "east-bomb" if self.only_east or self.reset_count % 2 else "south-bomb"
        observation = np.full(3177, self.reset_count / 1000, dtype=np.float32)
        return observation, {"publicTrace": trace(24)}

    def step(self, action):
        self.step_count += 1
        self.ledger.record(4, 4, 12)
        observation = np.full(3177, self.step_count / 1000, dtype=np.float32) \
            if self.terminal_observation is None else self.terminal_observation
        info = {
            "objectiveId": "owned-bomb-survival-v1",
            "preludeId": self.prelude,
            "taskTerminated": True,
            "taskSucceeded": True,
            "taskOutcome": "success",
            "rawTaskReward": 1.0,
            "nativeTerminated": False,
            "nativeTruncated": False,
            "runEpisodeId": self.step_count - 1,
            "publicTrace": trace(4),
        }
        if self.run_id_override == "missing":
            info.pop("runEpisodeId")
        elif self.run_id_override is not None:
            info["runEpisodeId"] = self.run_id_override
        return observation, 0.985074875, True, False, info

    def close(self):
        self.closed = True


class HookHandle:
    def __init__(self, remove):
        self._remove = remove

    def remove(self):
        self._remove()


class FakeOptimizer:
    def __init__(self):
        self.before = []
        self.after = []
        self.fail_inside = False
        self.fail_post_registration = False

    def register_step_pre_hook(self, hook):
        self.before.append(hook)
        return HookHandle(lambda: self.before.remove(hook))

    def register_step_post_hook(self, hook):
        if self.fail_post_registration:
            raise RuntimeError("post-hook registration failed")
        self.after.append(hook)
        return HookHandle(lambda: self.after.remove(hook))

    def step(self):
        for hook in tuple(self.before):
            hook(self, (), {})
        if self.fail_inside:
            raise RuntimeError("optimizer interrupted")
        for hook in tuple(self.after):
            hook(self, (), {})


def make_collection(*, task=None, train_call=None, progress=None):
    child = ScriptedTask() if task is None else task
    ledger = NativeLedger()
    child.ledger = ledger
    budget = PilotBudget(seconds=120, max_samples=8192)
    collection = PilotCollection(
        DummyVecEnv([lambda: child]), budget, ledger.accounting,
        train_call=train_call, on_progress=progress,
    )
    return collection, child


class PilotCollectionTests(unittest.TestCase):
    def test_pinned_collector_delivers_full_rollout_and_exact_exposures(self):
        collection, child = make_collection()
        self.assertEqual(child.reset_count, 0)
        self.assertIsInstance(
            collection.predict(np.zeros(3177, dtype=np.float32)), int
        )
        self.assertEqual(child.reset_count, 0)

        report = collection.collect_rollout()

        self.assertIsNone(report["failure"])
        self.assertEqual(report["counters"]["rolloutsCompleted"], 1)
        self.assertEqual(report["counters"]["macroSelections"], 64)
        self.assertEqual(report["counters"]["transitionsDelivered"], 64)
        self.assertEqual(report["counters"]["bufferAdditions"], 64)
        self.assertEqual(report["positiveExposure"], {
            "east-bomb": 32, "south-bomb": 32,
        })
        self.assertEqual(report["counters"]["reservationAttempts"], 1816)
        self.assertEqual(report["counters"]["successfulPrimitiveExchanges"], 1816)
        self.assertEqual(report["counters"]["actualNativeUpdates"], 5448)
        self.assertEqual(len(report["successfulTerminals"]), 64)
        self.assertTrue(all(
            len(row["terminalObservationSha256"]) == 64
            for row in report["successfulTerminals"]
        ))
        expected_first = hashlib.sha256(
            np.full(3177, 0.001, dtype=np.float32).tobytes()
        ).hexdigest()
        self.assertEqual(
            report["successfulTerminals"][0]["terminalObservationSha256"],
            expected_first,
        )
        self.assertEqual(collection.model.num_timesteps, 64)
        collection.close()
        self.assertTrue(child.closed)

    def test_failed_autoreset_counts_selection_without_delivered_transition(self):
        collection, child = make_collection(task=ScriptedTask(reset_failure=2))

        report = collection.collect_rollout()

        self.assertIn("scripted autoreset failure", report["failure"])
        self.assertEqual(report["counters"]["macroSelections"], 1)
        self.assertEqual(report["counters"]["transitionsDelivered"], 0)
        self.assertEqual(report["counters"]["bufferAdditions"], 0)
        self.assertEqual(report["positiveExposure"], {
            "east-bomb": 0, "south-bomb": 0,
        })
        self.assertEqual(report["counters"]["reservationAttempts"], 31)
        self.assertEqual(report["counters"]["successfulPrimitiveExchanges"], 30)
        self.assertEqual(report["counters"]["actualNativeUpdates"], 90)
        with self.assertRaises(RuntimeError):
            collection.collect_rollout()
        collection.close()
        self.assertTrue(child.closed)

    def test_positive_exposure_rejects_bad_episode_identity_or_observation(self):
        cases = {
            "missing-id": {"run_id_override": "missing"},
            "negative-id": {"run_id_override": -1},
            "bad-dtype": {"terminal_observation": np.zeros(3177, dtype=np.float64)},
            "not-finite": {"terminal_observation": np.full(3177, np.nan, dtype=np.float32)},
            "out-of-range": {"terminal_observation": np.full(3177, 2, dtype=np.float32)},
        }
        for name, changes in cases.items():
            with self.subTest(name=name):
                task = ScriptedTask()
                for attribute, value in changes.items():
                    setattr(task, attribute, value)
                collection, _ = make_collection(task=task)

                report = collection.collect_rollout()

                self.assertIn("terminal identity or observation is invalid", report["failure"])
                self.assertEqual(report["positiveExposure"], {
                    "east-bomb": 0, "south-bomb": 0,
                })
                self.assertEqual(report["counters"]["macroSelections"], 1)
                self.assertEqual(report["counters"]["transitionsDelivered"], 0)
                collection.close()

        task = ScriptedTask()
        task.run_id_override = 0
        collection, _ = make_collection(task=task)
        report = collection.collect_rollout()
        self.assertIn("terminal identity or observation is invalid", report["failure"])
        self.assertEqual(report["positiveExposure"], {
            "east-bomb": 1, "south-bomb": 0,
        })
        collection.close()

    def test_fake_optimizer_hooks_count_attempts_completions_and_progress(self):
        progress = []
        optimizer = FakeOptimizer()
        calls = []

        def fake_train():
            calls.append("train")
            for _ in range(16):
                optimizer.step()

        collection, _ = make_collection(train_call=fake_train, progress=progress.append)
        collection.model.policy.optimizer = optimizer
        collection.collect_rollout()

        report = collection.optimize_rollout()

        self.assertEqual(calls, ["train"])
        self.assertEqual(report["counters"]["optimizerStepsAttempted"], 16)
        self.assertEqual(report["counters"]["optimizerStepsCompleted"], 16)
        self.assertEqual(report["counters"]["rolloutsOptimized"], 1)
        self.assertEqual(len(progress), 33)
        json.dumps(progress)
        self.assertEqual(optimizer.before, [])
        self.assertEqual(optimizer.after, [])
        collection.close()

    def test_optimizer_interruption_preserves_attempt_without_completion(self):
        optimizer = FakeOptimizer()
        optimizer.fail_inside = True
        collection, _ = make_collection(train_call=optimizer.step)
        collection.model.policy.optimizer = optimizer
        collection.collect_rollout()

        report = collection.optimize_rollout()

        self.assertIn("optimizer interrupted", report["failure"])
        self.assertEqual(report["counters"]["optimizerStepsAttempted"], 1)
        self.assertEqual(report["counters"]["optimizerStepsCompleted"], 0)
        self.assertEqual(report["counters"]["optimizerCallsStarted"], 1)
        self.assertEqual(report["counters"]["optimizerCallsCompleted"], 0)
        self.assertEqual(optimizer.before, [])
        self.assertEqual(optimizer.after, [])
        optimizer.fail_inside = False
        optimizer.step()
        self.assertEqual(collection.report()["counters"]["optimizerStepsAttempted"], 1)
        collection.close()

    def test_optimizer_deadline_guard_prevents_an_attempt_and_removes_hooks(self):
        optimizer = FakeOptimizer()
        collection, _ = make_collection(train_call=optimizer.step)
        collection.model.policy.optimizer = optimizer
        collection.collect_rollout()
        collection.budget.time_available = lambda: False

        report = collection.optimize_rollout()

        self.assertIn("optimizer deadline exhausted", report["failure"])
        self.assertEqual(report["counters"]["optimizerStepsAttempted"], 0)
        self.assertEqual(report["counters"]["optimizerStepsCompleted"], 0)
        self.assertEqual(optimizer.before, [])
        self.assertEqual(optimizer.after, [])
        collection.close()

    def test_per_rollout_optimizer_ceiling_stops_before_step_seventeen(self):
        optimizer = FakeOptimizer()

        def excessive_train():
            for _ in range(17):
                optimizer.step()

        collection, _ = make_collection(train_call=excessive_train)
        collection.model.policy.optimizer = optimizer
        collection.collect_rollout()

        report = collection.optimize_rollout()

        self.assertIn("per-rollout optimizer-step limit", report["failure"])
        self.assertEqual(report["counters"]["optimizerStepsAttempted"], 16)
        self.assertEqual(report["counters"]["optimizerStepsCompleted"], 16)
        self.assertEqual(report["counters"]["optimizerCallsCompleted"], 0)
        self.assertEqual(optimizer.before, [])
        self.assertEqual(optimizer.after, [])
        collection.close()

    def test_failed_post_hook_registration_removes_pre_hook(self):
        optimizer = FakeOptimizer()
        optimizer.fail_post_registration = True
        collection, _ = make_collection(train_call=optimizer.step)
        collection.model.policy.optimizer = optimizer
        collection.collect_rollout()

        report = collection.optimize_rollout()

        self.assertIn("post-hook registration failed", report["failure"])
        self.assertEqual(report["counters"]["optimizerStepsAttempted"], 0)
        self.assertEqual(optimizer.before, [])
        self.assertEqual(optimizer.after, [])
        collection.close()

    def test_progress_failure_stops_collection_with_partial_report(self):
        def fail_progress(_report):
            raise OSError("progress disk unavailable")

        collection, _ = make_collection(progress=fail_progress)

        report = collection.collect_rollout()

        self.assertIn("progress persistence failed", report["failure"])
        self.assertEqual(report["counters"]["rolloutsCompleted"], 1)
        self.assertEqual(report["counters"]["bufferAdditions"], 64)
        self.assertIsNone(collection.on_progress)
        collection.close()

    def test_checkpoint_is_suppressed_for_incomplete_or_open_collection(self):
        collection, _ = make_collection()
        with tempfile.TemporaryDirectory() as directory:
            checkpoint = Path(directory) / "candidate.zip"
            with self.assertRaisesRegex(RuntimeError, "close"):
                collection.write_checkpoint(checkpoint)
            collection.close()
            with self.assertRaisesRegex(RuntimeError, "incomplete"):
                collection.write_checkpoint(checkpoint)
            self.assertFalse(checkpoint.exists())

    def test_valid_orderly_stop_can_stage_candidate_after_close(self):
        optimizer = FakeOptimizer()
        progress = []

        def fake_train():
            for _ in range(16):
                optimizer.step()

        collection, _ = make_collection(
            task=ScriptedTask(only_east=True), train_call=fake_train,
            progress=progress.append,
        )
        collection.model.policy.optimizer = optimizer
        report = collection.run()
        self.assertTrue(report["complete"])
        self.assertEqual(report["status"], "orderlyExposureStop")
        self.assertEqual(report["counters"]["rolloutsCompleted"], 2)
        self.assertEqual(report["counters"]["bufferAdditions"], 128)
        self.assertEqual(report["counters"]["optimizerCallsStarted"], 1)
        self.assertEqual(report["counters"]["optimizerCallsCompleted"], 1)
        self.assertEqual(report["counters"]["optimizerStepsAttempted"], 16)
        self.assertEqual(report["counters"]["optimizerStepsCompleted"], 16)
        self.assertEqual(progress[-1], report)
        self.assertEqual(len(progress), 34)
        collection.close()

        with tempfile.TemporaryDirectory() as directory:
            checkpoint = Path(directory) / "candidate.zip"
            sidecar = checkpoint.with_suffix(".zip.metadata.json")
            with patch(
                "cpu_learning.pilot_collection.save_program_policy",
                return_value=sidecar,
            ) as save:
                self.assertEqual(collection.write_checkpoint(checkpoint), sidecar)
                save.assert_called_once_with(collection.model, checkpoint)
