from __future__ import annotations

from types import SimpleNamespace
import unittest

import numpy as np

from cpu_learning.control import BudgetStop
from cpu_learning.pilot_evaluation import evaluate_preludes


def observation(value: float = 0.0) -> np.ndarray:
    return np.full(3177, value, dtype=np.float32)


class FakeEvidence:
    def __init__(self) -> None:
        self.decisions = 0
        self.physics_updates = 0
        self.resets = 0

    def summary(self):
        return {
            "decisions": self.decisions,
            "physicsUpdates": self.physics_updates,
            "resets": self.resets,
            "wins": 0,
            "losses": 0,
            "draws": 0,
            "censored": 0,
            "bombRequests": 1,
        }


class FakeSkill:
    def __init__(self, prelude_id: str, plan: dict) -> None:
        self.prelude_id = prelude_id
        self.plan = plan
        self.evidence = FakeEvidence()
        self.budgeted = SimpleNamespace(reserved=0, env=self.evidence)
        self.program_env = SimpleNamespace(inner_env=self.budgeted)
        self.steps = 0
        self.updates = 0

    def reset(self):
        if self.plan.get("reset_error"):
            raise RuntimeError("reset failed")
        self.budgeted.reserved += 24
        self.evidence.decisions += 24
        self.evidence.physics_updates += 72
        self.evidence.resets = 1
        self.updates = 72
        return observation(), self._info()

    def step(self, action: int):
        self.budgeted.reserved += self.plan.get("failed_reservations", 0)
        if self.plan.get("step_error"):
            error = self.plan["step_error"]
            raise error("step failed")
        self.steps += 1
        self.budgeted.reserved += 4
        self.evidence.decisions += 4
        self.evidence.physics_updates += 12
        self.updates += 12
        ending = self.steps >= self.plan.get("steps", 10_000)
        successful = ending and self.plan.get("success", True)
        info = self._info(
            task_terminated=ending,
            task_succeeded=successful,
            task_outcome=("success" if successful else "nativeLoss") if ending else None,
            raw_task_reward=1.0 if successful else -1.0 if ending else 0.0,
            native_terminated=ending and not successful,
            native_outcome="loss" if ending and not successful else None,
        )
        reward = 0.985074875 if successful else -1.0 if ending else 0.0
        return observation(self.steps / 100), reward, ending, False, info

    def failure_diagnostics(self):
        return {"publicTrace": []}

    def _info(
        self, *, task_terminated=False, task_succeeded=False, task_outcome=None,
        raw_task_reward=0.0, native_terminated=False, native_outcome=None,
    ):
        return {
            "preludeId": self.prelude_id,
            "nativeRunningUpdates": self.updates,
            "policyElapsedUpdates": max(0, self.updates - 72),
            "taskTerminated": task_terminated,
            "taskSucceeded": task_succeeded,
            "taskOutcome": task_outcome,
            "rawTaskReward": raw_task_reward,
            "nativeTerminated": native_terminated,
            "nativeTruncated": False,
            "nativeOutcome": native_outcome,
            "publicTrace": [],
        }


class FakeChild:
    def __init__(self, owner, prelude_id: str, plan: dict) -> None:
        self.owner = owner
        self.env = FakeSkill(prelude_id, plan)
        self._engine = SimpleNamespace(
            closed=False, broken=False, process=SimpleNamespace(returncode=None),
        )
        self.dirty = plan.get("dirty_close", False)

    def close(self):
        self._engine.closed = True
        self._engine.broken = self.dirty
        self._engine.process.returncode = 9 if self.dirty else 0
        self.owner.finalize(self)
        if self.dirty:
            raise RuntimeError("dirty close")


class FakeFactory:
    def __init__(self, plans: list[dict]) -> None:
        self.plans = list(plans)
        self.calls: list[str] = []
        self.active: FakeChild | None = None
        self.totals = {
            "reservations": 0, "primitiveExchanges": 0, "nativeRunningUpdates": 0,
            "childrenStarted": 0, "childrenFinalized": 0,
        }

    def __call__(self, prelude_id: str):
        self.calls.append(prelude_id)
        child = FakeChild(self, prelude_id, self.plans.pop(0))
        self.active = child
        self.totals["childrenStarted"] += 1
        return child

    def finalize(self, child: FakeChild):
        skill = child.env
        self.totals["reservations"] += skill.budgeted.reserved
        self.totals["primitiveExchanges"] += skill.evidence.decisions
        self.totals["nativeRunningUpdates"] += skill.evidence.physics_updates
        self.totals["childrenFinalized"] += int(not child.dirty)
        self.active = None

    def accounting(self):
        values = dict(self.totals)
        if self.active is not None:
            skill = self.active.env
            values["reservations"] += skill.budgeted.reserved
            values["primitiveExchanges"] += skill.evidence.decisions
            values["nativeRunningUpdates"] += skill.evidence.physics_updates
        values["allChildrenFinalized"] = (
            self.active is None
            and values["childrenStarted"] == values["childrenFinalized"]
        )
        return values


class PilotEvaluationTests(unittest.TestCase):
    def test_evaluates_both_mirrors_directly_and_reconciles_every_counter(self):
        factory = FakeFactory([{"steps": 3}, {"steps": 2}])
        seen = []

        def predict(value):
            seen.append(value.copy())
            value[:] = -1
            return 0

        report = evaluate_preludes(factory, predict)

        self.assertTrue(report["complete"])
        self.assertTrue(report["saturated"])
        self.assertEqual(factory.calls, ["east-bomb", "south-bomb"])
        self.assertEqual([run["nativeRunningUpdates"] for run in report["runs"]], [108, 96])
        self.assertEqual([run["macroSelections"] for run in report["runs"]], [3, 2])
        self.assertEqual([len(run["policySteps"]) for run in report["runs"]], [3, 2])
        self.assertTrue(all(run["nativeFinalized"] for run in report["runs"]))
        self.assertEqual(report["accounting"], {
            "reservations": 68, "primitiveExchanges": 68,
            "nativeRunningUpdates": 204, "childrenStarted": 2,
            "childrenFinalized": 2, "macroSelections": 5,
            "deliveredTransitions": 5, "allChildrenFinalized": True,
        })
        self.assertTrue(all(np.all(value >= 0) for value in seen))

    def test_clean_case_limit_is_unresolved_and_still_evaluates_south(self):
        factory = FakeFactory([{}, {"steps": 1}])
        report = evaluate_preludes(factory, lambda _observation: 0)

        self.assertTrue(report["complete"])
        self.assertFalse(report["saturated"])
        first = report["runs"][0]
        self.assertEqual(first["status"], "censored")
        self.assertEqual(first["censorReason"], "caseUpdateLimit")
        self.assertIsNone(first["nativeOutcome"])
        self.assertEqual(first["nativeRunningUpdates"], 360)
        self.assertEqual(first["macroSelections"], 24)
        self.assertEqual(factory.calls, ["east-bomb", "south-bomb"])

    def test_honest_negative_outcome_still_evaluates_the_second_mirror(self):
        report = evaluate_preludes(
            FakeFactory([{"steps": 1, "success": False}, {"steps": 1}]),
            lambda _observation: 0,
        )
        self.assertTrue(report["complete"])
        self.assertFalse(report["saturated"])
        self.assertEqual(report["runs"][0]["taskOutcome"], "nativeLoss")
        self.assertEqual(report["runs"][0]["nativeOutcome"], "loss")

    def test_reused_factory_reports_phase_local_accounting(self):
        factory = FakeFactory([
            {"steps": 1}, {"steps": 1}, {"steps": 2}, {"steps": 3},
        ])
        baseline = evaluate_preludes(factory, lambda _observation: 0)
        post = evaluate_preludes(factory, lambda _observation: 0)

        self.assertEqual(baseline["accounting"]["reservations"], 56)
        self.assertEqual(post["accounting"]["reservations"], 68)
        self.assertEqual(post["accounting"]["childrenStarted"], 2)
        self.assertEqual(post["accounting"]["childrenFinalized"], 2)

    def test_shared_budget_failure_preserves_attempt_and_stops_before_south(self):
        factory = FakeFactory([{
            "step_error": BudgetStop, "failed_reservations": 1,
        }])
        report = evaluate_preludes(factory, lambda _observation: 0)

        self.assertFalse(report["complete"])
        self.assertEqual(factory.calls, ["east-bomb"])
        run = report["runs"][0]
        self.assertEqual(run["censorReason"], "sharedBudget")
        self.assertEqual(run["macroSelections"], 1)
        self.assertEqual(run["deliveredTransitions"], 0)
        self.assertEqual(run["reservations"], 25)
        self.assertIsNone(run["nativeOutcome"])
        self.assertTrue(run["nativeFinalized"])

    def test_protocol_or_finalization_failure_stops_and_remains_visible(self):
        scenarios = (
            {"reset_error": True},
            {"step_error": RuntimeError, "failed_reservations": 1},
            {"steps": 1, "dirty_close": True},
        )
        for plan in scenarios:
            with self.subTest(plan=plan):
                factory = FakeFactory([plan])
                report = evaluate_preludes(factory, lambda _observation: 0)
                self.assertFalse(report["complete"])
                self.assertEqual(factory.calls, ["east-bomb"])
                self.assertTrue(report["failures"])
                self.assertEqual(len(report["runs"]), 1)
                if plan.get("dirty_close"):
                    self.assertFalse(report["runs"][0]["nativeFinalized"])
                    self.assertFalse(report["accounting"]["allChildrenFinalized"])

    def test_invalid_prediction_fails_before_reserving_a_policy_exchange(self):
        report = evaluate_preludes(FakeFactory([{}]), lambda _observation: np.int64(0))
        run = report["runs"][0]
        self.assertFalse(report["complete"])
        self.assertEqual(run["macroSelections"], 0)
        self.assertEqual(run["reservations"], 24)
        self.assertIn("invalid Program12 action", run["error"])


if __name__ == "__main__":
    unittest.main()
