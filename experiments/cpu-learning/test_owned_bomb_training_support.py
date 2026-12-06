import argparse
import copy
import os
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

import numpy as np

from check_owned_bomb_skill import _fixed_case, run_worker
from cpu_learning.owned_bomb_clearance_check import build_report as build_clearance_report
from test_owned_bomb_clearance_check import identity as clearance_identity
from test_owned_bomb_clearance_check import rows as clearance_rows

from check_owned_bomb_training_support import (
    _accept, _run_worker, finalize_parent_report, load_support_fixture,
)
from cpu_learning.owned_bomb_training_support_check import (
    COHORTS_SHA256, EXPERIMENT_ID, SOURCE_FILES, build_report, case_manifest,
)


def support_identity():
    return {
        **clearance_identity(),
        "pythonSources": {name: "a" * 64 for name in SOURCE_FILES},
        "fixedCases": case_manifest(),
        "experimentId": EXPERIMENT_ID,
        "cohortsSha256": COHORTS_SHA256,
        "prerequisite": {
            "acceptedSource": "00f8eea95c85033ff932f3d03aa3afbaaa938fa3",
            "acceptedReportSha256": "02ea65ecf92699f3c1791bbc0d8e670ecfe583932deef16e9e3a914a46f2eed0",
            "acceptedAuditSha256": "9b10f88474796ad48ec46b8aab43047e13cd7d24c40168092723ea8cd6dcb32a",
        },
    }


def support_rows():
    values = clearance_rows()
    for row, case in zip(values, case_manifest()):
        row.update(case)
        row["arenaSeed"] = 80
        row["experimentId"] = EXPERIMENT_ID
    return values


class TrainingSupportTests(unittest.TestCase):
    def test_worker_seed_defaults_to_11_and_support_path_sends_80(self):
        self.assertEqual(_fixed_case()["arenaSeed"], 11)
        self.assertEqual(_fixed_case(80)["arenaSeed"], 80)
        self.assertEqual(run_worker.__kwdefaults__["arena_seed"], 11)
        captured = {}

        def runner(*_args, **kwargs):
            captured.update(kwargs)
            return {}

        args = argparse.Namespace(engine_binary=Path("unused"),
                                  engine_provenance=Path("unused"), output=Path("unused"))
        with patch("check_owned_bomb_training_support.load_support_fixture",
                   return_value={"arenaSeed": 80}):
            _run_worker(args, worker_runner=runner)
        self.assertEqual(captured["arena_seed"], 80)
        for value in (True, 1.5, "80", -1, 256):
            with self.subTest(value=value), self.assertRaises(ValueError):
                _fixed_case(value)
            with self.subTest(run_worker=value), self.assertRaisesRegex(
                    ValueError, "arena_seed"):
                run_worker(Path("missing"), Path("missing"), Path("missing"),
                           arena_seed=value)

    def test_fixture_preflight_binds_canonical_first_map_and_prerequisites(self):
        with TemporaryDirectory() as directory:
            missing_report = Path(directory) / "absent-report.json"
            missing_audit = Path(directory) / "absent-audit.json"

            def synthetic_digest(path):
                if path == missing_report:
                    return "02ea65ecf92699f3c1791bbc0d8e670ecfe583932deef16e9e3a914a46f2eed0"
                if path == missing_audit:
                    return "9b10f88474796ad48ec46b8aab43047e13cd7d24c40168092723ea8cd6dcb32a"
                return COHORTS_SHA256

            with patch("check_owned_bomb_training_support._PREREQUISITE_REPORT",
                       missing_report), \
                    patch("check_owned_bomb_training_support._PREREQUISITE_AUDIT",
                          missing_audit), \
                    patch("check_owned_bomb_training_support.digest",
                          side_effect=synthetic_digest):
                fixture = load_support_fixture()
        self.assertEqual(fixture["arenaSeed"], 80)
        self.assertEqual(fixture["cohortsSha256"], COHORTS_SHA256)
        self.assertEqual(fixture["prerequisite"], {
            "acceptedSource": "00f8eea95c85033ff932f3d03aa3afbaaa938fa3",
            "acceptedReportSha256": "02ea65ecf92699f3c1791bbc0d8e670ecfe583932deef16e9e3a914a46f2eed0",
            "acceptedAuditSha256": "9b10f88474796ad48ec46b8aab43047e13cd7d24c40168092723ea8cd6dcb32a",
        })

    def test_shared_runner_routes_default_11_and_explicit_80_everywhere(self):
        for kwargs, expected in (({}, 11), ({"arena_seed": 80}, 80)):
            captured = {"reset": [], "arenas": [], "rows": []}

            class Engine:
                broken = False
                closed = False

                def __init__(self, _command):
                    self.process = type("Process", (), {"returncode": 0})()

                def exchange(self, command):
                    captured["reset"].append(dict(command))
                    return {}

                def close(self):
                    self.closed = True

            class Base:
                def __init__(self, engine, *, arena_seeds, update_cap):
                    self.engine = engine
                    captured["arenas"].append(arena_seeds)

                def reset(self):
                    self.engine.exchange({"op": "reset", "arenaSeed": self.engine.case["arenaSeed"]})

                def close(self):
                    self.engine.close()

            class Evidence:
                def __init__(self, base):
                    self.base = base

                def summary(self):
                    return {"decisions": 2, "physicsUpdates": 84}

            class Budgeted:
                def __init__(self, evidence, _budget, *, seed_limit):
                    self.evidence = evidence
                    self.reserved = 0

            class Skill:
                def __init__(self, inner, *, prelude_id):
                    self.inner = inner

                def reset(self):
                    self.inner.evidence.base.reset()
                    self.inner.reserved += 1
                    return np.zeros(3177, dtype=np.float32), {
                        "nativeRunningUpdates": 72, "publicTrace": [],
                        "initialPublicFacts": {}, "prefixWitness": {},
                    }

                def step(self, action):
                    self.inner.reserved += 1
                    info = {
                        "publicTrace": [{"ownAlive": True}], "taskTerminated": True,
                        "taskSucceeded": False, "taskOutcome": "nativeLoss",
                        "rawTaskReward": -1.0, "nativeTerminated": True,
                        "nativeTruncated": False, "nativeOutcome": "loss",
                        "nativeRunningUpdates": 84, "nativePhysicalTick": 84,
                        "policyElapsedUpdates": 12,
                        "observerProgress": {"owned_bomb_observed": False},
                    }
                    return np.zeros(3177, dtype=np.float32), -1.0, True, False, info

                def close(self):
                    self.inner.evidence.base.close()

                def failure_diagnostics(self):
                    return {}

            def report(rows, failures, identity):
                captured["rows"].extend(rows)
                return {"complete": not failures, "cases": rows}

            manifest = lambda: [{
                "caseId": "fake", "preludeId": "east-bomb",
                "control": "negative", "escapeProgramId": None,
            }]
            identity = lambda *_args: {"stable": True}
            with __import__("tempfile").TemporaryDirectory() as directory, \
                    patch("check_owned_bomb_skill.validate_engine",
                          return_value=(["fake"], {"binarySha256": "e4be65bd709faa81056e868b1368e5979c2a3c5c7ebf3bf5febef970dfb0d4fa"})), \
                    patch("cpu_learning.transport.RustEngine", Engine), \
                    patch("cpu_learning.environment.GrenadiersEnv", Base), \
                    patch("cpu_learning.evidence.EvidenceEnv", Evidence), \
                    patch("cpu_learning.control.BudgetedEnv", Budgeted), \
                    patch("cpu_learning.budget.PilotBudget", lambda **_kwargs: object()), \
                    patch("cpu_learning.program_environment.ProgramEnvironment", lambda inner: inner), \
                    patch("cpu_learning.owned_bomb_skill_env.OwnedBombSkillEnv", Skill), \
                    patch.dict(os.environ, {
                        "GRENADIERS_PILOT_DEADLINE_MONOTONIC": "1",
                        "GRENADIERS_PILOT_DEADLINE_WALL": "1",
                    }):
                run_worker(Path("binary"), Path("provenance"), Path(directory),
                           manifest_builder=manifest, report_builder=report,
                           identity_builder=identity, **kwargs)
            self.assertEqual(captured["reset"][0]["arenaSeed"], expected)
            self.assertEqual(captured["arenas"], [(expected,)])
            self.assertEqual(captured["rows"][0]["arenaSeed"], expected)

    def test_bad_cohort_or_hash_fails_before_shared_worker(self):
        args = argparse.Namespace(engine_binary=Path("unused"),
                                  engine_provenance=Path("unused"), output=Path("unused"))
        calls = []

        def runner(*_args, **_kwargs):
            calls.append(True)
            return {}

        bad_values = ({"trainingMaps": [81]}, {"trainingMaps": []})
        for cohorts in bad_values:
            with self.subTest(cohorts=cohorts), \
                    patch("check_owned_bomb_training_support.load_cohorts",
                          return_value=cohorts), self.assertRaises(ValueError):
                _run_worker(args, worker_runner=runner)
        with patch("check_owned_bomb_training_support.digest", return_value="0" * 64), \
                self.assertRaises(ValueError):
            _run_worker(args, worker_runner=runner)
        self.assertEqual(calls, [])

    def test_old_and_training_reports_cannot_cross_validate(self):
        rows, identity = support_rows(), support_identity()
        self.assertTrue(build_report(rows, [], identity)["complete"])
        self.assertFalse(build_clearance_report(rows, [], identity)["complete"])
        self.assertFalse(build_report(clearance_rows(), [], clearance_identity())["complete"])
        missing_experiment = copy.deepcopy(rows)
        del missing_experiment[0]["experimentId"]
        self.assertFalse(build_report(missing_experiment, [], identity)["complete"])

    def test_fail_stop_acceptance_and_postrun_identity_change(self):
        with self.assertRaises(RuntimeError):
            _accept({"clearanceWitnessed": False, "taskSucceeded": False,
                     "ownBombLifecycleWitnessed": False, "ownAlive": True},
                    {"control": "clearance-positive"})
        with self.assertRaises(RuntimeError):
            _accept({"clearanceWitnessed": False, "taskSucceeded": True},
                    {"control": "idle-negative"})
        report = build_report(support_rows(), [], support_identity())
        changed = copy.deepcopy(support_identity())
        changed["cohortsSha256"] = "0" * 64
        finalized = finalize_parent_report(
            report, support_identity(), changed,
            {"returncode": 0, "timeLimitReached": False, "remainingGroupKilled": False},
        )
        self.assertFalse(finalized["complete"])


if __name__ == "__main__":
    unittest.main()
