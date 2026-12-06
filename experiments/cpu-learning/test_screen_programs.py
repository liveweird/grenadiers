from __future__ import annotations

import json
import os
import signal
import sys
import tempfile
import time
import unittest
from pathlib import Path
from types import SimpleNamespace

import numpy as np

from cpu_learning.environment import FEATURE_SIZE
from cpu_learning.program_environment import PROGRAM_ACTIONS, VOCABULARY_SHA256
from cpu_learning.program_screen_metrics import (
    EXPECTED_COHORTS_SHA256, EXPECTED_SOURCE, INTERACTIVE_TEST,
    REQUIRED_PYTHON_SOURCES,
)
from screen_programs import (
    DEVELOPMENT_MAPS, EXPECTED_BINARY_SHA256, build_report, case_manifest,
    finalize_parent_report, measure_episode, prepare_output, supervise_worker,
    validate_engine,
)


def observation(x: float = 0.0, y: float = 0.0) -> np.ndarray:
    value = np.zeros(FEATURE_SIZE, dtype=np.float32)
    value[8 * 195] = x
    value[8 * 195 + 1] = y
    return value


def primitive(action: int, updates: int, *, x: float = 0.0,
              terminated: bool = False, truncated: bool = False):
    return SimpleNamespace(
        action=action, observation=observation(x), reward=1.0 if terminated else 0.0,
        terminated=terminated, truncated=truncated, running_updates=updates,
        physical_tick=180 + updates, elapsed_updates=3,
    )


def valid_identity():
    binary = "/frozen/engine"
    provenance = {
        "source": EXPECTED_SOURCE, "binary": binary,
        "binarySha256": EXPECTED_BINARY_SHA256,
        "interactiveTest": INTERACTIVE_TEST, "featureVersion": 1,
        "featureSize": 1576, "policyHistorySize": 3162,
        "fixedUpdatesPerDecision": 3,
    }
    return {
        "nativeEngine": {
            "acceptedBinarySha256": EXPECTED_BINARY_SHA256,
            "provenanceSha256": "1" * 64, "provenance": provenance,
            "command": [binary, INTERACTIVE_TEST, "--exact", "--ignored",
                        "--nocapture", "--test-threads=1", "--quiet"],
        },
        "vocabulary": {
            "actionSpaceId": "program12-v1",
            "programActions": [list(row) for row in PROGRAM_ACTIONS],
            "sha256": VOCABULARY_SHA256,
        },
        "cohortsSha256": EXPECTED_COHORTS_SHA256,
        "pythonSources": {name: "2" * 64 for name in REQUIRED_PYTHON_SOURCES},
        "runtimeVersions": {
            "python": "3.12", "platform": "test", "numpy": "test", "gymnasium": "test",
        },
        "policyHistoryUsed": False,
    }


class FakePrimitiveEnv:
    def __init__(self, terminal_at: int | None = None):
        self.terminal_at = terminal_at
        self.updates = 0
        self.actions = []

    def reset(self):
        return observation(), {"runningUpdates": 0, "physicalTick": 180}

    def step(self, action):
        self.actions.append(action)
        self.updates += 3
        terminal = self.terminal_at == len(self.actions)
        truncated = self.updates >= 1200 and not terminal
        return observation(self.updates / 1200), float(terminal), terminal, truncated, {
            "runningUpdates": self.updates, "physicalTick": 180 + self.updates,
        }


class FakeProgramEnv(FakePrimitiveEnv):
    def __init__(self, actions, *, terminal_at: int | None = None):
        super().__init__(terminal_at)
        self.program_actions = actions

    def step(self, program_id):
        records = []
        for action in self.program_actions[program_id]:
            result = super().step(action)
            records.append(primitive(
                action, self.updates, x=self.updates / 1200,
                terminated=result[2], truncated=result[3],
            ))
            if result[2] or result[3]:
                break
        last = records[-1]
        return SimpleNamespace(
            observation=last.observation, reward=last.reward,
            terminated=last.terminated, truncated=last.truncated,
            elapsed_updates=sum(item.elapsed_updates for item in records),
            completed=len(records) == 4 and sum(item.elapsed_updates for item in records) == 12,
            primitives=tuple(records),
        )


class ProgramScreenTests(unittest.TestCase):
    def test_manifest_is_one_equal_cap_pair_for_each_canonical_map(self):
        cohorts = {"developmentMaps": list(DEVELOPMENT_MAPS), "initialOpponent": "Hard70"}
        manifest = case_manifest(cohorts)
        self.assertEqual(len(manifest), 16)
        self.assertEqual({row["arenaSeed"] for row in manifest}, set(DEVELOPMENT_MAPS))
        for arena in DEVELOPMENT_MAPS:
            pair = [row for row in manifest if row["arenaSeed"] == arena]
            self.assertEqual([row["mode"] for row in pair], ["primitive10", "program25"])
            self.assertTrue(all(row["updateCap"] == 1200 for row in pair))
            self.assertTrue(all(row["simulationSeed"] == 101 for row in pair))
            self.assertTrue(all(row["opponentSeed"] == 31 for row in pair))
            self.assertTrue(all(row["policySeed"] == 1001 for row in pair))

    def test_primitive_and_program_accounting_stays_within_exchange_bound(self):
        actions = tuple((index % 10, 1, 2, 0) for index in range(25))
        primitive_result = measure_episode("primitive10", FakePrimitiveEnv(terminal_at=4),
                                           seed=1001)
        program_result = measure_episode(
            "program25", FakeProgramEnv(actions, terminal_at=8), seed=1001,
        )
        self.assertEqual(primitive_result["primitiveExchanges"], 4)
        self.assertEqual(program_result["primitiveExchanges"], 8)
        self.assertEqual(program_result["programSelections"], 2)
        self.assertEqual(program_result["programCompletions"], 2)
        self.assertEqual(program_result["mandatoryStopRequests"], 2)
        self.assertEqual(sum(program_result["primitiveActionCounts"]), 8)
        self.assertLessEqual(program_result["primitiveExchanges"], 6400)
        self.assertAlmostEqual(
            program_result["bombRequestsPerUpdate"],
            sum(program_result["primitiveActionCounts"][5:]) / program_result["actualUpdates"],
        )

    def test_natural_result_is_not_relabelled_as_update_cap(self):
        actions = tuple((1, 1, 1, 0) for _ in range(25))
        natural = measure_episode("primitive10", FakePrimitiveEnv(terminal_at=2), 1001)
        limited = measure_episode("primitive10", FakePrimitiveEnv(), 1001)
        self.assertEqual(natural["outcome"], "win")
        self.assertFalse(natural["censored"])
        self.assertEqual(limited["outcome"], "censored")
        self.assertTrue(limited["censored"])

    def test_only_full_nonterminal_samples_enter_movement_metrics(self):
        actions = tuple((1, 1, 1, 0) for _ in range(25))
        result = measure_episode("program25", FakeProgramEnv(actions, terminal_at=3), 1001)
        self.assertEqual(result["fullNonterminalSamples"], 2)
        self.assertEqual(result["excludedTerminalSamples"], 1)
        self.assertEqual(result["excludedPartialSamples"], 0)
        self.assertGreaterEqual(result["distinctObservedOwnCells"], 1)
        self.assertIn("retained", result["terminalObservationLimitation"])

        class PartialEnding(FakePrimitiveEnv):
            def step(self, program_id):
                record = primitive(0, 1, terminated=True)
                record.elapsed_updates = 1
                record.physical_tick = 181
                return SimpleNamespace(
                    observation=record.observation, reward=1.0, terminated=True,
                    truncated=False, elapsed_updates=1, completed=False,
                    primitives=(record,),
                )

        partial = measure_episode("program25", PartialEnding(), 1001)
        self.assertEqual(partial["excludedTerminalSamples"], 1)
        self.assertEqual(partial["excludedPartialSamples"], 1)

        class ShortClock(FakePrimitiveEnv):
            def step(self, action):
                result = list(super().step(action))
                result[4]["runningUpdates"] -= 2
                return tuple(result)

        with self.assertRaisesRegex(ValueError, "clock"):
            measure_episode("primitive10", ShortClock(), 1001)

        class BadPhysicalClock(FakePrimitiveEnv):
            def step(self, action):
                result = list(super().step(action))
                result[4]["physicalTick"] -= 1
                return tuple(result)

        with self.assertRaisesRegex(ValueError, "physical clock"):
            measure_episode("primitive10", BadPhysicalClock(), 1001)

    def test_position_changes_use_raw_fair_coordinates_not_only_cells(self):
        class SubCellMove(FakePrimitiveEnv):
            def reset(self):
                return observation(.10), {"runningUpdates": 0, "physicalTick": 180}

            def step(self, action):
                self.actions.append(action)
                self.updates += 3
                terminal = len(self.actions) == 2
                return observation(.11 if not terminal else .12), float(terminal), terminal, False, {
                    "runningUpdates": self.updates, "physicalTick": 180 + self.updates,
                }

        result = measure_episode("primitive10", SubCellMove(), 1001)
        self.assertEqual(result["sampledRecipientPositionChanges"], 1)
        self.assertEqual(result["distinctObservedOwnCells"], 1)

    def test_report_requires_exactly_once_complete_pair_coverage(self):
        manifest = case_manifest({"developmentMaps": list(DEVELOPMENT_MAPS),
                                  "initialOpponent": "Hard70"})
        metadata_only = [{**case, "nativeFinalized": True} for case in manifest]
        self.assertFalse(build_report(
            metadata_only, failures=[], identity=valid_identity())["complete"])
        rows = []
        for case in manifest:
            primitive = case["mode"] == "primitive10"
            actions = [0] * 10
            if primitive:
                actions[0] = 1
            else:
                actions[0] = 1
                actions[1] = 3
            programs = [0] * 25
            if not primitive:
                programs[1] = 1
            rows.append({
                **case, "outcome": "draw", "reward": 0.0, "censored": False,
                "actualUpdates": 3 if primitive else 12,
                "primitiveExchanges": 1 if primitive else 4,
                "reservations": 1 if primitive else 4,
                "programSelections": 0 if primitive else 1,
                "programCompletions": 0 if primitive else 1,
                "primitiveActionCounts": actions, "programActionCounts": programs,
                "mandatoryStopRequests": 0 if primitive else 1,
                "bombRequests": 0, "bombRequestsPerUpdate": 0.0,
                "fullNonterminalSamples": 0 if primitive else 3,
                "sampledRecipientPositionChanges": 0,
                "distinctObservedOwnCells": 1, "initialFairFrameIncluded": True,
                "excludedTerminalSamples": 1, "excludedPartialSamples": 0,
                "terminalObservationLimitation": "retained and stale",
                "nativeFinalized": True,
                "engineEvidence": {
                    "decisions": 1 if primitive else 4,
                    "physicsUpdates": 3 if primitive else 12, "resets": 1,
                    "wins": 0, "losses": 0, "draws": 1, "censored": 0,
                    "bombRequests": 0, "bombMetricAssurance": "requests only",
                },
            })
        report = build_report(rows, failures=[], identity=valid_identity())
        self.assertTrue(report["complete"], report["coverageErrors"])
        self.assertEqual(report["modes"]["primitive10"]["primitiveExchanges"], 8)
        self.assertEqual(report["modes"]["program25"]["programSelections"], 8)
        self.assertEqual(report["modes"]["primitive10"]["outcomes"]["draw"], 8)
        self.assertEqual(report["modes"]["program25"]["outcomes"]["draw"], 8)
        self.assertEqual(report["totals"]["distinctObservedOwnCellsEpisodeSum"], 16)
        self.assertNotIn("distinctObservedOwnCells", report["totals"])
        self.assertFalse(build_report(rows, failures=[], identity={})["complete"])
        for damaged in (rows[:-1], rows + [rows[0]]):
            report = build_report(damaged, failures=[], identity=valid_identity())
            self.assertFalse(report["complete"])
            self.assertTrue(report["coverageErrors"])
        self.assertFalse(build_report(
            rows, [{"error": "bad clock"}], valid_identity())["complete"])
        unfinalized = [dict(row) for row in rows]
        unfinalized[0]["nativeFinalized"] = False
        self.assertFalse(build_report(unfinalized, [], valid_identity())["complete"])
        wrong_seed = [dict(row) for row in rows]
        wrong_seed[0]["simulationSeed"] = 211
        self.assertFalse(build_report(wrong_seed, [], valid_identity())["complete"])

        for mutation in ("missing", "bool", "negative", "histogram", "evidence",
                         "completion", "impossible_prefix", "program_history",
                         "program_primitive_history", "primitive_history"):
            malformed = [dict(row) for row in rows]
            target = 1 if mutation.startswith("program") or mutation in (
                "completion", "impossible_prefix") else 0
            malformed[target] = dict(malformed[target])
            if mutation == "missing":
                malformed[target].pop("actualUpdates")
            elif mutation == "bool":
                malformed[target]["primitiveExchanges"] = True
            elif mutation == "negative":
                malformed[target]["reservations"] = -1
            elif mutation == "histogram":
                malformed[target]["primitiveActionCounts"] = [0] * 10
            elif mutation == "evidence":
                malformed[target]["engineEvidence"] = dict(malformed[target]["engineEvidence"])
                malformed[target]["engineEvidence"]["physicsUpdates"] = 2
            elif mutation == "completion":
                malformed[target]["programCompletions"] = 0
            elif mutation == "impossible_prefix":
                row = malformed[target]
                row.update({"programSelections": 3, "primitiveExchanges": 3,
                            "reservations": 3, "actualUpdates": 9,
                            "programCompletions": 0, "mandatoryStopRequests": 0,
                            "fullNonterminalSamples": 2})
                row["programActionCounts"] = [0] * 25
                row["programActionCounts"][1] = 1
                row["programActionCounts"][24] = 2
                row["primitiveActionCounts"] = [0, 3] + [0] * 8
                row["engineEvidence"] = dict(row["engineEvidence"], decisions=3,
                                               physicsUpdates=9)
            elif mutation == "program_history":
                malformed[target]["programActionCounts"] = [1] + [0] * 24
            elif mutation == "program_primitive_history":
                malformed[target]["primitiveActionCounts"] = [0, 4] + [0] * 8
            else:
                malformed[target]["primitiveActionCounts"] = [0, 1] + [0] * 8
            with self.subTest(mutation=mutation):
                report = build_report(malformed, [], valid_identity())
                self.assertFalse(report["complete"])
                self.assertEqual(report["cases"], malformed)

    def test_parent_rejects_worker_or_supervisor_incompleteness(self):
        base = {"complete": True, "coverageErrors": [], "failures": []}
        clean = {"returncode": 0, "timeLimitReached": False,
                 "remainingGroupKilled": False}
        self.assertTrue(finalize_parent_report(dict(base), True, clean)["complete"])
        for worker_complete, supervision in (
            (False, clean),
            (True, {**clean, "returncode": 9}),
            (True, {**clean, "timeLimitReached": True}),
            (True, {**clean, "remainingGroupKilled": True}),
        ):
            with self.subTest(worker_complete=worker_complete, supervision=supervision):
                self.assertFalse(finalize_parent_report(
                    dict(base), worker_complete, supervision)["complete"])
        mismatched = {**base, "identity": {"nativeEngine": {"hash": "worker"}}}
        self.assertFalse(finalize_parent_report(
            mismatched, True, clean, {"hash": "parent"})["complete"])

    def test_engine_provenance_is_exact_and_output_must_be_new(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            binary = root / "engine"
            binary.write_bytes(b"not-the-frozen-binary")
            binary.chmod(0o700)
            provenance = root / "provenance.json"
            provenance.write_text(json.dumps({
                "source": "402bf31131093332566cf51907a2d88553e83e78",
                "binary": str(binary), "binarySha256": EXPECTED_BINARY_SHA256,
                "interactiveTest": "game::rooms::roster_owner::cpu_challenger::bridge::tests::cpu_lab_v1_interactive",
                "featureVersion": 1, "featureSize": 1576,
                "policyHistorySize": 3162, "fixedUpdatesPerDecision": 3,
            }))
            with self.assertRaisesRegex(ValueError, "hash"):
                validate_engine(binary, provenance)
            output = root / "new-output"
            prepare_output(output)
            with self.assertRaises(FileExistsError):
                prepare_output(output)

    def test_watchdog_preserves_failure_and_kills_failed_leader_descendant(self):
        child = (
            "import subprocess,sys; p=subprocess.Popen([sys.executable,'-c',"
            "'import time;time.sleep(30)']); print(p.pid,flush=True); raise SystemExit(9)"
        )
        with tempfile.TemporaryDirectory() as directory:
            log = Path(directory) / "worker.log"
            result = supervise_worker([sys.executable, "-c", child], .5, log)
            pid = int(log.read_text().strip())
            self.assertEqual(result["returncode"], 9)
            for _ in range(50):
                try:
                    os.kill(pid, 0)
                except ProcessLookupError:
                    break
                time.sleep(.01)
            else:
                os.kill(pid, signal.SIGKILL)
                self.fail("watchdog left a descendant alive")

    def test_watchdog_marks_timeout_and_reaps_worker(self):
        with tempfile.TemporaryDirectory() as directory:
            result = supervise_worker(
                [sys.executable, "-c", "import time;time.sleep(30)"], .05,
                Path(directory) / "worker.log",
            )
        self.assertTrue(result["timeLimitReached"])
        self.assertIsNotNone(result["returncode"])


if __name__ == "__main__":
    unittest.main()
