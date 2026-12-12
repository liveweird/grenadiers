"""Verify whole-pilot phase order and checkpoint suppression with fake learners."""
from __future__ import annotations

from pathlib import Path
import tempfile
import unittest
from unittest.mock import Mock, patch

from cpu_learning.budget import PilotBudget
from cpu_learning.pilot_report import verify_worker_report
from cpu_learning.pilot_run import PHASE_COUNTERS, PRELUDES, assemble_native_pilot, run_phases


SCOPE = {
    "policySeed": 1001, "preludeUpdates": 72,
    "policy": {"rollout": {"nSteps": 64, "batchSize": 16, "nEpochs": 4}},
    "taskReward": {"success": 1.0, "nativeLoss": -1.0, "other": 0.0, "successShaped": 0.995 ** 3},
    "limits": {"evaluationUpdates": 360, "rollouts": 8, "deliveredTransitions": 512,
               "optimizerSteps": 128, "primitiveReservations": 8192},
}


class PilotPhaseTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.staging = Path(temporary.name) / "staged"
        self.budget = PilotBudget(seconds=120, max_samples=8192)
        self.learner = Mock()
        self.events = []
        self.native = dict.fromkeys(PHASE_COUNTERS[2:], 0)
        self.native.update(childrenStarted=0, childrenFinalized=0, allChildrenFinalized=True)
        self.learner.predict.return_value = 0
        self.learner.run.side_effect = self.collect
        self.learner.report.side_effect = self.collection_report
        self.learner.close.side_effect = lambda: self.events.append("close")
        self.learner.write_checkpoint.side_effect = lambda path: self.events.append("stage")

    def reserve(self, count):
        for _ in range(count):
            self.budget.record_sample()

    def collect(self):
        self.events.append("collect")
        self.reserve(536)  # 24 prefix reservations and 128 full four-primitive programs.
        self.native.update(reservations=536, primitiveExchanges=536, nativeRunningUpdates=1608,
                           childrenStarted=1, childrenFinalized=1)

    def collection_report(self):
        return {
            "complete": True, "status": "orderlyExposureStop", "failure": None,
            "policySeed": 1001, "positiveExposure": dict.fromkeys(PRELUDES, 0),
            "successfulTerminals": [],
            "counters": {
                "rolloutsCompleted": 2, "rolloutsOptimized": 1,
                "macroSelections": 128, "transitionsDelivered": 128, "bufferAdditions": 128,
                "reservationAttempts": 536, "successfulPrimitiveExchanges": 536,
                "actualNativeUpdates": 1608, "optimizerCallsStarted": 1,
                "optimizerCallsCompleted": 1, "optimizerStepsAttempted": 16,
                "optimizerStepsCompleted": 16,
            },
        }

    def evaluate(self, status, outcomes):
        def phase(predict):
            self.events.append(status)
            predict("fake-observation")
            runs = []
            for name, result in zip(PRELUDES, outcomes, strict=True):
                updates = 360 if result is None else 252
                self.reserve(updates // 3)
                macro = (updates - 72) // 12
                task_outcome, raw_reward, reward = {
                    True: ("success", 1.0, 0.995 ** 3),
                    False: ("nativeLoss", -1.0, -1.0),
                    None: (None, 0.0, 0.0),
                }[result]
                runs.append({
                    "preludeId": name, "nativeFinalized": True, "censored": result is None,
                    "nativeFinalization": {"closed": True, "broken": False, "returncode": 0},
                    "status": "censored" if result is None else "completed",
                    "taskTerminated": result is not None, "taskSucceeded": result is True,
                    "taskOutcome": task_outcome, "rawTaskReward": raw_reward, "reward": reward,
                    "nativeOutcome": "loss" if result is False else None,
                    "nativeTerminated": result is False, "nativeTruncated": False,
                    "reservations": updates // 3, "primitiveExchanges": updates // 3,
                    "nativeRunningUpdates": updates, "deliveredTransitions": macro,
                    "macroSelections": macro,
                })
            totals = {key: sum(run[key] for run in runs) for key in PHASE_COUNTERS}
            totals.update(childrenStarted=2, childrenFinalized=2, allChildrenFinalized=True)
            return {"complete": True, "runs": runs, "accounting": totals, "failures": []}
        return phase

    def run_pilot(self, baseline, post):
        evaluations = iter((self.evaluate("baseline", baseline), self.evaluate("post", post)))
        return run_phases(self.learner, lambda predict: next(evaluations)(predict),
                          lambda: self.native, self.budget, self.staging)

    def test_positive_after_orderly_stop_only_stages_after_clean_post_evaluation(self):
        result = self.run_pilot((False, True), (True, True))
        self.assertEqual(self.events, ["baseline", "collect", "close", "post", "stage"])
        self.assertEqual(result["status"], "positive")
        self.assertEqual(result["accounting"]["budgetSamples"], 872)
        self.assertTrue(result["checkpointStaged"])
        result["manifestSha256"] = "bound"
        self.assertEqual(verify_worker_report(result, "bound", SCOPE), "positive")
        result["collection"]["counters"]["optimizerStepsCompleted"] = 15
        with self.assertRaisesRegex(ValueError, "counters"):
            verify_worker_report(result, "bound", SCOPE)

    def test_saturated_baseline_stops_before_collection(self):
        result = self.run_pilot((True, True), (False, False))
        self.assertEqual(result["status"], "baselineSaturated")
        self.assertEqual(self.events, ["baseline", "close"])
        self.learner.write_checkpoint.assert_not_called()

    def test_censored_baseline_stops_before_collection(self):
        result = self.run_pilot((None, False), (True, True))
        self.assertEqual(result["status"], "baselineCensored")
        self.assertEqual(self.events, ["baseline", "close"])
        self.learner.write_checkpoint.assert_not_called()

    def test_post_censoring_suppresses_checkpoint(self):
        result = self.run_pilot((False, True), (True, None))
        self.assertEqual(result["status"], "noSignal")
        self.assertEqual(self.events, ["baseline", "collect", "close", "post"])
        self.learner.write_checkpoint.assert_not_called()

    def test_training_close_failure_suppresses_post_evaluation_and_checkpoint(self):
        self.learner.close.side_effect = RuntimeError("native replay failure")
        result = self.run_pilot((False, True), (True, True))
        self.assertFalse(result["complete"])
        self.assertEqual(result["accounting"]["budgetSamples"], 704)
        self.assertEqual(self.events, ["baseline", "collect"])
        self.assertIn("native replay failure", result["failures"][0])
        self.learner.write_checkpoint.assert_not_called()

    def test_receipt_rejects_malformed_positive_exposure(self):
        result = self.run_pilot((False, True), (True, True))
        result["manifestSha256"] = "bound"
        result["collection"]["positiveExposure"]["east-bomb"] = 1
        result["collection"]["successfulTerminals"].append({
            "preludeId": "east-bomb", "runEpisodeId": 0, "terminalObservationSha256": None,
        })
        with self.assertRaisesRegex(ValueError, "observation evidence"):
            verify_worker_report(result, "bound", SCOPE)

    def test_native_assembly_is_deferred_and_shares_the_training_ledger(self):
        with patch("cpu_learning.native_task_factory.NativeOwnedBombTaskFactory") as factory:
            training = factory.return_value
            training.accounting.return_value = self.native
            binary, source = Path("engine"), Path("provenance")
            learner, _, accounting = assemble_native_pilot(binary, source, self.budget)
            self.addCleanup(learner.close)
            factory.assert_called_once_with(binary, source, self.budget)
            factory.for_development.assert_called_once_with(binary, source, self.budget)
            self.assertEqual(accounting(), self.native)
            self.assertEqual(learner.report()["counters"]["reservationAttempts"], 0)
            training.assert_not_called()
            factory.for_development.return_value.assert_not_called()
