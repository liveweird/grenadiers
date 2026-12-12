"""Internal launch boundary for a separately approved Program12 pilot."""
from __future__ import annotations

import math
import os
import signal
import sys
import time
from pathlib import Path

from .pilot_deadline import PILOT_SECONDS, PilotDeadline, supervise_absolute
from .pilot_provenance import (
    CLAIMED, MANIFEST, PROGRESS_REPORT, RESULT, ROOT, STAGING, STARTED, WORKER_REPORT,
    checkpoint_identity, file_sha256, read_record, verify_inputs, write_record,
)
from .pilot_report import verify_worker_report
from .pilot_run import PRIMITIVE_LIMIT, assemble_native_pilot, run_phases
from .supervision import DEADLINE_MONOTONIC, DEADLINE_WALL


WORKER_SCRIPT = ROOT / "program12_pilot_worker.py"


def _worker_deadlines() -> tuple[float, float]:
    try:
        monotonic = float(os.environ[DEADLINE_MONOTONIC])
        wall = float(os.environ[DEADLINE_WALL])
    except (KeyError, ValueError) as error:
        raise ValueError("the supervised worker requires both parent deadlines") from error
    available = monotonic - time.monotonic(), wall - time.time()
    if os.getsid(0) != os.getpid() or not all(
        math.isfinite(value) and 0 < value <= PILOT_SECONDS for value in available
    ):
        raise ValueError("the worker is outside its supervised session or deadline")
    return monotonic, wall


def run_worker(output: Path, frozen_sha256: str) -> int:
    """Execute only a claimed, supervised attempt created by the parent."""
    monotonic, wall = _worker_deadlines()
    marker = {"manifestSha256": frozen_sha256, "deadlineMonotonic": monotonic, "deadlineWall": wall}
    if read_record(output / STARTED) != marker:
        raise ValueError("worker deadlines or manifest do not match the started attempt")
    write_record(output / CLAIMED, marker)
    frozen = verify_inputs(output, frozen_sha256)

    from .budget import PilotBudget
    from .control import BudgetStop

    budget = PilotBudget(seconds=PILOT_SECONDS, max_samples=PRIMITIVE_LIMIT,
                         parent_deadline_monotonic=monotonic, parent_deadline_wall=wall)

    def interrupt(_signum, _frame):
        raise BudgetStop("pilot worker termination requested")

    def persist_collection(collection):
        write_record(output / PROGRESS_REPORT, {
            "manifestSha256": frozen_sha256,
            "collection": collection,
            "budgetSamples": budget.samples,
        }, replace=True)

    previous_handler = signal.signal(signal.SIGTERM, interrupt)
    try:
        learner, evaluate, training_accounting = assemble_native_pilot(
            Path(frozen["engineBinary"]), Path(frozen["engineProvenance"]), budget,
            on_progress=persist_collection,
        )
        report = run_phases(learner, evaluate, training_accounting, budget, output / STAGING)
        if report["checkpointStaged"]:
            try:
                report["checkpointIdentity"] = checkpoint_identity(output, frozen)
            except (OSError, ValueError) as error:
                report.update(complete=False, status="incomplete")
                report["failures"].append(f"checkpoint verification failed: {error!r}")
        write_record(output / WORKER_REPORT, {**report, "manifestSha256": frozen_sha256})
    finally:
        signal.signal(signal.SIGTERM, previous_handler)
    return 0 if report["complete"] else 1


def run_frozen_pilot(output: Path, frozen_sha256: str) -> dict:
    """Consume one frozen attempt after the caller has secured execution approval."""
    deadline = PilotDeadline.start()
    if not __debug__:
        raise ValueError("pilot validation requires unoptimized Python")
    output = output.resolve()
    frozen = verify_inputs(output, frozen_sha256)
    if set(output.iterdir()) != {output / MANIFEST}:
        raise FileExistsError("pilot output directory already contains an attempt")
    monotonic, wall = deadline.worker_deadlines
    marker = {"manifestSha256": frozen_sha256, "deadlineMonotonic": monotonic, "deadlineWall": wall}
    write_record(output / STARTED, marker)
    command = [sys.executable, "-B", str(WORKER_SCRIPT), str(output), frozen_sha256]

    result = {"schemaVersion": 1, "manifestSha256": frozen_sha256,
              "complete": False, "status": "incomplete", "checkpoint": None}
    supervision: dict = {}
    try:
        supervision = supervise_absolute(command, deadline=deadline, log_path=output / "worker.log")
        for field, name in (("progressSha256", PROGRESS_REPORT), ("workerSha256", WORKER_REPORT)):
            path = output / name
            if path.is_file():
                result[field] = file_sha256(path)
        if not deadline.receipt(supervision)["supervisionAccepted"]:
            raise ValueError("pilot worker or all-in deadline did not finish cleanly")
        if read_record(output / CLAIMED) != marker:
            raise ValueError("the pilot worker did not claim this frozen attempt")
        verify_inputs(output, frozen_sha256)
        report = read_record(output / WORKER_REPORT, result["workerSha256"])
        status = verify_worker_report(report, frozen_sha256, frozen["scope"])
        if status != "positive" and (output / STAGING).exists():
            raise ValueError("worker staged a checkpoint without a positive result")
        checkpoint = checkpoint_identity(output, frozen) if status == "positive" else None
        if checkpoint != report.get("checkpointIdentity"):
            raise ValueError("staged checkpoint changed after worker verification")
        result.update(status=status, complete=True, checkpoint=checkpoint)
    except (KeyError, OSError, RuntimeError, TypeError, ValueError) as error:
        result["error"] = str(error)
    finally:
        timing = deadline.receipt(supervision)
        for field in ("totalSeconds", "wallSeconds"):
            if not math.isfinite(timing[field]):
                timing[field] = None
        result["timing"] = timing
        if not timing["supervisionAccepted"]:
            result.update(complete=False, status="incomplete", checkpoint=None)
        write_record(output / RESULT, result)
    return result
