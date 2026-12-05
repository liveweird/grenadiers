#!/usr/bin/env python3
"""Contract tests for the offline CPU resource assessment."""

import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

import cpu_resource_assessment as assessment


PYTHON = str(Path(sys.executable).resolve())
SCRIPT = Path(__file__).with_name("assess-cpu-resources.py")


def encoded(value):
    return (json.dumps(value, sort_keys=True, separators=(",", ":")) + "\n").encode()


def update_artifact():
    phases = []
    for index in range(60):
        count = 12 if index < 36 else 11
        phases.append({
            "case": {"name": "case-{}".format(index)},
            "measured": index % 6 != 0,
            "order": index % 10,
            "passIndex": index // 10,
            "phases": [
                {
                    "seat": "one" if phase % 2 == 0 else "two",
                    "controllerIdentity": "controller-{}".format(phase % 3),
                    "phase": (
                        "authenticWorkerExecution"
                        if phase == 0 and index < 48
                        else "phase-{}".format(phase)
                    ),
                    "count": 1200,
                }
                for phase in range(count)
            ],
        })
    return {
        "schemaVersion": 1,
        "kind": "partial-update-resource-distributions",
        "source": {"commit": "a" * 40, "dirty": False},
        "testBinary": {"sha256": "b" * 64},
        "machine": {
            "architecture": "arm64",
            "cpuModel": "fixture cpu",
            "logicalCpus": 8,
            "platform": "fixture os",
        },
        "summary": {
            "scope": "laboratory-projection-partial-v1",
            "episodes": [{} for _ in range(36)],
            "completeControllerCompute": False,
            "memory": "unmeasured",
            "resourceAcceptance": "pending-threshold",
        },
        "nativeV6": {
            "summary": {
                "scope": "authentic-partial-cost-v6",
                "episodes": [{} for _ in range(24)],
                "completeControllerCompute": False,
                "memory": "unmeasured",
                "resourceAcceptance": "pending-threshold",
            }
        },
        "derived": phases,
    }


def memory_artifact():
    return {
        "schemaVersion": 1,
        "scope": "league-process-peak-rss-v1",
        "source": {"commit": "c" * 40, "dirty": False},
        "testBinary": {"sha256": "d" * 64},
        "machine": {
            "system": "Darwin",
            "platform": "fixture os",
            "kernel": "fixture kernel",
            "architecture": "arm64",
            "logicalCpus": 8,
            "cpuModel": "fixture cpu",
            "pageSizeBytes": 16384,
        },
        "coverage": {
            "processPeakRss": "whole child lifetime",
            "controllerHeap": "unmeasured",
            "retainedHeap": "unmeasured",
            "allocationVolume": "unmeasured",
            "perSeatMemory": "unmeasured",
            "perPhaseMemory": "unmeasured",
            "completeControllerCompute": False,
            "resourceAcceptance": "pending-threshold",
            "costMode": "disabled",
            "crossPlatformComparison": False,
            "baselineSubtraction": False,
            "isolation": "fresh-exec-launcher-v1",
            "orchestratorHeapExcluded": True,
            "launcherFloorSubtracted": False,
        },
        "episodes": [{} for _ in range(60)],
        "summaries": [{} for _ in range(10)],
    }


def manifest(update_bytes, memory_bytes):
    return {
        "schemaVersion": 1,
        "scope": "cpu-resource-evidence-manifest-v1",
        "evidence": {
            "updateCost": {
                "pathHint": "target/update.json",
                "sha256": hashlib.sha256(update_bytes).hexdigest(),
                "bytes": len(update_bytes),
                "sourceCommit": "a" * 40,
                "binarySha256": "b" * 64,
                "artifactScope": "partial-update-resource-distributions",
            },
            "processMemory": {
                "pathHint": "target/memory.json",
                "sha256": hashlib.sha256(memory_bytes).hexdigest(),
                "bytes": len(memory_bytes),
                "sourceCommit": "c" * 40,
                "binarySha256": "d" * 64,
                "artifactScope": "league-process-peak-rss-v1",
            },
        },
        "existingLimits": {
            "planningLogicalUnitsPerDecision": 65536,
            "historyLogicalUnitsAllowance": 8192,
            "rootPrograms": 8,
            "beamWidth": 4,
            "freshResponseHypotheses": 2,
            "physicsUpdates": 256,
            "source": "docs/game/cpu-challenger.md#search-and-resource-contract",
        },
        "approvedThresholds": {
            "phaseElapsedNanos": None,
            "processPeakResidentBytes": None,
            "controllerHeapBytes": None,
        },
        "acceptanceCriteriaApproved": False,
    }


class AssessmentTests(unittest.TestCase):
    def setUp(self):
        self.update_bytes = encoded(update_artifact())
        self.memory_bytes = encoded(memory_artifact())
        self.manifest = manifest(self.update_bytes, self.memory_bytes)

    def assess(self):
        return assessment.assess(
            self.manifest,
            encoded(self.manifest),
            self.update_bytes,
            self.memory_bytes,
            update_path=Path("/fixture/update.json"),
            memory_path=Path("/fixture/memory.json"),
        )

    def test_valid_inputs_produce_deterministic_pending_assessment(self):
        first = self.assess()
        second = self.assess()
        self.assertEqual(first, second)
        self.assertEqual(first["scope"], "cpu-resource-assessment-v1")
        self.assertEqual(first["resourceAcceptance"], "pending")
        self.assertIs(first["promotionEligible"], False)
        self.assertEqual(len(first["coverage"]), 8)
        elapsed = first["coverage"][0]
        self.assertEqual((elapsed["episodes"], elapsed["series"]), (60, 792))
        rss = first["coverage"][1]
        self.assertEqual((rss["episodes"], rss["summaries"]), (60, 10))
        self.assertEqual(first["approvedThresholds"], self.manifest["approvedThresholds"])
        self.assertEqual(first["existingLimits"], self.manifest["existingLimits"])
        self.assertEqual(
            first["pendingReasons"],
            [
                "acceptance-criteria-not-approved",
                "numeric-thresholds-not-approved",
                "qualifying-candidate-subject-not-established",
            ],
        )

    def test_preserves_independent_input_identity_and_provenance(self):
        result = self.assess()
        update = result["inputs"]["updateCost"]
        memory = result["inputs"]["processMemory"]
        self.assertNotEqual(update["sourceCommit"], memory["sourceCommit"])
        self.assertNotEqual(update["binarySha256"], memory["binarySha256"])
        self.assertEqual(update["machine"], update_artifact()["machine"])
        self.assertEqual(memory["machine"], memory_artifact()["machine"])
        self.assertEqual(result["manifestSha256"], hashlib.sha256(encoded(self.manifest)).hexdigest())
        self.assertEqual(update["sha256"], hashlib.sha256(self.update_bytes).hexdigest())

    def test_rejects_artifact_hash_size_source_binary_and_scope_mutations(self):
        mutations = [
            lambda m: m["evidence"]["updateCost"].update(sha256="0" * 64),
            lambda m: m["evidence"]["updateCost"].update(bytes=1),
            lambda m: m["evidence"]["updateCost"].update(sourceCommit="0" * 40),
            lambda m: m["evidence"]["updateCost"].update(binarySha256="0" * 64),
            lambda m: m["evidence"]["updateCost"].update(artifactScope="other"),
        ]
        for mutate in mutations:
            with self.subTest(mutate=mutate):
                bad = copy.deepcopy(self.manifest)
                mutate(bad)
                with self.assertRaises(assessment.AssessmentError):
                    assessment.assess(bad, encoded(bad), self.update_bytes, self.memory_bytes)

    def test_rejects_false_coverage_claims_and_wrong_counts(self):
        mutations = [
            lambda u, m: u["summary"].update(completeControllerCompute=True),
            lambda u, m: u["summary"].update(memory="measured"),
            lambda u, m: u["derived"].pop(),
            lambda u, m: m["coverage"].update(controllerHeap="measured"),
            lambda u, m: m["coverage"].update(completeControllerCompute=True),
            lambda u, m: m["episodes"].pop(),
            lambda u, m: m["summaries"].pop(),
        ]
        for mutate in mutations:
            update, memory = update_artifact(), memory_artifact()
            mutate(update, memory)
            update_bytes, memory_bytes = encoded(update), encoded(memory)
            pinned = manifest(update_bytes, memory_bytes)
            with self.subTest(mutate=mutate):
                with self.assertRaises(assessment.AssessmentError):
                    assessment.assess(pinned, encoded(pinned), update_bytes, memory_bytes)

    def test_rejects_fabricated_thresholds_limits_and_manifest_fields(self):
        mutations = [
            lambda m: m["approvedThresholds"].update(phaseElapsedNanos=1),
            lambda m: m["existingLimits"].update(beamWidth=5),
            lambda m: m["existingLimits"].update(planningLogicalUnitsPerDecision=65536.0),
            lambda m: m.update(acceptanceCriteriaApproved=True),
            lambda m: m.update(acceptanceCriteriaApproved=0),
            lambda m: m.update(unknown=True),
            lambda m: m["evidence"]["updateCost"].update(unknown=True),
        ]
        for mutate in mutations:
            bad = copy.deepcopy(self.manifest)
            mutate(bad)
            with self.subTest(mutate=mutate):
                with self.assertRaises(assessment.AssessmentError):
                    assessment.assess(bad, encoded(bad), self.update_bytes, self.memory_bytes)

    def test_strict_json_rejects_duplicate_keys_nonfinite_and_boolean_numbers(self):
        for raw in (b'{"a":1,"a":2}', b'{"a":NaN}', b'{"a":Infinity}', b'{"a":1e999}'):
            with self.subTest(raw=raw):
                with self.assertRaises(assessment.AssessmentError):
                    assessment.strict_json(raw, "fixture")
        bad = copy.deepcopy(self.manifest)
        bad["existingLimits"]["beamWidth"] = True
        with self.assertRaises(assessment.AssessmentError):
            assessment.assess(bad, encoded(bad), self.update_bytes, self.memory_bytes)


class CliTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        spec = importlib.util.spec_from_file_location("assessment_cli", SCRIPT)
        cls.cli = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(cls.cli)

    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.update = self.root / "update.json"
        self.memory = self.root / "memory.json"
        self.manifest_path = self.root / "manifest.json"
        self.output = self.root / "assessment.json"
        self.update.write_bytes(encoded(update_artifact()))
        self.memory.write_bytes(encoded(memory_artifact()))
        value = manifest(self.update.read_bytes(), self.memory.read_bytes())
        self.manifest_path.write_bytes(encoded(value))

    def run_cli(self, *extra):
        return self.cli.main(
            ["--update-cost", str(self.update), "--process-memory", str(self.memory),
             "--output", str(self.output), *extra],
            manifest_path=self.manifest_path,
        )

    def test_valid_pending_exits_two_and_publishes_once_without_changing_inputs(self):
        before = [path.read_bytes() for path in (self.manifest_path, self.update, self.memory)]
        completed = self.run_cli()
        self.assertEqual(completed, 2)
        published = assessment.strict_json(self.output.read_bytes(), "output")
        self.assertEqual(published["resourceAcceptance"], "pending")
        self.assertEqual(before, [path.read_bytes() for path in (self.manifest_path, self.update, self.memory)])
        original_output = self.output.read_bytes()
        repeated = self.run_cli()
        self.assertEqual(repeated, 1)
        self.assertEqual(self.output.read_bytes(), original_output)

    def test_malformed_missing_and_unknown_flags_exit_one_without_output(self):
        cases = [
            lambda: self.update.write_bytes(b'{"schemaVersion":1,"schemaVersion":1}'),
            lambda: self.memory.unlink(),
        ]
        for index, arrange in enumerate(cases):
            with self.subTest(index=index):
                if index:
                    self.memory.write_bytes(encoded(memory_artifact()))
                arrange()
                completed = self.run_cli()
                self.assertEqual(completed, 1)
                self.assertFalse(self.output.exists())
                self.update.write_bytes(encoded(update_artifact()))
        optimized = subprocess.run(
            [PYTHON, "-OB", str(SCRIPT), "--output", str(self.output)],
            text=True, capture_output=True, check=False,
        )
        self.assertEqual(optimized.returncode, 1)
        self.assertFalse(self.output.exists())
        self.assertEqual(self.run_cli("--threshold", "1"), 1)
        self.assertFalse(self.output.exists())
        self.assertEqual(self.cli.main([], manifest_path=self.manifest_path), 1)

    def test_help_exits_zero_and_contract_has_no_threshold_flags(self):
        completed = subprocess.run(
            [PYTHON, "-B", str(SCRIPT), "--help"],
            text=True, capture_output=True, check=False,
        )
        self.assertEqual(completed.returncode, 0)
        self.assertNotIn("threshold", completed.stdout.lower())
        self.assertNotIn("approval", completed.stdout.lower())


if __name__ == "__main__":
    unittest.main()
