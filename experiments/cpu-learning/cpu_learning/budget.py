"""Global initial-pilot limits shared by all three training seeds."""
from __future__ import annotations

import math
import time
from collections.abc import Callable


class PilotBudget:
    def __init__(
        self, *, seconds: float, max_samples: int = 300_000,
        clock: Callable[[], float] = time.monotonic,
        wall_clock: Callable[[], float] = time.time,
        parent_deadline_monotonic: float | None = None,
        parent_deadline_wall: float | None = None,
    ) -> None:
        if not math.isfinite(seconds) or not 30 <= seconds <= 7200:
            raise ValueError("initial pilot must be 30..7200 seconds")
        if type(max_samples) is not int or not 1 <= max_samples <= 300_000:
            raise ValueError("initial pilot cannot exceed 300000 decision transitions")
        if (parent_deadline_monotonic is None) != (parent_deadline_wall is None):
            raise ValueError("both parent clock deadlines are required together")
        if parent_deadline_monotonic is not None and not all(math.isfinite(value)
                for value in (parent_deadline_monotonic, parent_deadline_wall)):
            raise ValueError("parent deadlines must be finite")
        self.clock, self.wall_clock = clock, wall_clock
        self.deadline = clock() + seconds
        self.wall_deadline = wall_clock() + seconds
        if parent_deadline_monotonic is not None:
            self.deadline = min(self.deadline, parent_deadline_monotonic)
            self.wall_deadline = min(self.wall_deadline, parent_deadline_wall)
        self.started = self.deadline - seconds
        self.max_samples = max_samples
        self.samples = 0

    def available(self) -> bool:
        # Reserve one complete exchange deadline plus process/checkpoint cleanup.
        return self.samples < self.max_samples and self.time_available()

    def time_available(self) -> bool:
        return self.clock() < self.deadline - 20 and self.wall_clock() < self.wall_deadline - 20

    def record_sample(self) -> None:
        if self.samples >= self.max_samples:
            raise RuntimeError("pilot transition limit exhausted")
        self.samples += 1

    def elapsed(self) -> float:
        return self.clock() - self.started
