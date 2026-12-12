"""Verify the frozen parent/worker boundary with fake local artifacts."""
from __future__ import annotations

import os
from pathlib import Path
import tempfile
import time
import unittest
from unittest.mock import patch

from cpu_learning import pilot_candidate as candidate, pilot_provenance as provenance
from cpu_learning.pilot_deadline import PilotDeadline
from cpu_learning.supervision import DEADLINE_MONOTONIC, DEADLINE_WALL


class PilotCandidateTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        root = Path(temporary.name).resolve()
        self.output = root / "pilot"
        self.binary = root / "engine"
        self.native_provenance = root / "engine-provenance.json"
        self.frozen = {"output": str(self.output), "engineBinary": str(self.binary),
                       "engineProvenance": str(self.native_provenance),
                       "scope": {"policy": {"policyId": "fixture"}}, "source": "initial"}
        self.addCleanup(patch.stopall)
        patch.object(provenance, "capture_inputs", return_value=self.frozen).start()
        self.digest = provenance.freeze(self.output, self.binary, self.native_provenance)
        self.clean = {"returncode": 0, "timeLimitReached": False, "remainingGroupKilled": False}

    def finish_worker(self, command, *, deadline, log_path, tamper=False):
        self.assertEqual(command[-3:], [str(candidate.WORKER_SCRIPT), str(self.output), self.digest])
        self.assertEqual(log_path, self.output / "worker.log")
        marker = provenance.read_record(self.output / provenance.STARTED)
        self.assertEqual(deadline.worker_deadlines, (marker["deadlineMonotonic"], marker["deadlineWall"]))
        provenance.write_record(self.output / provenance.CLAIMED, marker)
        staging = self.output / provenance.STAGING
        staging.mkdir()
        checkpoint = staging / provenance.CHECKPOINT
        checkpoint.write_bytes(b"fixture policy")
        sidecar = checkpoint.with_suffix(".zip.metadata.json")
        provenance.write_record(sidecar, {"policyId": "fixture",
                                          "checkpointSha256": provenance.file_sha256(checkpoint)})
        identity = provenance.checkpoint_identity(self.output, self.frozen)
        if tamper:
            checkpoint.write_bytes(b"changed policy")
            provenance.write_record(sidecar, {"policyId": "fixture",
                                              "checkpointSha256": provenance.file_sha256(checkpoint)},
                                    replace=True)
        provenance.write_record(self.output / provenance.WORKER_REPORT, {
            "manifestSha256": self.digest, "checkpointIdentity": identity,
        })
        return self.clean

    def test_parent_accepts_one_bound_artifact_and_consumes_attempt(self):
        with (
            patch.object(candidate, "supervise_absolute", side_effect=self.finish_worker) as launch,
            patch.object(candidate, "verify_worker_report", return_value="positive"),
        ):
            result = candidate.run_frozen_pilot(self.output, self.digest)
            with self.assertRaises(FileExistsError):
                candidate.run_frozen_pilot(self.output, self.digest)
        launch.assert_called_once()
        self.assertTrue(result["complete"], result)
        self.assertEqual(result["checkpoint"]["path"], "staged/candidate.zip")
        self.assertEqual(result["workerSha256"],
                         provenance.file_sha256(self.output / provenance.WORKER_REPORT))

    def test_changed_checkpoint_and_matching_new_sidecar_are_rejected(self):
        def finish(*args, **kwargs):
            return self.finish_worker(*args, **kwargs, tamper=True)

        with (
            patch.object(candidate, "supervise_absolute", side_effect=finish),
            patch.object(candidate, "verify_worker_report", return_value="positive"),
        ):
            result = candidate.run_frozen_pilot(self.output, self.digest)
        self.assertFalse(result["complete"])
        self.assertIsNone(result["checkpoint"])
        self.assertIn("changed", result["error"])

    def test_deadline_overrun_during_validation_suppresses_checkpoint(self):
        clock = [0.0]
        deadline = PilotDeadline.start(clock=lambda: clock[0], wall_clock=lambda: clock[0] + 100)

        def verify(*_args):
            clock[0] = 121.0
            return "positive"

        with (
            patch.object(PilotDeadline, "start", return_value=deadline),
            patch.object(candidate, "supervise_absolute", side_effect=self.finish_worker),
            patch.object(candidate, "verify_worker_report", side_effect=verify),
        ):
            result = candidate.run_frozen_pilot(self.output, self.digest)
        self.assertFalse(result["complete"])
        self.assertIsNone(result["checkpoint"])
        self.assertEqual(result["timing"]["totalSeconds"], 121.0)

    def test_source_drift_refuses_to_launch(self):
        self.frozen["source"] = "changed"
        with patch.object(candidate, "supervise_absolute") as launch:
            with self.assertRaisesRegex(ValueError, "identity"):
                candidate.run_frozen_pilot(self.output, self.digest)
            launch.assert_not_called()
        self.assertFalse((self.output / provenance.STARTED).exists())

    def test_worker_refuses_to_run_without_supervisor_and_named_attempt(self):
        with patch.dict(os.environ, {}, clear=True):
            with self.assertRaisesRegex(ValueError, "supervised"):
                candidate.run_worker(self.output, self.digest)
        deadlines = {DEADLINE_MONOTONIC: str(time.monotonic() + 100),
                     DEADLINE_WALL: str(time.time() + 100)}
        with patch.dict(os.environ, deadlines), patch.object(os, "getsid", return_value=os.getpid()):
            with self.assertRaises(FileNotFoundError):
                candidate.run_worker(self.output, self.digest)
        self.assertFalse((self.output / provenance.CLAIMED).exists())
