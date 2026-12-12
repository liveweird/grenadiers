"""Process-group child for the inactive Program12 pilot."""
from __future__ import annotations

import sys
from pathlib import Path

from cpu_learning.pilot_candidate import run_worker


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 3:
        raise SystemExit("Program12 worker requires a supervised frozen attempt")
    raise SystemExit(run_worker(Path(sys.argv[1]).resolve(), sys.argv[2]))
