#!/usr/bin/env python3
"""Run peak-RSS capture from a fresh exec'd Python launcher.

Linux can carry a large controller process's memory high-water mark through a
direct fork into its child. The fresh launcher keeps that controller state out
of the measured child's fork ancestry. The worker's own pre-exec floor remains
part of the raw OS result; no baseline is subtracted.
"""
from __future__ import annotations

import errno
import json
import os
from pathlib import Path
import signal
import subprocess
import sys

import cpu_memory_capture as capture


ISOLATION_SCOPE = "fresh-exec-launcher-v1"
_OUTER_GRACE_SECONDS = 5.0
_TERMINATION_GRACE_SECONDS = 2.0
_WORKER_ARGUMENT = "--capture-worker"


class IsolationError(RuntimeError):
    """Base class for failures that cannot produce a valid isolated sample."""


class LauncherError(IsolationError):
    """The fresh launcher failed or violated its response protocol."""


class LauncherTimeoutError(LauncherError):
    """The fresh launcher exceeded the child timeout plus cleanup grace."""

    def __init__(self, launcher_pid: int, timeout_seconds: float):
        super().__init__(
            "launcher process {} exceeded {:.6g} second outer timeout".format(
                launcher_pid, timeout_seconds
            )
        )
        self.launcher_pid = launcher_pid
        self.timeout_seconds = timeout_seconds


class IsolatedChildError(IsolationError):
    """The fresh launcher reported an explicit direct-child capture failure."""

    def __init__(self, response: dict):
        self.launcher_pid = response["launcherPid"]
        self.child_pid = response.get("childPid")
        self.error_type = response["errorType"]
        self.child_message = response["errorMessage"]
        super().__init__(
            "isolated child capture failed in launcher {}: {}: {}".format(
                self.launcher_pid, self.error_type, self.child_message
            )
        )


class _LauncherTermination(BaseException):
    def __init__(self, signal_number: int):
        super().__init__("launcher received signal {}".format(signal_number))
        self.signal_number = signal_number


def _launcher_command() -> list[str]:
    return [
        str(Path(sys.executable).resolve()),
        "-B",
        str(Path(__file__).resolve()),
        _WORKER_ARGUMENT,
    ]


def _launcher_log_path(log_path: Path) -> Path:
    return log_path.with_name(log_path.name + ".launcher.log")


def _terminate_owned_launcher(process: subprocess.Popen) -> bytes:
    """Terminate a live owned session, killing its group only before leader reap."""
    if process.poll() is not None:
        return b""
    try:
        os.kill(process.pid, signal.SIGTERM)
    except ProcessLookupError:
        if process.poll() is not None:
            return b""
    except OSError as error:
        if error.errno != errno.ESRCH:
            raise LauncherError(
                "failed to terminate launcher {}: {}".format(process.pid, error)
            ) from error

    try:
        output, _stderr = process.communicate(timeout=_TERMINATION_GRACE_SECONDS)
        return output or b""
    except subprocess.TimeoutExpired:
        # poll() is the ownership boundary: if it reaped the leader, its process
        # group number may be reusable and must not be signalled.
        if process.poll() is None:
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            except OSError as error:
                if error.errno != errno.ESRCH:
                    raise LauncherError(
                        "failed to kill launcher group {}: {}".format(
                            process.pid, error
                        )
                    ) from error
        output, _stderr = process.communicate()
        return output or b""


def _decode_response(output: bytes, process: subprocess.Popen, command: list[str]) -> dict:
    try:
        text = output.decode("utf-8")
    except UnicodeDecodeError as error:
        raise LauncherError("launcher response is not UTF-8") from error
    lines = text.splitlines()
    if len(lines) != 1:
        raise LauncherError(
            "launcher must emit exactly one JSON response, got {} lines".format(
                len(lines)
            )
        )
    try:
        response = json.loads(lines[0])
    except json.JSONDecodeError as error:
        raise LauncherError("launcher response is not valid JSON") from error
    common_keys = {"ok", "isolationScope", "launcherPid", "command"}
    if (
        type(response) is not dict
        or not common_keys.issubset(response)
        or response["isolationScope"] != ISOLATION_SCOPE
        or response["launcherPid"] != process.pid
        or response["command"] != command
        or type(response["ok"]) is not bool
    ):
        raise LauncherError("launcher response scope, pid, or command mismatch")
    if response["ok"]:
        if set(response) != common_keys | {"measurement"} or process.returncode != 0:
            raise LauncherError("successful launcher response/status mismatch")
    else:
        failure_keys = common_keys | {"errorType", "errorMessage", "childPid"}
        if set(response) != failure_keys or process.returncode == 0:
            raise LauncherError("failed launcher response/status mismatch")
    return response


def capture_isolated_child(
    command: list[str],
    log_path: Path,
    *,
    env: dict[str, str],
    timeout_seconds: float = 30.0,
) -> dict:
    """Capture one child through a new exec'd launcher with an exact environment."""
    capture._validate_request(command, log_path, env, timeout_seconds)
    launcher_command = _launcher_command()
    launcher_log_path = _launcher_log_path(log_path)
    request = json.dumps(
        {
            "command": command,
            "env": env,
            "logPath": str(log_path),
            "timeoutSeconds": timeout_seconds,
        },
        separators=(",", ":"),
        sort_keys=True,
    ).encode("utf-8")

    try:
        launcher_log = launcher_log_path.open("wb")
    except OSError as error:
        raise LauncherError(
            "failed to open launcher log {}: {}".format(launcher_log_path, error)
        ) from error

    with launcher_log:
        try:
            process = subprocess.Popen(
                launcher_command,
                stdin=subprocess.PIPE,
                stdout=subprocess.PIPE,
                stderr=launcher_log,
                env=env,
                start_new_session=True,
            )
        except (OSError, ValueError) as error:
            raise LauncherError("failed to spawn fresh launcher: {}".format(error)) from error

        outer_timeout = float(timeout_seconds) + _OUTER_GRACE_SECONDS
        try:
            output, _stderr = process.communicate(request, timeout=outer_timeout)
        except subprocess.TimeoutExpired as error:
            output = (error.output or b"") + _terminate_owned_launcher(process)
            launcher_log.write(output)
            raise LauncherTimeoutError(process.pid, outer_timeout) from error
        except BaseException:
            output = _terminate_owned_launcher(process)
            launcher_log.write(output)
            raise

        launcher_log.write(output)
        launcher_log.flush()

    response = _decode_response(output, process, command)
    if not response["ok"]:
        raise IsolatedChildError(response)
    measurement = response["measurement"]
    if (
        type(measurement) is not dict
        or measurement.get("command") != command
        or type(measurement.get("pid")) is not int
        or measurement["pid"] <= 0
        or measurement["pid"] == process.pid
    ):
        raise LauncherError("launcher measurement command or child pid mismatch")
    return {
        **measurement,
        "launcherPid": process.pid,
        "isolationScope": ISOLATION_SCOPE,
        "launcherCommand": launcher_command,
        "launcherLogPath": str(launcher_log_path),
    }


def _worker_signal_handler(signal_number, _frame):
    raise _LauncherTermination(signal_number)


def _worker_response(request: dict) -> tuple[dict, int]:
    command = request.get("command") if type(request) is dict else None
    response = {
        "isolationScope": ISOLATION_SCOPE,
        "launcherPid": os.getpid(),
        "command": command,
    }
    try:
        if type(request) is not dict or set(request) != {
            "command",
            "env",
            "logPath",
            "timeoutSeconds",
        }:
            raise capture.CaptureValidationError("worker request schema mismatch")
        measurement = capture.capture_child(
            request["command"],
            Path(request["logPath"]),
            env=request["env"],
            timeout_seconds=request["timeoutSeconds"],
        )
    except BaseException as error:
        response.update(
            {
                "ok": False,
                "errorType": type(error).__name__,
                "errorMessage": str(error),
                "childPid": getattr(error, "pid", None),
            }
        )
        return response, 1
    response.update({"ok": True, "measurement": measurement})
    return response, 0


def _worker_main() -> int:
    signal.signal(signal.SIGTERM, _worker_signal_handler)
    signal.signal(signal.SIGINT, _worker_signal_handler)
    try:
        request = json.loads(sys.stdin.buffer.read().decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        request = {"invalidRequest": str(error)}
    response, exit_code = _worker_response(request)
    sys.stdout.write(
        json.dumps(response, separators=(",", ":"), sort_keys=True) + "\n"
    )
    sys.stdout.flush()
    return exit_code


if __name__ == "__main__":
    if sys.argv[1:] != [_WORKER_ARGUMENT]:
        raise SystemExit("cpu_memory_isolation.py is an internal capture worker")
    raise SystemExit(_worker_main())
