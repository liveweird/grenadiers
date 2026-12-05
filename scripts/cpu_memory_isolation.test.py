#!/usr/bin/env python3
"""Tests for fresh-exec process-memory isolation."""

import gc
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

import cpu_memory_isolation as isolation


PYTHON = str(Path(sys.executable).resolve())
SCOPE = "fresh-exec-launcher-v1"


class IsolatedCaptureTests(unittest.TestCase):
    def setUp(self):
        self.temporary_directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary_directory.cleanup)
        self.root = Path(self.temporary_directory.name)
        self.env = {"PATH": os.defpath, "LC_ALL": "C"}

    def capture(self, name, program, timeout_seconds=2.0):
        return isolation.capture_isolated_child(
            [PYTHON, "-c", program],
            self.root / "{}.raw.log".format(name),
            env=self.env,
            timeout_seconds=timeout_seconds,
        )

    def test_tiny_real_child_returns_checked_fresh_process_metadata(self):
        result = self.capture("tiny", "print('tiny child')")
        self.assertEqual(result["exitCode"], 0)
        self.assertGreater(result["peakResidentBytes"], 0)
        self.assertEqual(result["isolationScope"], SCOPE)
        self.assertNotEqual(result["pid"], result["launcherPid"])
        self.assertEqual(result["command"], [PYTHON, "-c", "print('tiny child')"])
        self.assertEqual(result["launcherCommand"][0], PYTHON)
        self.assertEqual(result["launcherCommand"][1], "-B")
        self.assertEqual(
            Path(result["launcherLogPath"]).read_text().count(SCOPE),
            1,
        )
        self.assertEqual(
            (self.root / "tiny.raw.log").read_text(),
            "tiny child\n",
        )

    def test_nonzero_child_is_an_explicit_failed_sample(self):
        with self.assertRaises(isolation.IsolatedChildError) as raised:
            self.capture("nonzero", "raise SystemExit(7)")
        self.assertEqual(raised.exception.error_type, "ChildExitError")
        self.assertGreater(raised.exception.child_pid, 0)

    def test_signalled_child_is_an_explicit_failed_sample(self):
        with self.assertRaises(isolation.IsolatedChildError) as raised:
            self.capture(
                "signal",
                "import os, signal; os.kill(os.getpid(), signal.SIGTERM)",
            )
        self.assertEqual(raised.exception.error_type, "ChildSignalError")
        self.assertGreater(raised.exception.child_pid, 0)

    def test_timed_out_child_is_killed_and_reported_as_failed(self):
        with self.assertRaises(isolation.IsolatedChildError) as raised:
            self.capture("timeout", "import time; time.sleep(10)", timeout_seconds=0.05)
        self.assertEqual(raised.exception.error_type, "ChildTimeoutError")
        self.assertGreater(raised.exception.child_pid, 0)

    @unittest.skipUnless(sys.platform in ("darwin", "linux"), "supported RSS backend")
    def test_large_orchestrator_memory_does_not_raise_fresh_child_peak(self):
        baseline = self.capture("baseline", "pass")["peakResidentBytes"]

        retained = bytearray(64 * 1024 * 1024)
        retained[::4096] = b"x" * len(retained[::4096])
        inflated_parent = self.capture("large-parent", "pass")["peakResidentBytes"]
        del retained
        gc.collect()

        released_parent = self.capture("released-parent", "pass")["peakResidentBytes"]
        self.assertLess(abs(inflated_parent - baseline), 32 * 1024 * 1024)
        self.assertLess(abs(released_parent - baseline), 32 * 1024 * 1024)


class LauncherCleanupTests(unittest.TestCase):
    def test_already_reaped_launcher_is_never_signalled(self):
        process = mock.Mock(pid=4242)
        process.poll.return_value = 0
        with mock.patch.object(isolation.os, "kill") as kill:
            with mock.patch.object(isolation.os, "killpg") as kill_group:
                self.assertEqual(isolation._terminate_owned_launcher(process), b"")
        kill.assert_not_called()
        kill_group.assert_not_called()
        process.communicate.assert_not_called()

    def test_unresponsive_launcher_group_is_killed_before_final_reap(self):
        events = []
        process = mock.Mock(pid=4242)
        process.poll.side_effect = [None, None]

        def communicate(*, timeout=None):
            if timeout is not None:
                events.append("grace-wait")
                raise subprocess.TimeoutExpired(["launcher"], timeout)
            events.append("final-reap")
            return b"response", None

        process.communicate.side_effect = communicate
        with mock.patch.object(isolation.os, "kill") as kill:
            with mock.patch.object(
                isolation.os,
                "killpg",
                side_effect=lambda pid, sig: events.append("group-kill"),
            ) as kill_group:
                output = isolation._terminate_owned_launcher(process)
        self.assertEqual(output, b"response")
        kill.assert_called_once_with(4242, signal.SIGTERM)
        kill_group.assert_called_once_with(4242, signal.SIGKILL)
        self.assertLess(events.index("group-kill"), events.index("final-reap"))


if __name__ == "__main__":
    unittest.main()
