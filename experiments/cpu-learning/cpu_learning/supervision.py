"""Hard process-group deadline for the optional local training worker."""
from __future__ import annotations

import math
import os
import signal
import subprocess
import time
from collections.abc import Sequence
from pathlib import Path


DEADLINE_MONOTONIC = "GRENADIERS_PILOT_DEADLINE_MONOTONIC"
DEADLINE_WALL = "GRENADIERS_PILOT_DEADLINE_WALL"


def _signal_group(process: subprocess.Popen, value: signal.Signals) -> bool:
    try:
        os.killpg(process.pid, value)
        return True
    except ProcessLookupError:
        return False


def _stop(process: subprocess.Popen) -> bool:
    if process.poll() is None:
        _signal_group(process, signal.SIGTERM)
        try:
            process.wait(timeout=0.5)
        except subprocess.TimeoutExpired:
            pass
    # The leader may already be gone while descendants still own this task's group.
    remaining_group = _signal_group(process, signal.SIGKILL)
    if process.poll() is None:
        process.wait(timeout=1.0)
    return remaining_group


def supervise(command: Sequence[str], *, seconds: float, log_path: Path) -> dict:
    if not command or not math.isfinite(seconds) or not 0 < seconds <= 7200:
        raise ValueError("worker command and deadline within two hours are required")
    log_path.parent.mkdir(parents=True, exist_ok=True)
    started = time.monotonic()
    wall_deadline = time.time() + seconds
    deadline = started + seconds
    expired = False
    remaining_group = False
    with log_path.open("wb") as log:
        process = subprocess.Popen(list(command), stdout=log, stderr=subprocess.STDOUT,
                                   start_new_session=True, env={**os.environ,
                                       DEADLINE_MONOTONIC: str(deadline),
                                       DEADLINE_WALL: str(wall_deadline)})
        try:
            while process.poll() is None:
                remaining = min(deadline - time.monotonic(), wall_deadline - time.time())
                if remaining <= 0:
                    expired = True
                    remaining_group = _stop(process)
                    break
                try:
                    process.wait(timeout=min(remaining, 1.0))
                except subprocess.TimeoutExpired:
                    continue
        except BaseException:
            _stop(process)
            raise
        remaining_group = _stop(process) or remaining_group
    return {"returncode": process.returncode, "timeLimitReached": expired,
            "seconds": time.monotonic() - started, "remainingGroupKilled": remaining_group}
