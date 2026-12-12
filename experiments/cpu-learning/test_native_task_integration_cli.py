"""Verify the frozen single-invocation boundary without launching a native engine."""
from __future__ import annotations

import json
import os
import sys
import tempfile
import time
import unittest
from pathlib import Path
from unittest.mock import patch

import check_native_task_integration as integration
from cpu_learning.supervision import DEADLINE_MONOTONIC, DEADLINE_WALL


class NativeIntegrationCliTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        root = Path(temporary.name)
        self.output = root / "integration"
        self.binary = root / "binary"
        self.provenance = root / "provenance.json"
        self.identity = {"engineBinary": str(self.binary),
                         "engineProvenance": str(self.provenance), "source": "initial"}
        self.addCleanup(patch.stopall)
        patch.object(integration, "capture_manifest", return_value=self.identity).start()
        self.sha256 = integration.freeze(self.output, self.binary, self.provenance)

    def test_runtime_identity_accepts_path_spelling_and_keeps_virtual_environment(self):
        root = self.output.parent.resolve()
        launcher = root / "launcher"
        launcher.mkdir()
        python = root / "venv" / "bin" / "python"
        python.parent.mkdir(parents=True)
        python.symlink_to(Path(sys.executable).resolve())
        lock = root / "requirements.lock"
        lock.touch()

        with patch.object(sys, "executable", str(launcher / ".." / python.relative_to(root))):
            frozen = integration.runtime_versions(lock)
        with patch.object(sys, "executable", str(python)):
            worker = integration.runtime_versions(lock)

        self.assertEqual(frozen, worker)
        self.assertEqual(worker["executable"], str(python))

    def test_manifest_digest_source_and_new_directory_are_required(self):
        with patch.object(integration, "supervise") as supervise:
            with self.assertRaises(FileExistsError):
                integration.freeze(self.output, self.binary, self.provenance)
            with self.assertRaisesRegex(ValueError, "digest"):
                integration.run_frozen(self.output, "0" * 64)
            copy = self.output.with_name("copy")
            copy.mkdir()
            (copy / "manifest.json").write_bytes((self.output / "manifest.json").read_bytes())
            with self.assertRaisesRegex(ValueError, "directory"):
                integration.run_frozen(copy, self.sha256)
            self.identity["source"] = "changed"
            with self.assertRaisesRegex(ValueError, "identity"):
                integration.run_frozen(self.output, self.sha256)
            supervise.assert_not_called()
        self.assertFalse((self.output / "started.json").exists())

    def test_successful_supervised_run_consumes_the_frozen_attempt(self):
        def finish(command, *, seconds, log_path):
            self.assertEqual(command[-3:], ["_worker", str(self.output), self.sha256])
            self.assertEqual(seconds, 120)
            self.assertEqual(log_path, self.output / "worker.log")
            (self.output / "worker.json").write_text(json.dumps({
                "manifestSha256": self.sha256, "complete": True,
            }))
            return {"returncode": 0, "timeLimitReached": False, "remainingGroupKilled": False}

        with patch.object(integration, "supervise", side_effect=finish) as supervise:
            self.assertEqual(integration.run_frozen(self.output, self.sha256), 0)
            with self.assertRaises(FileExistsError):
                integration.run_frozen(self.output, self.sha256)
            supervise.assert_called_once()
        record = json.loads((self.output / "result.json").read_text())
        self.assertTrue(record["complete"])
        self.assertEqual(record["manifestSha256"], self.sha256)

    def test_watchdog_and_missing_evidence_fail_without_retry(self):
        for expired, killed, expected in ((True, True, 124), (False, False, 1),
                                          (False, True, 1)):
            with self.subTest(expired=expired, killed=killed):
                output = self.output.with_name(f"failed-{expired}-{killed}")
                sha256 = integration.freeze(output, self.binary, self.provenance)
                state = {"returncode": 0, "timeLimitReached": expired,
                         "remainingGroupKilled": killed}
                with patch.object(integration, "supervise", return_value=state) as supervise:
                    self.assertEqual(integration.run_frozen(output, sha256), expected)
                    with self.assertRaises(FileExistsError):
                        integration.run_frozen(output, sha256)
                    supervise.assert_called_once()
                record = json.loads((output / "result.json").read_text())
                self.assertFalse(record["complete"])
                self.assertEqual(record["supervision"], state)

    def test_worker_requires_launched_attempt_and_can_claim_it_once(self):
        deadlines = {DEADLINE_MONOTONIC: str(time.monotonic() + 100),
                     DEADLINE_WALL: str(time.time() + 100)}
        with patch.dict(os.environ, {}, clear=True):
            with self.assertRaisesRegex(ValueError, "supervis"):
                integration.run_worker(self.output, self.sha256)
        with patch.dict(os.environ, deadlines), patch.object(os, "getsid", return_value=os.getpid()):
            with self.assertRaises(FileNotFoundError):
                integration.run_worker(self.output, self.sha256)
            integration.write_new(self.output / "started.json", {"manifestSha256": self.sha256})
            with patch.object(integration, "execute_scripted_tasks",
                              return_value={"complete": False, "failures": ["interrupted"]}) as run:
                self.assertEqual(integration.run_worker(self.output, self.sha256), 1)
                with self.assertRaises(FileExistsError):
                    integration.run_worker(self.output, self.sha256)
                run.assert_called_once_with(self.binary, self.provenance)
        record = json.loads((self.output / "worker.json").read_text())
        self.assertEqual(record["failures"], ["interrupted"])
        self.assertEqual(record["manifestSha256"], self.sha256)
