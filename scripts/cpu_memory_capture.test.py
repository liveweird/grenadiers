#!/usr/bin/env python3
"""Focused tests for the direct-child peak-RSS collector."""

import errno
import math
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

import cpu_memory_capture as capture


PYTHON = str(Path(sys.executable).resolve())


class NormalizePeakRssTests(unittest.TestCase):
    def test_darwin_reports_bytes_without_scaling(self):
        self.assertEqual(capture.normalize_peak_rss(4096, "Darwin"), ("bytes", 4096))

    def test_linux_reports_kibibytes_and_normalizes_to_bytes(self):
        self.assertEqual(capture.normalize_peak_rss(4096, "Linux"), ("KiB", 4_194_304))

    def test_rejects_unsupported_system(self):
        with self.assertRaisesRegex(capture.UnsupportedPlatformError, "FreeBSD"):
            capture.normalize_peak_rss(1, "FreeBSD")

    def test_rejects_nonpositive_noninteger_and_boolean_values(self):
        for value in (0, -1, 1.5, "1", True, False):
            with self.subTest(value=value):
                with self.assertRaises(capture.InvalidPeakRssError):
                    capture.normalize_peak_rss(value, "Darwin")

    def test_rejects_values_that_overflow_unsigned_64_bit_bytes(self):
        with self.assertRaises(capture.PeakRssOverflowError):
            capture.normalize_peak_rss((2**64 - 1) // 1024 + 1, "Linux")
        with self.assertRaises(capture.PeakRssOverflowError):
            capture.normalize_peak_rss(2**64, "Darwin")


class CaptureChildTests(unittest.TestCase):
    def setUp(self):
        self.temporary_directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary_directory.cleanup)
        self.log_path = Path(self.temporary_directory.name) / "child.log"
        self.env = dict(os.environ)

    def assert_reaped(self, pid):
        with self.assertRaises(ChildProcessError):
            os.waitpid(pid, os.WNOHANG)

    def test_validates_command_environment_timeout_and_log_path(self):
        valid = [PYTHON, "-c", "pass"]
        invalid_calls = (
            ([], self.log_path, self.env, 1.0),
            ([PYTHON, ""], self.log_path, self.env, 1.0),
            ([PYTHON, 1], self.log_path, self.env, 1.0),
            (valid, self.log_path, {"A": 1}, 1.0),
            (valid, self.log_path, {"A=B": "x"}, 1.0),
            (valid, self.log_path, {"A": "x\0y"}, 1.0),
            (valid, self.log_path, self.env, 0),
            (valid, self.log_path, self.env, math.inf),
        )
        for command, log_path, env, timeout in invalid_calls:
            with self.subTest(command=command, env=env, timeout=timeout):
                with self.assertRaises(capture.CaptureValidationError):
                    capture.capture_child(command, log_path, env=env, timeout_seconds=timeout)
        with self.assertRaises(capture.CaptureValidationError):
            capture.capture_child(valid, "not-a-path", env=self.env)

    def test_waits_for_exact_spawned_pid_and_preserves_raw_rss(self):
        usage = mock.Mock(ru_maxrss=123)
        with mock.patch.object(capture.os, "posix_spawn", return_value=4242) as spawn:
            with mock.patch.object(capture.os, "wait4", return_value=(4242, 0, usage)) as wait4:
                with mock.patch.object(capture.platform, "system", return_value="Linux"):
                    result = capture.capture_child(
                        ["/bin/echo", "hello"], self.log_path, env={"A": "B"}
                    )

        self.assertEqual(wait4.call_args.args, (4242, os.WNOHANG))
        self.assertEqual(spawn.call_args.args[:3], ("/bin/echo", ["/bin/echo", "hello"], {"A": "B"}))
        self.assertEqual(result["pid"], 4242)
        self.assertEqual(result["exitCode"], 0)
        self.assertEqual(result["rawMaxRss"], 123)
        self.assertEqual(result["rawMaxRssUnit"], "KiB")
        self.assertEqual(result["peakResidentBytes"], 123 * 1024)
        self.assertEqual(result["command"], ["/bin/echo", "hello"])

    def test_retries_wait4_when_interrupted(self):
        real_wait4 = os.wait4
        calls = 0

        def interrupted_once(pid, options):
            nonlocal calls
            calls += 1
            if calls == 1:
                raise InterruptedError(errno.EINTR, "interrupted")
            return real_wait4(pid, options)

        with mock.patch.object(capture.os, "wait4", side_effect=interrupted_once):
            result = capture.capture_child(
                [PYTHON, "-c", "pass"], self.log_path, env=self.env
            )
        self.assertEqual(result["exitCode"], 0)
        self.assertGreaterEqual(calls, 2)

    def test_wrong_wait_pid_is_failed_and_started_child_is_cleaned_up(self):
        usage = mock.Mock(ru_maxrss=123)
        with mock.patch.object(capture.os, "posix_spawn", return_value=4242):
            with mock.patch.object(
                capture.os,
                "wait4",
                side_effect=[
                    (9999, 0, usage),
                    (0, 0, usage),
                    (4242, signal.SIGKILL, usage),
                ],
            ):
                with mock.patch.object(capture.os, "kill") as kill:
                    with mock.patch.object(capture.platform, "system", return_value="Linux"):
                        with self.assertRaises(capture.ChildWaitError) as raised:
                            capture.capture_child(
                                ["/bin/echo", "hello"], self.log_path, env={"A": "B"}
                            )
        self.assertEqual(raised.exception.pid, 4242)
        kill.assert_called_once_with(4242, signal.SIGKILL)

    def test_echild_wait_failure_never_signals_a_pid_that_may_be_reused(self):
        with mock.patch.object(capture.os, "posix_spawn", return_value=4242):
            with mock.patch.object(
                capture.os,
                "wait4",
                side_effect=ChildProcessError(errno.ECHILD, "no child"),
            ):
                with mock.patch.object(capture.os, "kill") as kill:
                    with mock.patch.object(capture.platform, "system", return_value="Linux"):
                        with self.assertRaises(capture.ChildWaitError):
                            capture.capture_child(
                                ["/bin/echo", "hello"], self.log_path, env={"A": "B"}
                            )
        kill.assert_not_called()

    def test_spawn_failure_is_an_explicit_capture_failure(self):
        missing = str(Path(self.temporary_directory.name) / "missing-program")
        with self.assertRaises(capture.ChildSpawnError) as raised:
            capture.capture_child([missing], self.log_path, env=self.env)
        self.assertIn("spawn", str(raised.exception).lower())

    def test_child_stdout_and_stderr_are_redirected_to_raw_log(self):
        result = capture.capture_child(
            [
                PYTHON,
                "-c",
                "import sys; print('standard output'); print('standard error', file=sys.stderr)",
            ],
            self.log_path,
            env=self.env,
        )
        raw_log = self.log_path.read_text()
        self.assertIn("standard output", raw_log)
        self.assertIn("standard error", raw_log)
        self.assertEqual(result["exitCode"], 0)

    def test_capture_succeeds_when_log_open_reuses_closed_standard_stream(self):
        scripts_directory = str(Path(__file__).resolve().parent)
        for descriptor in (1, 2):
            with self.subTest(descriptor=descriptor):
                log_path = self.log_path.with_name("child-{}.log".format(descriptor))
                if descriptor == 1:
                    command = "['/bin/echo', 'captured']"
                else:
                    command = "[{!r}, '-c', \"import sys; print('captured', file=sys.stderr)\"]".format(
                        PYTHON
                    )
                program = "\n".join(
                    (
                        "import os",
                        "from pathlib import Path",
                        "import sys",
                        "sys.path.insert(0, {!r})".format(scripts_directory),
                        "import cpu_memory_capture as capture",
                        "os.close({})".format(descriptor),
                        "log_path = Path({!r})".format(str(log_path)),
                        "result = capture.capture_child({}, log_path, env={{'PATH': os.defpath}})".format(
                            command
                        ),
                        "if result['exitCode'] != 0 or log_path.read_text() != 'captured\\n': raise SystemExit(9)",
                    )
                )
                completed = subprocess.run(
                    [PYTHON, "-c", program],
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.PIPE,
                    text=True,
                    check=False,
                )
                self.assertEqual(completed.returncode, 0, completed.stderr)

    def test_nonzero_exit_is_failed_and_child_is_reaped(self):
        with self.assertRaises(capture.ChildExitError) as raised:
            capture.capture_child(
                [PYTHON, "-c", "import sys; sys.exit(7)"],
                self.log_path,
                env=self.env,
            )
        self.assertEqual(raised.exception.exit_code, 7)
        self.assert_reaped(raised.exception.pid)

    def test_signal_exit_is_failed_and_child_is_reaped(self):
        with self.assertRaises(capture.ChildSignalError) as raised:
            capture.capture_child(
                [PYTHON, "-c", "import os, signal; os.kill(os.getpid(), signal.SIGTERM)"],
                self.log_path,
                env=self.env,
            )
        self.assertEqual(raised.exception.signal_number, signal.SIGTERM)
        self.assert_reaped(raised.exception.pid)

    def test_timeout_kills_and_reaps_child(self):
        with self.assertRaises(capture.ChildTimeoutError) as raised:
            capture.capture_child(
                [PYTHON, "-c", "import time; time.sleep(10)"],
                self.log_path,
                env=self.env,
                timeout_seconds=0.05,
            )
        self.assert_reaped(raised.exception.pid)

    def test_wait_error_kills_and_reaps_child(self):
        real_wait4 = os.wait4
        calls = 0

        def fail_first_wait(pid, options):
            nonlocal calls
            calls += 1
            if calls == 1:
                raise OSError(errno.EIO, "synthetic wait failure")
            return real_wait4(pid, options)

        with mock.patch.object(capture.os, "wait4", side_effect=fail_first_wait):
            with self.assertRaises(capture.ChildWaitError) as raised:
                capture.capture_child(
                    [PYTHON, "-c", "import time; time.sleep(10)"],
                    self.log_path,
                    env=self.env,
                )
        self.assert_reaped(raised.exception.pid)

    def test_cleanup_does_not_signal_when_child_was_already_reaped(self):
        usage = mock.Mock(ru_maxrss=123)
        for wait_result in (
            ChildProcessError(errno.ECHILD, "already reaped"),
            (4242, 0, usage),
        ):
            with self.subTest(wait_result=wait_result):
                side_effect = wait_result if isinstance(wait_result, BaseException) else None
                return_value = wait_result if side_effect is None else mock.DEFAULT
                with mock.patch.object(
                    capture.os,
                    "wait4",
                    side_effect=side_effect,
                    return_value=return_value,
                ):
                    with mock.patch.object(capture.os, "kill") as kill:
                        capture._kill_and_reap(4242)
                kill.assert_not_called()

    def test_failure_after_successful_wait_does_not_signal_reused_pid(self):
        class InvalidUsage:
            @property
            def ru_maxrss(self):
                raise RuntimeError("synthetic usage failure")

        with mock.patch.object(capture.os, "posix_spawn", return_value=4242):
            with mock.patch.object(
                capture.os,
                "wait4",
                side_effect=[
                    (4242, 0, InvalidUsage()),
                    ChildProcessError(errno.ECHILD, "already reaped"),
                ],
            ):
                with mock.patch.object(capture.os, "kill") as kill:
                    with mock.patch.object(capture.platform, "system", return_value="Linux"):
                        with self.assertRaisesRegex(RuntimeError, "usage failure"):
                            capture.capture_child(
                                ["/bin/echo", "hello"], self.log_path, env={"A": "B"}
                            )
        kill.assert_not_called()

    @unittest.skipUnless(sys.platform in ("darwin", "linux"), "supported ru_maxrss smoke")
    def test_real_child_has_positive_peak_and_expected_raw_unit(self):
        result = capture.capture_child(
            [PYTHON, "-c", "pass"], self.log_path, env=self.env
        )
        expected_unit = "bytes" if sys.platform == "darwin" else "KiB"
        self.assertEqual(result["rawMaxRssUnit"], expected_unit)
        self.assertGreater(result["peakResidentBytes"], 0)

    @unittest.skipUnless(sys.platform in ("darwin", "linux"), "supported RSS burst sanity")
    def test_touched_64_mib_burst_exceeds_small_child_peak(self):
        small = capture.capture_child(
            [PYTHON, "-c", "pass"], self.log_path, env=self.env
        )
        large = capture.capture_child(
            [
                PYTHON,
                "-c",
                "x=bytearray(64*1024*1024); x[::4096]=b'x'*(len(x[::4096])); print(len(x))",
            ],
            self.log_path,
            env=self.env,
        )
        self.assertGreater(
            large["peakResidentBytes"],
            small["peakResidentBytes"] + 32 * 1024 * 1024,
        )


if __name__ == "__main__":
    unittest.main()
