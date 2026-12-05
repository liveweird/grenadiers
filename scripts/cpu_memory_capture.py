#!/usr/bin/env python3
"""Capture peak RSS for one directly spawned child process.

The child owns the complete measured lifetime. Its stdout and stderr go directly
to ``log_path``; only the small measurement record is retained in Python memory.
On Linux, this direct primitive's raw peak can include a high-water floor inherited
from a large parent memory map. Use ``cpu_memory_isolation.capture_isolated_child``
for comparable episode capture; no baseline is subtracted from either result.
"""
from __future__ import annotations

import errno
import math
import os
from pathlib import Path
import platform
import signal
import time


U64_MAX = 2**64 - 1
_POLL_SECONDS = 0.01


class CaptureError(RuntimeError):
    """Base class for failures that must not be treated as valid samples."""


class CaptureValidationError(CaptureError, ValueError):
    """The capture request is malformed."""


class UnsupportedPlatformError(CaptureError):
    """The host does not expose a supported ru_maxrss contract."""


class InvalidPeakRssError(CaptureError, ValueError):
    """The operating system returned an invalid peak RSS value."""


class PeakRssOverflowError(CaptureError, OverflowError):
    """Normalized peak RSS does not fit in an unsigned 64-bit integer."""


class ChildCaptureError(CaptureError):
    """A failure associated with a child that was started."""

    def __init__(self, message: str, pid: int):
        super().__init__(message)
        self.pid = pid


class ChildSpawnError(CaptureError):
    """The child could not be spawned."""


class ChildWaitError(ChildCaptureError):
    """The child could not be waited for reliably."""


class ChildCleanupError(ChildCaptureError):
    """A failed child could not be killed and reaped reliably."""


class ChildTimeoutError(ChildCaptureError):
    """The child exceeded its wall-clock deadline."""

    def __init__(self, pid: int, timeout_seconds: float):
        super().__init__(
            "child process {} exceeded {:.6g} second timeout".format(pid, timeout_seconds),
            pid,
        )
        self.timeout_seconds = timeout_seconds


class ChildExitError(ChildCaptureError):
    """The child exited normally with a nonzero status."""

    def __init__(self, pid: int, exit_code: int):
        super().__init__("child process {} exited with code {}".format(pid, exit_code), pid)
        self.exit_code = exit_code


class ChildSignalError(ChildCaptureError):
    """The child was terminated by a signal."""

    def __init__(self, pid: int, signal_number: int):
        super().__init__(
            "child process {} terminated by signal {}".format(pid, signal_number), pid
        )
        self.signal_number = signal_number


def normalize_peak_rss(raw: int, system: str) -> tuple[str, int]:
    """Return the platform raw unit and checked unsigned-64 byte value."""
    if system == "Darwin":
        unit = "bytes"
        multiplier = 1
    elif system == "Linux":
        unit = "KiB"
        multiplier = 1024
    else:
        raise UnsupportedPlatformError(
            "unsupported peak RSS platform {!r}; expected Darwin or Linux".format(system)
        )

    if isinstance(raw, bool) or not isinstance(raw, int) or raw <= 0:
        raise InvalidPeakRssError(
            "ru_maxrss must be a positive integer, got {!r}".format(raw)
        )
    if raw > U64_MAX // multiplier:
        raise PeakRssOverflowError(
            "ru_maxrss {!r} {} overflows unsigned 64-bit bytes".format(raw, unit)
        )
    return unit, raw * multiplier


def _validate_request(
    command: list[str], log_path: Path, env: dict[str, str], timeout_seconds: float
) -> None:
    if not isinstance(command, list) or not command:
        raise CaptureValidationError("command must be a nonempty list of strings")
    for argument in command:
        if not isinstance(argument, str) or not argument or "\0" in argument:
            raise CaptureValidationError(
                "command arguments must be nonempty strings without NUL bytes"
            )
    if not isinstance(log_path, Path):
        raise CaptureValidationError("log_path must be a pathlib.Path")
    if not isinstance(env, dict):
        raise CaptureValidationError("env must be a dictionary of strings")
    for key, value in env.items():
        if (
            not isinstance(key, str)
            or not isinstance(value, str)
            or not key
            or "=" in key
            or "\0" in key
            or "\0" in value
        ):
            raise CaptureValidationError(
                "environment names and values must be valid strings"
            )
    if (
        isinstance(timeout_seconds, bool)
        or not isinstance(timeout_seconds, (int, float))
        or not math.isfinite(timeout_seconds)
        or timeout_seconds <= 0
    ):
        raise CaptureValidationError("timeout_seconds must be a positive finite number")


def _ensure_backend(system: str) -> None:
    # Validate the unit contract before starting a process. Use a valid dummy RSS;
    # normalization of the real value still happens after wait4 returns.
    normalize_peak_rss(1, system)
    required = ("posix_spawn", "wait4", "POSIX_SPAWN_DUP2", "POSIX_SPAWN_CLOSE")
    missing = [name for name in required if not hasattr(os, name)]
    if missing:
        raise UnsupportedPlatformError(
            "peak RSS capture backend is unavailable: missing {}".format(", ".join(missing))
        )


def _wait_for_child(pid: int, deadline: float, timeout_seconds: float):
    while True:
        try:
            waited_pid, status, usage = os.wait4(pid, os.WNOHANG)
        except InterruptedError:
            continue
        if waited_pid == pid:
            return status, usage
        if waited_pid != 0:
            raise OSError(
                errno.EPROTO,
                "wait4 returned unexpected pid {} for child {}".format(waited_pid, pid),
            )
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise ChildTimeoutError(pid, timeout_seconds)
        time.sleep(min(_POLL_SECONDS, remaining))


def _kill_and_reap(pid: int) -> None:
    # Establish current ownership immediately before signalling. ECHILD means a
    # different waiter already reaped this PID, so the numeric PID may be reused.
    while True:
        try:
            waited_pid, _status, _usage = os.wait4(pid, os.WNOHANG)
        except InterruptedError:
            continue
        except ChildProcessError:
            return
        except OSError as error:
            if error.errno == errno.ECHILD:
                return
            raise ChildCleanupError(
                "failed to check child process {} before cleanup: {}".format(pid, error),
                pid,
            ) from error
        if waited_pid == pid:
            return
        if waited_pid == 0:
            break
        raise ChildCleanupError(
            "cleanup wait4 returned unexpected pid {} for child {}".format(
                waited_pid, pid
            ),
            pid,
        )

    try:
        os.kill(pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    except OSError as error:
        if error.errno != errno.ESRCH:
            raise ChildCleanupError(
                "failed to kill child process {}: {}".format(pid, error), pid
            ) from error

    while True:
        try:
            waited_pid, _status, _usage = os.wait4(pid, 0)
        except InterruptedError:
            continue
        except ChildProcessError:
            return
        except OSError as error:
            if error.errno == errno.ECHILD:
                return
            raise ChildCleanupError(
                "failed to reap child process {}: {}".format(pid, error), pid
            ) from error
        if waited_pid == pid:
            return


def _duplicate_above_standard(source_fd: int) -> int:
    """Duplicate source_fd above stderr, even when multiple stdio fds are closed."""
    temporary_fds = []
    try:
        while True:
            duplicate = os.dup(source_fd)
            if duplicate > 2:
                return duplicate
            temporary_fds.append(duplicate)
    finally:
        for temporary_fd in temporary_fds:
            os.close(temporary_fd)


def _successful_exit_code(pid: int, status: int) -> int:
    if os.WIFSIGNALED(status):
        raise ChildSignalError(pid, os.WTERMSIG(status))
    if os.WIFEXITED(status):
        exit_code = os.WEXITSTATUS(status)
        if exit_code != 0:
            raise ChildExitError(pid, exit_code)
        return exit_code
    raise ChildWaitError(
        "child process {} returned an unrecognized wait status {}".format(pid, status), pid
    )


def capture_child(
    command: list[str],
    log_path: Path,
    *,
    env: dict[str, str],
    timeout_seconds: float = 30.0
) -> dict:
    """Spawn, exclusively reap, and report one successful direct child."""
    _validate_request(command, log_path, env, timeout_seconds)
    system = platform.system()
    _ensure_backend(system)

    try:
        log_file = log_path.open("wb")
    except OSError as error:
        raise ChildSpawnError(
            "failed to open child log {}: {}".format(log_path, error)
        ) from error

    with log_file:
        log_fd = log_file.fileno()
        redirect_fd = None
        if log_fd in (1, 2):
            try:
                redirect_fd = _duplicate_above_standard(log_fd)
            except OSError as error:
                raise ChildSpawnError(
                    "failed to prepare child log descriptor: {}".format(error)
                ) from error
        source_fd = redirect_fd if redirect_fd is not None else log_fd
        file_actions = [
            (os.POSIX_SPAWN_DUP2, source_fd, 1),
            (os.POSIX_SPAWN_DUP2, source_fd, 2),
            (os.POSIX_SPAWN_CLOSE, source_fd),
        ]
        start = time.monotonic()
        spawn_error = None
        try:
            pid = os.posix_spawn(command[0], command, env, file_actions=file_actions)
        except (OSError, ValueError) as error:
            spawn_error = error
        close_error = None
        if redirect_fd is not None:
            try:
                os.close(redirect_fd)
            except OSError as error:
                # Do not retry close: POSIX leaves the descriptor state unspecified.
                close_error = error
        if spawn_error is not None:
            raise ChildSpawnError(
                "failed to spawn child {!r}: {}".format(command[0], spawn_error)
            ) from spawn_error
        if close_error is not None:
            _kill_and_reap(pid)
            raise ChildWaitError(
                "failed to release child log descriptor for process {}: {}".format(
                    pid, close_error
                ),
                pid,
            ) from close_error

        deadline = start + float(timeout_seconds)
        try:
            try:
                status, usage = _wait_for_child(pid, deadline, timeout_seconds)
            except ChildTimeoutError:
                _kill_and_reap(pid)
                raise ChildTimeoutError(pid, timeout_seconds)
            except OSError as error:
                if error.errno == errno.ECHILD:
                    raise ChildWaitError(
                        "lost ownership while waiting for child process {}: {}".format(
                            pid, error
                        ),
                        pid,
                    ) from error
                _kill_and_reap(pid)
                raise ChildWaitError(
                    "failed to wait for child process {}: {}".format(pid, error), pid
                ) from error

            exit_code = _successful_exit_code(pid, status)
            raw_max_rss = usage.ru_maxrss
            raw_unit, peak_bytes = normalize_peak_rss(raw_max_rss, system)
        except (
            ChildExitError,
            ChildSignalError,
            ChildTimeoutError,
            ChildWaitError,
            ChildCleanupError,
            InvalidPeakRssError,
            PeakRssOverflowError,
        ):
            # The process was reaped already, or cleanup was attempted and reported
            # its own explicit failure. This is intentionally a failed sample.
            raise
        except BaseException:
            # Covers unexpected failures after spawn without leaving a live child.
            _kill_and_reap(pid)
            raise

    return {
        "pid": pid,
        "exitCode": exit_code,
        "rawMaxRss": raw_max_rss,
        "rawMaxRssUnit": raw_unit,
        "peakResidentBytes": peak_bytes,
        "wallSeconds": time.monotonic() - start,
        "command": list(command),
    }
