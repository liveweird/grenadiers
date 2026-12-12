"""Absolute all-in deadline for the proposed bounded Program12 pilot."""
from __future__ import annotations

import math
import os
import subprocess
import time
from collections.abc import Callable, Sequence
from pathlib import Path
from typing import Any

from .supervision import DEADLINE_MONOTONIC, DEADLINE_WALL, _stop


PILOT_SECONDS = 120.0
CLEANUP_RESERVE_SECONDS = 2.0


class PilotDeadline:
    """One fixed envelope starting before pilot preparation and imports."""

    def __init__(
        self, *, started_monotonic: float, started_wall: float,
        clock: Callable[[], float], wall_clock: Callable[[], float],
    ) -> None:
        if not all(math.isfinite(value) for value in (started_monotonic, started_wall)):
            raise ValueError("pilot start clocks must be finite")
        self.started_monotonic = started_monotonic
        self.started_wall = started_wall
        self.deadline_monotonic = started_monotonic + PILOT_SECONDS
        self.deadline_wall = started_wall + PILOT_SECONDS
        self.clock = clock
        self.wall_clock = wall_clock

    @classmethod
    def start(
        cls, *, clock: Callable[[], float] = time.monotonic,
        wall_clock: Callable[[], float] = time.time,
    ) -> PilotDeadline:
        return cls(
            started_monotonic=clock(), started_wall=wall_clock(),
            clock=clock, wall_clock=wall_clock,
        )

    @property
    def worker_deadlines(self) -> tuple[float, float]:
        """Full deadlines passed to the worker and its cooperative PilotBudget."""
        return self.deadline_monotonic, self.deadline_wall

    @property
    def worker_cutoffs(self) -> tuple[float, float]:
        """Supervisor cutoffs that retain process-group cleanup time."""
        return (
            self.deadline_monotonic - CLEANUP_RESERVE_SECONDS,
            self.deadline_wall - CLEANUP_RESERVE_SECONDS,
        )

    def remaining_worker_seconds(self) -> float:
        monotonic_cutoff, wall_cutoff = self.worker_cutoffs
        return min(monotonic_cutoff - self.clock(), wall_cutoff - self.wall_clock())

    def receipt(self, supervision: dict[str, Any]) -> dict[str, Any]:
        """Measure the complete parent interval and fail closed on any overrun."""
        total = self.clock() - self.started_monotonic
        wall_total = self.wall_clock() - self.started_wall
        within = all(
            math.isfinite(value) and 0 <= value <= PILOT_SECONDS
            for value in (total, wall_total)
        )
        returncode = supervision.get("returncode")
        clean = type(returncode) is int and returncode == 0 \
            and supervision.get("timeLimitReached") is False \
            and supervision.get("remainingGroupKilled") is False
        return {
            "supervision": dict(supervision),
            "totalSeconds": total,
            "wallSeconds": wall_total,
            "limitSeconds": PILOT_SECONDS,
            "cleanupReserveSeconds": CLEANUP_RESERVE_SECONDS,
            "withinDeadline": within,
            "supervisionAccepted": within and clean,
        }


def supervise_absolute(
    command: Sequence[str], *, deadline: PilotDeadline, log_path: Path,
) -> dict[str, Any]:
    """Run one worker until the fixed cutoff and retain time for group cleanup."""
    if not command or not isinstance(deadline, PilotDeadline):
        raise ValueError("worker command and PilotDeadline are required")
    remaining = deadline.remaining_worker_seconds()
    if not math.isfinite(remaining) or remaining <= 0:
        raise RuntimeError("pilot cleanup reserve was reached before worker launch")

    log_path.parent.mkdir(parents=True, exist_ok=True)
    worker_started = deadline.clock()
    expired = False
    remaining_group = False
    environment = {
        **os.environ,
        DEADLINE_MONOTONIC: str(deadline.deadline_monotonic),
        DEADLINE_WALL: str(deadline.deadline_wall),
    }
    with log_path.open("wb") as log:
        remaining = deadline.remaining_worker_seconds()
        if not math.isfinite(remaining) or remaining <= 0:
            raise RuntimeError("pilot cleanup reserve was reached before worker launch")
        process = subprocess.Popen(
            list(command), stdout=log, stderr=subprocess.STDOUT,
            start_new_session=True, env=environment,
        )
        try:
            while process.poll() is None:
                remaining = deadline.remaining_worker_seconds()
                if not math.isfinite(remaining) or remaining <= 0:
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
        if not expired:
            remaining_group = _stop(process)

    return {
        "returncode": process.returncode,
        "timeLimitReached": expired,
        "seconds": deadline.clock() - worker_started,
        "remainingGroupKilled": remaining_group,
        "deadlineMonotonic": deadline.deadline_monotonic,
        "deadlineWall": deadline.deadline_wall,
        "cleanupReserveSeconds": CLEANUP_RESERVE_SECONDS,
    }
