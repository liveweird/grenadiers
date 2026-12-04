from __future__ import annotations

import sys
import os
import signal
import time
import json
import tempfile
import unittest
from pathlib import Path
from cpu_learning.supervision import supervise


class SupervisionTests(unittest.TestCase):
    def test_normal_worker_failure_is_preserved_instead_of_reported_as_success(self):
        with tempfile.TemporaryDirectory() as directory:
            result = supervise([sys.executable, "-c", "raise SystemExit(7)"],
                               seconds=2, log_path=Path(directory)/"worker.log")
        self.assertEqual(result["returncode"], 7)
        self.assertFalse(result["timeLimitReached"])

    def test_hung_worker_is_terminated_and_reaped_at_the_deadline(self):
        with tempfile.TemporaryDirectory() as directory:
            result = supervise([sys.executable, "-c", "import time;time.sleep(30)"],
                               seconds=0.1, log_path=Path(directory)/"worker.log")
        self.assertTrue(result["timeLimitReached"])
        self.assertLess(result["seconds"], 2)
        self.assertIsNotNone(result["returncode"])

    def test_worker_receives_the_supervisors_actual_clock_deadlines(self):
        program = "import os,json;print(json.dumps([os.getenv('GRENADIERS_PILOT_DEADLINE_MONOTONIC'),os.getenv('GRENADIERS_PILOT_DEADLINE_WALL')]))"
        with tempfile.TemporaryDirectory() as directory:
            log = Path(directory)/"worker.log"
            start = time.monotonic()
            supervise([sys.executable, "-c", program], seconds=2, log_path=log)
            mono, wall = json.loads(log.read_text())
        self.assertIsNotNone(mono)
        self.assertIsNotNone(wall)
        self.assertAlmostEqual(float(mono) - start, 2, delta=.2)

    def test_failed_leader_cannot_leave_its_own_sleeper_descendant_running(self):
        program = "import subprocess,sys; p=subprocess.Popen([sys.executable,'-c','import time;time.sleep(30)']); print(p.pid,flush=True); raise SystemExit(7)"
        with tempfile.TemporaryDirectory() as directory:
            log = Path(directory)/"worker.log"
            result = supervise([sys.executable, "-c", program], seconds=2, log_path=log)
            child = int(log.read_text().strip())
            alive = True
            try:
                for _ in range(50):
                    try:
                        os.kill(child, 0)
                    except ProcessLookupError:
                        alive = False
                        break
                    time.sleep(.01)
                self.assertEqual(result["returncode"], 7)
                self.assertFalse(alive, "worker descendant survived its failed leader")
            finally:
                if alive:
                    try:
                        os.kill(child, signal.SIGKILL)
                    except ProcessLookupError:
                        pass

    def test_oversized_compute_budget_is_rejected_before_starting_process(self):
        with self.assertRaises(ValueError):
            supervise(["does-not-exist"], seconds=7201, log_path=Path("unused.log"))


if __name__ == "__main__":
    unittest.main()
