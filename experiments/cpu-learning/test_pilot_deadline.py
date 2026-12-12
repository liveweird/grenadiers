from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import Mock, patch

from cpu_learning.pilot_deadline import PilotDeadline, supervise_absolute
from cpu_learning.supervision import DEADLINE_MONOTONIC, DEADLINE_WALL


class _Clock:
    def __init__(self, value: float) -> None:
        self.value = value

    def __call__(self) -> float:
        return self.value


class PilotDeadlineTests(unittest.TestCase):
    def test_start_captures_fixed_all_in_deadlines_before_later_work(self):
        monotonic, wall = _Clock(10.0), _Clock(1_000.0)
        deadline = PilotDeadline.start(clock=monotonic, wall_clock=wall)
        monotonic.value += 35
        wall.value += 35

        self.assertEqual(deadline.worker_deadlines, (130.0, 1_120.0))
        self.assertEqual(deadline.worker_cutoffs, (128.0, 1_118.0))
        self.assertEqual(deadline.remaining_worker_seconds(), 83.0)

    def test_exhausted_worker_window_refuses_process_creation(self):
        monotonic, wall = _Clock(10.0), _Clock(1_000.0)
        deadline = PilotDeadline.start(clock=monotonic, wall_clock=wall)
        monotonic.value = 128.0
        wall.value = 1_118.0
        with tempfile.TemporaryDirectory() as directory, \
                patch("cpu_learning.pilot_deadline.subprocess.Popen") as popen:
            with self.assertRaisesRegex(RuntimeError, "cleanup reserve"):
                supervise_absolute(
                    ["must-not-run"], deadline=deadline,
                    log_path=Path(directory) / "worker.log",
                )
        popen.assert_not_called()

    def test_nonfinite_clock_refuses_process_creation(self):
        monotonic, wall = _Clock(10.0), _Clock(1_000.0)
        deadline = PilotDeadline.start(clock=monotonic, wall_clock=wall)
        monotonic.value = float("nan")
        with tempfile.TemporaryDirectory() as directory, \
                patch("cpu_learning.pilot_deadline.subprocess.Popen") as popen:
            with self.assertRaisesRegex(RuntimeError, "cleanup reserve"):
                supervise_absolute(
                    ["must-not-run"], deadline=deadline,
                    log_path=Path(directory) / "worker.log",
                )
        popen.assert_not_called()

    def test_worker_receives_full_deadlines_and_not_the_cleanup_cutoff(self):
        program = (
            "import json,os; print(json.dumps(["
            f"os.environ[{DEADLINE_MONOTONIC!r}],"
            f"os.environ[{DEADLINE_WALL!r}]]))"
        )
        deadline = PilotDeadline.start()
        with tempfile.TemporaryDirectory() as directory:
            log = Path(directory) / "worker.log"
            result = supervise_absolute(
                [sys.executable, "-c", program], deadline=deadline, log_path=log,
            )
            received = tuple(float(value) for value in json.loads(log.read_text()))

        self.assertEqual(received, deadline.worker_deadlines)
        self.assertEqual(result["returncode"], 0)
        self.assertFalse(result["timeLimitReached"])

    def test_worker_cutoff_stops_process_before_reserved_cleanup_time(self):
        monotonic, wall = _Clock(10.0), _Clock(1_000.0)
        deadline = PilotDeadline.start(clock=monotonic, wall_clock=wall)
        process = Mock(returncode=-9)
        process.poll.return_value = None

        def wait(*, timeout):
            monotonic.value += timeout
            wall.value += timeout
            raise subprocess.TimeoutExpired("worker", timeout)

        process.wait.side_effect = wait
        with tempfile.TemporaryDirectory() as directory, \
                patch("cpu_learning.pilot_deadline.subprocess.Popen", return_value=process), \
                patch("cpu_learning.pilot_deadline._stop", return_value=False) as stop:
            result = supervise_absolute(
                ["worker"], deadline=deadline,
                log_path=Path(directory) / "worker.log",
            )

        self.assertTrue(result["timeLimitReached"])
        self.assertAlmostEqual(monotonic.value, deadline.worker_cutoffs[0])
        stop.assert_called_once_with(process)

    def test_parent_receipt_rejects_cleanup_overrun_and_preserves_supervision(self):
        monotonic, wall = _Clock(10.0), _Clock(1_000.0)
        deadline = PilotDeadline.start(clock=monotonic, wall_clock=wall)
        supervision = {
            "returncode": 0,
            "timeLimitReached": False,
            "remainingGroupKilled": False,
            "seconds": 3.0,
        }
        monotonic.value = 130.01
        wall.value = 1_120.01

        receipt = deadline.receipt(supervision)

        self.assertFalse(receipt["withinDeadline"])
        self.assertFalse(receipt["supervisionAccepted"])
        self.assertEqual(receipt["supervision"], supervision)
        self.assertGreater(receipt["totalSeconds"], 120)


if __name__ == "__main__":
    unittest.main()
